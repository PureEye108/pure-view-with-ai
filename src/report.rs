//! Sends corrected bird names and errors to the maker, only after the user has said yes. Everything that goes out lies as a readable file
//! in the folder "sent" of the app's data. Never sent: whole photos, file names, folder names, GPS, the name of the user.
use crate::{ai, decode, store};
use base64::Engine;
use serde_json::{json, Value};
use std::{path::{Path, PathBuf}, sync::{atomic::{AtomicBool, Ordering::SeqCst}, Mutex}};

#[derive(Clone, serde::Serialize, serde::Deserialize, Default, Debug)]
#[serde(default)]
pub struct Cfg { /// a random number, made when the user says yes. It says nothing about him; with it he can have his data deleted
    pub id: String, /// the question was answered
    pub asked: bool, pub names: bool, pub errors: bool, /// how much of log.txt was already looked at
    pub log_at: u64 }
impl Cfg { pub fn number(&mut self) { if self.id.len() != 32 { self.id = number(); } } }
fn number() -> String { use std::hash::{BuildHasher, Hasher}; (0..2).map(|i| { let mut h = std::collections::hash_map::RandomState::new().build_hasher(); h.write_u128(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0) + i); format!("{:016x}", h.finish()) }).collect() }

pub const SITE: &str = "https://birdnames.pureeye.art";
fn base() -> String { std::env::var("PVAI_REPORT").unwrap_or_else(|_| SITE.into()) }
fn out() -> PathBuf { store::data_dir().join("waiting") }
pub fn sent() -> PathBuf { store::data_dir().join("sent") }
static LOCK: Mutex<()> = Mutex::new(());
static RUNS: AtomicBool = AtomicBool::new(false);

/// One name the user gave: what the program had said, and what is right (nothing: not a bird).
pub struct Name { pub was: Option<(String, f32)>, pub sure: String, pub list: Vec<String>, pub right: Option<String>, pub country: String, pub month: usize, pub level: u8, pub key: String }

/// A small picture of the bird alone, made new, so nothing of the camera's information is in it.
fn small(j: &[u8]) -> Option<String> {
    let p = decode::open_bytes(j, "jpg", 0, false).ok()?.pic; let k = (384.0 / p.w.max(p.h) as f32).min(1.0); let p = if k < 1.0 { p.resized(((p.w as f32 * k) as usize).max(1), ((p.h as f32 * k) as usize).max(1)) } else { p };
    let b = crate::save::jpeg(&p, 85).ok()?; (b.len() < 150_000).then(|| base64::engine::general_purpose::STANDARD.encode(b))
}
fn put(v: &Value) { let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner()); let d = out(); let _ = std::fs::create_dir_all(&d); if std::fs::read_dir(&d).map(|r| r.count()).unwrap_or(0) >= 400 { return; } let n = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0); let _ = std::fs::write(d.join(format!("{n}.json")), serde_json::to_vec(v).unwrap_or_default()); }
/// Remembers names for sending. A picture goes with it only when the program was wrong or not sure.
pub fn names(c: &Cfg, l: Vec<Name>, s: &store::Store) {
    if !c.names || c.id.is_empty() { return; } let mut pics = 0;
    for n in l.into_iter().take(40) {
        let same = n.was.as_ref().map(|w| &w.0) == n.right.as_ref(); let pic = if (same && n.sure == "Sure") || pics >= 6 { None } else { s.bird_pic(&n.key).and_then(|j| small(&j)) }; pics += pic.is_some() as usize;
        put(&json!({"v": 1, "id": c.id, "app": env!("CARGO_PKG_VERSION"), "kind": "name", "level": n.level, "was": n.was.as_ref().map(|w| &w.0), "share": n.was.as_ref().map(|w| (w.1 * 1000.0).round() / 1000.0), "sure": n.sure, "list": n.list, "right": n.right, "country": n.country.get(..2).unwrap_or(""), "month": n.month, "pic": pic}));
    }
}
/// Takes away everything that looks like a file or a folder.
pub fn clean(l: &str) -> String {
    let l: String = l.chars().take(600).collect(); let b: Vec<char> = l.chars().collect(); let low = l.to_lowercase(); let mut cut = b.len();
    for i in 0..b.len().saturating_sub(2) { if b[i].is_ascii_alphabetic() && b[i + 1] == ':' && (b[i + 2] == '\\' || b[i + 2] == '/') && (i == 0 || !b[i - 1].is_alphanumeric()) { cut = cut.min(i); } if b[i] == '\\' && b[i + 1] == '\\' { cut = cut.min(i); } }
    for w in ["/home/", "/users/", "/mnt/", "/media/", "/volumes/", "file:"] { if let Some(i) = low.find(w) { cut = cut.min(low[..i].chars().count()); } }
    let mut s: String = b[..cut.min(b.len())].iter().collect(); if cut < b.len() { s += "<file>"; }
    // names of pictures that stand alone
    s.split(' ').map(|w| { let x = w.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase(); if [".nef", ".jpg", ".jpeg", ".arw", ".cr2", ".cr3", ".raf", ".rw2", ".dng", ".tif", ".tiff", ".png", ".orf", ".heic", ".xmp"].iter().any(|e| x.ends_with(e)) { "<file>" } else { w } }).collect::<Vec<_>>().join(" ")
}
fn system() -> String { format!("{} {}", std::env::consts::OS, std::env::consts::ARCH) }
/// New errors and crashes in log.txt since the last start.
pub fn errors(c: &mut Cfg) {
    let f = store::data_dir().join("log.txt"); let Ok(b) = std::fs::read(&f) else { return }; let from = if c.log_at as usize > b.len() { 0 } else { c.log_at as usize }; let s = String::from_utf8_lossy(&b[from..]).into_owned(); c.log_at = b.len() as u64;
    if !c.errors || c.id.is_empty() { return; } let mut l: Vec<String> = s.lines().filter(|l| ["error", "crash", "panicked"].iter().any(|w| l.contains(w))).map(clean).collect(); l.dedup(); if l.is_empty() { return; } l.truncate(20);
    put(&json!({"v": 1, "id": c.id, "app": env!("CARGO_PKG_VERSION"), "kind": "error", "system": system(), "lines": l}));
}
/// The last lines that would go with a message of the user, so he can see them before.
pub fn last_lines() -> Vec<String> { let s = std::fs::read_to_string(store::data_dir().join("log.txt")).unwrap_or_default(); let l: Vec<&str> = s.lines().collect(); l[l.len().saturating_sub(12)..].iter().map(|x| clean(x)).collect() }
pub fn message(id: &str, text: &str, lines: bool) -> Result<(), String> { let v = json!({"v": 1, "id": id, "app": env!("CARGO_PKG_VERSION"), "kind": "message", "system": system(), "text": text.chars().take(3000).collect::<String>(), "lines": if lines { last_lines() } else { vec![] }}); post("/v1/report", &v)?; keep(&v); Ok(()) }
/// Asks the server to delete everything that came from this installation.
pub fn forget(id: &str) -> Result<(), String> { let _ = std::fs::remove_dir_all(out()); if id.is_empty() { return Ok(()); } post("/v1/forget", &json!({"id": id})) }

fn post(path: &str, v: &Value) -> Result<(), String> { let (c, s) = ai::quick(&(base() + path), &[], Some(v), 40)?; if c == 200 { Ok(()) } else { Err(format!("{c} {}", s.chars().take(120).collect::<String>())) } }
fn keep(v: &Value) { let d = sent(); let _ = std::fs::create_dir_all(&d); if let Some(p) = v["pic"].as_str().and_then(|p| base64::engine::general_purpose::STANDARD.decode(p).ok()) { let _ = std::fs::write(d.join("last picture.jpg"), p); } let mut v = v.clone(); if v["pic"].is_string() { v["pic"] = json!("(the small picture of the bird)"); } let f = d.join("sent.txt"); if std::fs::metadata(&f).is_ok_and(|m| m.len() > 2_000_000) { let _ = std::fs::remove_file(&f); } use std::io::Write; if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(f) { let _ = writeln!(f, "{} {v}", chrono::Local::now().format("%Y-%m-%d %H:%M")); } }
/// Sends what waits, in the background. What does not go now goes at the next start.
pub fn go(c: &Cfg) { if !(c.names || c.errors) || RUNS.swap(true, SeqCst) { return; } std::thread::spawn(|| { all(); RUNS.store(false, SeqCst); }); }
pub fn all() -> usize {
    let mut n = 0; loop {
        let mut l: Vec<PathBuf> = std::fs::read_dir(out()).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "json")).collect(); l.sort(); if l.is_empty() { return n; }
        for f in l { let v: Option<Value> = std::fs::read(&f).ok().and_then(|b| serde_json::from_slice(&b).ok()); let Some(v) = v else { let _ = std::fs::remove_file(&f); continue }; match post("/v1/report", &v) { Ok(()) => { keep(&v); n += 1; drop_file(&f); } Err(e) if e.starts_with("400") || e.starts_with("413") => drop_file(&f), Err(_) => return n } }
    }
}
fn drop_file(f: &Path) { let _ = std::fs::remove_file(f); }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn no_file_names_go_out() {
        for (a, b) in [("error: panicked at src/ui/x.rs:12:3: no C:\\Users\\someone\\My birds\\a b.NEF here", "error: panicked at src/ui/x.rs:12:3: no <file>"), ("crash c0000005 at 7ff (program + 2e), version 1.0.0", "crash c0000005 at 7ff (program + 2e), version 1.0.0"), ("error in _BIR0031.NEF: bad", "error in <file> bad"), ("error /home/ba/x", "error <file>"), ("error \\\\nas\\foto\\x", "error <file>")] { assert_eq!(clean(a), b); }
    }
    #[test] fn numbers_differ() { let (a, b) = (number(), number()); assert_eq!(a.len(), 32); assert_ne!(a, b); }
}
