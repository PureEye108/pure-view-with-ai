//! The languages of the app. The English text is the key; `assets/lang.txt` holds the translations.
use std::{collections::HashMap, path::PathBuf, sync::{atomic::{AtomicPtr, AtomicUsize, Ordering::{Acquire, Relaxed, Release}}, LazyLock, Mutex, OnceLock}};

/// Code, own name and English name. English and Vietnamese are inside the program; the others are text files in the folder `languages`
/// beside it (one line for each text: English|translation), translated by a computer. The number is kept in the settings, so new ones go to the end.
pub static LIST: LazyLock<Vec<[&'static str; 3]>> = LazyLock::new(|| include_str!("../assets/languages.txt").lines().filter_map(|l| { let mut p = l.split('|'); Some([p.next()?, p.next()?, p.next()?]) }).collect());
type Table = HashMap<&'static str, &'static str>;
static NOW: AtomicUsize = AtomicUsize::new(0);
static WORDS: AtomicPtr<Table> = AtomicPtr::new(std::ptr::null_mut());
const FILE: &str = include_str!("../assets/lang.txt");

fn read(s: &'static str) -> Table { s.lines().filter(|l| !l.trim().is_empty() && !l.starts_with('#')).filter_map(|l| { let mut v = l.split('|').map(str::trim); let k = v.next()?; Some((k, v.next().filter(|x| !x.is_empty())?)) }).collect() }
fn file(n: usize) -> Option<PathBuf> { beside(&format!("{}.txt", LIST.get(n)?[0])) }
fn beside(name: &str) -> Option<PathBuf> { let mut v: Vec<PathBuf> = std::env::var_os("PVAI_LANGS").map(PathBuf::from).into_iter().collect(); if let Some(d) = std::env::current_exe().ok().and_then(|e| e.parent().map(|d| d.to_path_buf())) { v.push(d.join("languages")); v.push(d.join("../Resources/languages")); } v.into_iter().map(|d| d.join(name)).find(|p| p.is_file()) }
/// The name of a bird or animal in the language of the program, from `languages/<code>.names` (Latin|name, from Wikidata).
pub fn living(latin: &str) -> Option<&'static str> {
    static L: Mutex<Vec<(usize, Option<&'static Table>)>> = Mutex::new(vec![]); let n = NOW.load(Relaxed); if n == 0 { return None; } let mut l = L.lock().unwrap_or_else(|e| e.into_inner());
    if !l.iter().any(|x| x.0 == n) { let t = beside(&format!("{}.names", LIST[n][0])).and_then(|f| std::fs::read(f).ok()).map(|b| &*Box::leak(Box::new(read(String::leak(String::from_utf8_lossy(&b).trim_start_matches('\u{feff}').to_string()))))); l.push((n, t)); }
    l.iter().find(|x| x.0 == n)?.1?.get(latin).copied()
}
/// The languages that can be chosen now.
pub fn there() -> Vec<usize> { (0..LIST.len()).filter(|n| *n < 2 || file(*n).is_some()).collect() }
/// Translated by a computer and not checked.
pub fn auto() -> bool { NOW.load(Relaxed) > 1 }
pub fn number() -> usize { NOW.load(Relaxed) }
pub fn own_name() -> &'static str { LIST[NOW.load(Relaxed)][1] }
pub fn english_name() -> &'static str { LIST[NOW.load(Relaxed)][2] }
pub fn code() -> &'static str { match LIST[NOW.load(Relaxed)][0] { "zt" => "zh", c => c } }
/// Translates any text; what is missing stays English.
pub fn say(s: &'static str) -> &'static str {
    let p = WORDS.load(Acquire); if p.is_null() { return s; }
    // SAFETY: tables are never freed
    unsafe { &*p }.get(s).copied().unwrap_or(s)
}
/// Translates a text of the app.
pub fn t(s: &'static str) -> &'static str { say(s) }
pub fn set(n: usize) {
    static DONE: Mutex<Vec<(usize, usize)>> = Mutex::new(vec![]); let mut d = DONE.lock().unwrap_or_else(|e| e.into_inner());
    let n = if n < LIST.len() { n } else { 0 }; let (n, p) = if n == 0 { (0, 0) } else if let Some(x) = d.iter().find(|x| x.0 == n) { *x } else {
        let w = if n == 1 { Some(read(FILE)) } else { file(n).and_then(|f| std::fs::read(f).ok()).map(|b| read(String::leak(String::from_utf8_lossy(&b).trim_start_matches('\u{feff}').to_string()))) };
        match w { Some(w) => { let x = (n, Box::leak(Box::new(w)) as *mut Table as usize); d.push(x); x } None => (0, 0) } };
    WORDS.store(p as *mut Table, Release); NOW.store(n, Relaxed);
}
pub fn is_vi() -> bool { NOW.load(Relaxed) == 1 }
/// The country of this computer. The language setting often says "US" everywhere, so the clock has to fit too: Vietnam for its own time, or nothing.
pub fn region() -> String {
    static R: OnceLock<String> = OnceLock::new();
    R.get_or_init(|| { use chrono::Offset; let h = chrono::Local::now().offset().fix().local_minus_utc() as f32 / 3600.0; let r = home().or_else(|| sys_lang().split(['-', '_', '.']).skip(1).find(|p| p.len() == 2 && p.chars().all(|c| c.is_ascii_uppercase())).map(str::to_string)).unwrap_or_default(); if (r == "US" && h > -4.0) || (r == "GB" && !(0.0..=1.0).contains(&h)) { if h == 7.0 { "VN".into() } else { String::new() } } else { r } }).clone()
}
/// The country that is chosen in the settings of Windows.
#[cfg(windows)]
fn home() -> Option<String> {
    #[link(name = "kernel32")] extern "system" { fn GetUserDefaultGeoName(p: *mut u16, n: i32) -> i32; }
    let mut b = [0u16; 16];
    // SAFETY: the buffer has the size that is passed.
    let n = unsafe { GetUserDefaultGeoName(b.as_mut_ptr(), 16) }; let s = String::from_utf16_lossy(&b[..(n.max(1) - 1) as usize]); (s.len() == 2 && s.chars().all(|c| c.is_ascii_uppercase())).then_some(s)
}
#[cfg(not(windows))]
fn home() -> Option<String> { None }
/// The language of this computer, if the app knows it.
pub fn system() -> usize {
    let l = sys_lang().to_lowercase();
    let l = if l.starts_with("nb") || l.starts_with("nn") { "no".into() } else if l.starts_with("fil") { String::new() } else if ["zh-tw", "zh-hk", "zh-hant", "zh_tw", "zh_hk"].iter().any(|x| l.starts_with(x)) { "zt".into() } else { l };
    there().into_iter().find(|n| l.starts_with(LIST[*n][0])).unwrap_or(0)
}
#[cfg(windows)]
fn sys_lang() -> String {
    #[link(name = "kernel32")] extern "system" { fn GetUserDefaultLocaleName(p: *mut u16, n: i32) -> i32; }
    let mut b = [0u16; 85];
    // SAFETY: the buffer has the size that is passed.
    let n = unsafe { GetUserDefaultLocaleName(b.as_mut_ptr(), 85) };
    String::from_utf16_lossy(&b[..(n.max(1) - 1) as usize])
}
#[cfg(target_os = "macos")]
fn sys_lang() -> String { std::process::Command::new("defaults").args(["read", "-g", "AppleLocale"]).output().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default() }
#[cfg(not(any(windows, target_os = "macos")))]
fn sys_lang() -> String { ["LC_ALL", "LC_MESSAGES", "LANG"].iter().find_map(|k| std::env::var(k).ok().filter(|v| !v.is_empty())).unwrap_or_default() }

#[cfg(test)]
mod tests {
    /// Every text used in the program must exist in all languages.
    #[test]
    fn nothing_is_missing() {
        let mut used = std::collections::BTreeSet::new();
        let mut files = vec![std::path::PathBuf::from("src")];
        while let Some(f) = files.pop() {
            if f.is_dir() { files.extend(std::fs::read_dir(f).unwrap().map(|e| e.unwrap().path())); continue; }
            let s = std::fs::read_to_string(&f).unwrap();
            for (i, _) in s.match_indices("t(\"") { let b = s[..i].chars().last().unwrap_or(' '); if b.is_alphanumeric() || b == '_' || b == '.' { continue; } used.insert(s[i + 3..].split('"').next().unwrap().replace("\\n", "\n")); }
        }
        let w = super::read(super::FILE); let bad: Vec<_> = used.iter().filter(|k| !w.contains_key(k.as_str())).collect();
        assert!(bad.is_empty(), "{} not translated:\n{}", bad.len(), bad.iter().map(|s| s.as_str()).collect::<Vec<_>>().join("\n"));
        assert!(used.len() > 100);
    }
}
