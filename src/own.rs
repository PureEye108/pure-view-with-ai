//! An AI of the program's own: the free program Ollama and a model, both in a folder next to the program. Nothing is installed in Windows.
//! It is used when the computer has no AI that works. The program starts it without a window and ends it when it closes.
use crate::{ai, brain, fetch, lang::t, store};
use std::{fs::File, io::{Read, Seek, SeekFrom}, path::{Path, PathBuf}, process::{Child, Command, Stdio}, sync::{atomic::{AtomicBool, AtomicU16, Ordering::SeqCst}, Mutex}, time::Duration};

// ---------- which model fits ----------
/// `size`: download in GB. `need`: memory while it works, with everything it has to read. `good`: the higher the cleverer.
pub struct Model { pub id: &'static str, pub name: &'static str, pub size: f32, pub need: f32, pub good: u8, pub about: &'static str }
/// All of them may be used freely (Apache 2.0), can look at pictures, use tools and know Vietnamese.
pub const MODELS: [Model; 4] = [
    Model { id: "qwen3.5:2b", name: "Qwen 3.5 · 2B", size: 2.7, need: 3.3, good: 1, about: "Small and quick. Simple questions; makes more mistakes." },
    Model { id: "gemma4:e2b", name: "Gemma 4 · E2B", size: 4.6, need: 4.9, good: 2, about: "Quick, also on a computer without a strong graphics card." },
    Model { id: "qwen3.5:4b", name: "Qwen 3.5 · 4B", size: 3.4, need: 4.3, good: 3, about: "Good answers, looks things up by itself. Fits most computers." },
    Model { id: "qwen3.5:9b", name: "Qwen 3.5 · 9B", size: 6.6, need: 7.9, good: 4, about: "The cleverest here. Needs a graphics card with 10 GB or more." },
];
pub fn model(id: &str) -> Option<&'static Model> { MODELS.iter().find(|m| m.id == id) }

/// What the computer has, in GB. `birds`: what the bird models take on the graphics card.
#[derive(Clone, Debug, PartialEq)]
pub struct Pc { pub ram: f32, pub card: f32, pub card_name: String, pub birds: f32, pub disk: f32, pub cores: usize, /// what other programs take on the graphics card just now (only known for NVIDIA)
    pub used: f32 }
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fit { /// completely on the graphics card; `true`: together with the bird models, `false`: they take turns
    Fast(bool), /// on the processor, or partly
    Slow, NoMemory, NoDisk }
/// Windows needs about 2.5 GB, opening large RAW photos up to 1.8 GB: that is never given to the AI.
const KEEP: f32 = 4.3;
impl Pc {
    pub fn here() -> Pc { let c = if brain::uses_card() { brain::card() } else { None }; Pc { ram: brain::memory(), card: c.as_ref().map(|c| c.2 as f32 / 1024.0).unwrap_or(0.0), card_name: c.map(|c| c.1).unwrap_or_default(), birds: [0.5, 0.9, 2.5][(brain::level().clamp(1, 3) - 1) as usize], disk: free(&dir()), cores: std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4), used: used() } }
    /// Memory that the AI may use.
    fn left(&self) -> f32 { if self.ram > 0.0 { self.ram - KEEP - (self.birds - 0.5) } else { 4.5 } }
    pub fn fit(&self, m: &Model) -> Fit {
        if self.disk > 0.0 && self.disk < m.size + 2.0 + extra() * 2.5 { return Fit::NoDisk; }
        // half a GB of the card belongs to the screen
        let card = self.card - 0.5; if self.card >= 3.5 && m.need <= card { return Fit::Fast(m.need + self.birds <= card); }
        if m.need <= self.left() + if self.card >= 3.5 { card * 0.7 } else { 0.0 } { Fit::Slow } else { Fit::NoMemory }
    }
    /// The cleverest that is quick; without a strong graphics card a small one, because the processor is slow.
    pub fn best(&self) -> Option<&'static Model> {
        let ok = |f: &dyn Fn(&Model) -> bool| MODELS.iter().filter(|m| f(m)).max_by_key(|m| m.good); ok(&|m| matches!(self.fit(m), Fit::Fast(_))).or_else(|| ok(&|m| self.fit(m) == Fit::Slow && m.good <= if self.cores >= 8 { 3 } else { 2 } && m.need + 1.0 <= self.left())).or_else(|| ok(&|m| self.fit(m) == Fit::Slow && m.good == 1))
    }
}
fn used() -> f32 {
    let x = std::env::var_os("SystemRoot").map(|d| PathBuf::from(d).join("System32/nvidia-smi.exe")).filter(|p| p.is_file()); let Some(x) = x else { return 0.0 }; let mut c = Command::new(x); c.args(["--query-gpu=memory.used", "--format=csv,noheader,nounits"]).stdin(Stdio::null()).stderr(Stdio::null()); ai::hide(&mut c); c.output().ok().and_then(|o| String::from_utf8_lossy(&o.stdout).lines().next()?.trim().parse::<f32>().ok()).map(|m| m / 1024.0).unwrap_or(0.0)
}
/// Free room in GB on the disk of a folder; 0 when not known.
pub fn free(d: &Path) -> f32 {
    let mut d = d.to_path_buf(); while !d.is_dir() { if !d.pop() { return 0.0; } }
    #[cfg(windows)] { use std::os::windows::ffi::OsStrExt; let w: Vec<u16> = d.as_os_str().encode_wide().chain([0]).collect(); let mut n = 0u64; /* SAFETY: the text ends with 0 and the number lives long enough */ if unsafe { windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW(windows::core::PCWSTR(w.as_ptr()), Some(&mut n), None, None) }.is_ok() { return n as f32 / 1e9; } 0.0 }
    #[cfg(not(windows))] { Command::new("df").args(["-Pk"]).arg(&d).output().ok().and_then(|o| String::from_utf8_lossy(&o.stdout).lines().nth(1)?.split_whitespace().nth(3)?.parse::<f32>().ok()).map(|k| k * 1024.0 / 1e9).unwrap_or(0.0) }
}

// ---------- the folder ----------
/// "ai" next to the program. When Windows does not allow to write there (for example C:\Program Files), the folder with the settings.
pub fn dir() -> PathBuf {
    static D: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new(); D.get_or_init(|| {
        if let Some(d) = std::env::var_os("PVAI_OWN") { return d.into(); } let far = store::data_dir().join("ai"); let Some(d) = std::env::current_exe().ok().and_then(|e| Some(e.parent()?.join("ai"))) else { return far };
        if d.join("models").is_dir() { return d; } if far.join("models").is_dir() { return far; }
        let p = d.with_file_name(format!("pvai-{}.tmp", std::process::id())); let ok = std::fs::write(&p, b"x").is_ok(); let _ = std::fs::remove_file(&p); if ok { d } else { far }
    }).clone()
}
pub fn engine() -> Option<PathBuf> { let p = dir().join("ollama").join(if cfg!(windows) { "ollama.exe" } else { "ollama" }); if p.is_file() { return Some(p); } if cfg!(windows) { None } else { ai::ollama() } }
/// The program has an AI of its own (at least one model was completely loaded).
pub fn there() -> bool { std::env::var_os("PVAI_AI").is_none() && engine().is_some() && std::fs::read_dir(dir().join("models/manifests/registry.ollama.ai/library")).is_ok_and(|l| l.flatten().any(|m| std::fs::read_dir(m.path()).is_ok_and(|mut x| x.next().is_some()))) }

// ---------- running it ----------
static PORT: AtomicU16 = AtomicU16::new(0);
static RUN: Mutex<Option<Child>> = Mutex::new(None);
pub fn address() -> String { format!("http://127.0.0.1:{}", match PORT.load(SeqCst) { 0 => 11501, p => p }) }
fn answers(p: u16) -> bool { matches!(ai::quick(&format!("http://127.0.0.1:{p}/api/version"), &[], None, 3), Ok((200, s)) if s.contains("version")) }
/// Starts it when it sleeps. Another window of the program may have started it already.
pub fn start() -> Result<(), String> {
    let mut run = RUN.lock().unwrap_or_else(|e| e.into_inner()); let p = PORT.load(SeqCst); if p != 0 && answers(p) { return Ok(()); }
    let Some(x) = engine() else { return Err(t("The AI on this computer does not answer.").into()) }; let d = dir(); std::fs::create_dir_all(d.join("models")).map_err(|e| e.to_string())?; if let Some(mut c) = run.take() { let _ = c.kill(); let _ = c.wait(); }
    for p in 11501..11506u16 {
        if answers(p) { PORT.store(p, SeqCst); return Ok(()); }
        let mut c = Command::new(&x); for (k, _) in std::env::vars_os() { if k.to_string_lossy().to_uppercase().starts_with("OLLAMA_") { c.env_remove(k); } }
        // everything it writes stays in this folder; it never talks to a computer outside except for getting a model
        c.arg("serve").current_dir(&d).env("OLLAMA_MODELS", d.join("models")).env("OLLAMA_HOST", format!("127.0.0.1:{p}")).env("OLLAMA_NO_CLOUD", "1").env("OLLAMA_MAX_LOADED_MODELS", "1").env("OLLAMA_NUM_PARALLEL", "1").env("LLAMA_ARG_FIT_TARGET", "300").env(if cfg!(windows) { "USERPROFILE" } else { "HOME" }, &d).stdin(Stdio::null());
        match File::create(d.join("log.txt")) { Ok(f) => { if let Ok(g) = f.try_clone() { c.stdout(g); } c.stderr(f); } Err(_) => { c.stdout(Stdio::null()).stderr(Stdio::null()); } }
        ai::hide(&mut c); let mut k = c.spawn().map_err(|e| e.to_string())?; tie(&k);
        for _ in 0..60 { std::thread::sleep(Duration::from_millis(300)); if answers(p) { PORT.store(p, SeqCst); *run = Some(k); return Ok(()); } if k.try_wait().is_ok_and(|s| s.is_some()) { break; } }
        let _ = k.kill(); let _ = k.wait();
    }
    Err(t("The AI on this computer does not answer.").into())
}
/// Windows ends the AI together with the program, also after a crash.
fn tie(_c: &Child) {
    #[cfg(windows)] { use std::os::windows::io::AsRawHandle; use windows::Win32::{Foundation::HANDLE, System::JobObjects::*}; static JOB: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
        // SAFETY: plain calls of Windows with sizes that are right; the job stays open until the program ends
        unsafe { let j = *JOB.get_or_init(|| { let Ok(j) = CreateJobObjectW(None, None) else { return 0 }; let mut i = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default(); i.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE; let _ = SetInformationJobObject(j, JobObjectExtendedLimitInformation, &i as *const _ as *const _, std::mem::size_of_val(&i) as u32); j.0 as usize }); if j != 0 { let _ = AssignProcessToJobObject(HANDLE(j as *mut _), HANDLE(_c.as_raw_handle())); } } }
}
/// Ends it, when the program closes.
pub fn end() { if let Some(mut c) = RUN.lock().unwrap_or_else(|e| e.into_inner()).take() { #[cfg(unix)] { let _ = Command::new("kill").arg(c.id().to_string()).status(); for _ in 0..20 { if c.try_wait().is_ok_and(|s| s.is_some()) { return; } std::thread::sleep(Duration::from_millis(100)); } } let _ = c.kill(); let _ = c.wait(); } PORT.store(0, SeqCst); }

// ---------- taking turns on the graphics card ----------
static LOADED: AtomicBool = AtomicBool::new(false);
static NO_CARD: AtomicBool = AtomicBool::new(false);
/// Is the graphics card so full of other programs that the processor is quicker? (Measured: 5 words a second there, half a word on a full card.) Asked anew whenever the model is not loaded.
fn too_full(card: f32, used: f32, size: f32) -> bool { card >= 3.5 && used > 0.0 && card - used < size * 0.7 }
static SLOW: Mutex<Option<std::time::Instant>> = Mutex::new(None);
/// How quick an answer was: a card that writes less than 3 words a second is worse than the processor. It gets another chance after half an hour.
pub fn felt(words: f64, seconds: f64) { if words >= 12.0 && seconds > 0.0 && words / seconds < 3.0 && !NO_CARD.load(SeqCst) && Pc::here().card >= 3.5 { store::log(&format!("AI: only {:.1} words a second on the graphics card, using the processor", words / seconds)); *SLOW.lock().unwrap_or_else(|e| e.into_inner()) = Some(std::time::Instant::now()); NO_CARD.store(true, SeqCst); } }
pub fn choose_place(m: &str) { if SLOW.lock().unwrap_or_else(|e| e.into_inner()).is_some_and(|t| t.elapsed().as_secs() < 1800) { return; } if ai::is_loaded(m) { return; } let p = Pc::here(); let full = too_full(p.card, p.used, model(m).map(|m| m.size).unwrap_or(3.4)); if NO_CARD.swap(full, SeqCst) != full { store::log(if full { "AI: the graphics card is full, using the processor" } else { "AI: using the graphics card" }); } }
/// Settings for a question; without the card when it is full.
pub fn options(mut o: serde_json::Value) -> serde_json::Value { if NO_CARD.load(SeqCst) { o["num_gpu"] = 0.into(); } o }
pub fn on_processor() -> bool { NO_CARD.load(SeqCst) }
/// The AI is going to work: the bird models leave the card if both do not fit.
pub fn my_turn() { let p = Pc::here(); if p.card >= 3.5 && p.card - 0.5 < p.birds + 4.3 { brain::rest(); } LOADED.store(true, SeqCst); }
/// Birds are going to be named: the AI leaves the card if both do not fit. It comes back with the next question.
pub fn birds_turn() { if !LOADED.swap(false, SeqCst) { return; } let p = Pc::here(); if p.card >= 3.5 && p.card - 0.5 < p.birds + 4.3 { ai::rest(); } }

// ---------- getting it ----------
const FROM: &str = "https://github.com/ollama/ollama/releases/download/v0.40.26/ollama-windows-amd64.zip";
/// The file has 1.8 GB, most of it for one kind of graphics card. The end of it is enough: Ollama itself and what works with every card (Vulkan), 38 MB.
const WHOLE: u64 = 1_812_044_673;
struct Part { from: u64, sum: &'static str }
const SMALL: Part = Part { from: 1_774_199_039, sum: "05f33bb6c00a69d89e365cc2196cc7cb8c9321fd5053f7a9a76ea99ffd0f94f6" };
/// The same with what only NVIDIA cards can use, 740 MB. There it writes 4 to 10 times quicker than Vulkan (measured on a laptop with an RTX 3060).
const NVIDIA: Part = Part { from: 1_071_319_666, sum: "c25a1f2bcdaa501672589f2983f8e415119a45b215286f6575ddf6627d4c1ddc" };
/// Shows the end of a large file as if the whole file was there.
struct Tail { f: File, from: u64, at: u64 }
impl Read for Tail { fn read(&mut self, b: &mut [u8]) -> std::io::Result<usize> { if self.at < self.from { return Err(std::io::Error::other("not here")); } self.f.seek(SeekFrom::Start(self.at - self.from))?; let n = self.f.read(b)?; self.at += n as u64; Ok(n) } }
impl Seek for Tail { fn seek(&mut self, p: SeekFrom) -> std::io::Result<u64> { let n = match p { SeekFrom::Start(n) => n as i64, SeekFrom::Current(n) => self.at as i64 + n, SeekFrom::End(n) => WHOLE as i64 + n }; if n < 0 { return Err(std::io::Error::other("before the start")); } self.at = n as u64; Ok(self.at) } }
fn unpack(part: &Path, from: u64, to: &Path) -> Result<(), String> {
    let e = |e: &dyn std::fmt::Display| e.to_string(); let mut z = zip::ZipArchive::new(Tail { f: File::open(part).map_err(|x| e(&x))?, from, at: from }).map_err(|x| e(&x))?;
    let there: Vec<usize> = (0..z.len()).filter(|i| z.by_index_raw(*i).is_ok_and(|f| f.header_start() >= from)).collect(); if there.len() < 10 { return Err("the file of Ollama is not complete".into()); }
    for i in there { let mut f = z.by_index(i).map_err(|x| e(&x))?; let Some(n) = f.enclosed_name() else { continue }; let p = to.join(n); if f.is_dir() { std::fs::create_dir_all(&p).map_err(|x| e(&x))?; continue; } if let Some(d) = p.parent() { std::fs::create_dir_all(d).map_err(|x| e(&x))?; } { let mut o = std::io::BufWriter::with_capacity(4 << 20, File::create(&p).map_err(|x| e(&x))?); std::io::copy(&mut f, &mut o).map_err(|x| e(&x))?; std::io::Write::flush(&mut o).map_err(|x| e(&x))?; } } Ok(())
}
/// The part of Ollama that fits the graphics card.
fn my_part() -> Part { let big = match std::env::var("PVAI_ENGINE") { Ok(e) => e == "nvidia", _ => brain::card().is_some_and(|c| c.2 >= 3500 && c.1.to_uppercase().contains("NVIDIA")) }; if big { NVIDIA } else { SMALL } }
/// Ollama is here, with everything that this graphics card can use.
fn complete() -> bool { engine().is_some() && (!cfg!(windows) || my_part().from == SMALL.from || dir().join("ollama/lib/ollama/cuda_v13").is_dir()) }
/// What Ollama adds to the download, in GB.
pub fn extra() -> f32 { if complete() { 0.0 } else { (WHOLE - my_part().from) as f32 / 1e9 } }
fn get_engine(stop: &AtomicBool, told: &impl Fn(u8, f32)) -> Result<(), String> {
    if complete() { return Ok(()); } if !cfg!(windows) && std::env::var_os("PVAI_ZIP").is_none() { return Err(t("Please install Ollama from its web page, then click “Look again”.").into()); }
    let no = || t("The download did not work. Check the internet connection and the free space on the disk, then try again.").to_string(); let p = my_part(); let want = WHOLE - p.from; let d = dir(); std::fs::create_dir_all(&d).map_err(|e| format!("{}\n{}: {e}", no(), d.display()))?; let part = d.join("ollama.part"); let len = || std::fs::metadata(&part).map(|m| m.len()).unwrap_or(0); if len() > want { let _ = std::fs::remove_file(&part); }
    for turn in 0..6 {
        if len() == want { break; } if turn > 0 { std::thread::sleep(Duration::from_secs(2)); }
        let f = std::fs::OpenOptions::new().create(true).append(true).open(&part).map_err(|e| e.to_string())?; let mut c = fetch::curl(); c.args(["-L", "--fail", "-s", "--connect-timeout", "20", "--speed-limit", "500", "--speed-time", "40", "-r", &format!("{}-{}", p.from + len(), WHOLE - 1), &std::env::var("PVAI_ZIP").unwrap_or_else(|_| FROM.into())]).stdin(Stdio::null()).stdout(f).stderr(Stdio::null()); ai::hide(&mut c); let mut k = c.spawn().map_err(|_| no())?;
        loop { if stop.load(SeqCst) { let _ = k.kill(); let _ = k.wait(); return Err(t("Stopped.").into()); } told(0, len() as f32 / want as f32); if k.try_wait().map_err(|e| e.to_string())?.is_some() { break; } if len() > want { let _ = k.kill(); let _ = k.wait(); break; } std::thread::sleep(Duration::from_millis(200)); }
        if len() > want { let _ = std::fs::remove_file(&part); }
    }
    if len() != want { return Err(no()); } told(0, 1.0); if fetch::sum(&part).map_err(|e| e.to_string())? != p.sum { let _ = std::fs::remove_file(&part); return Err(t("The file from Ollama could not be checked, so it was not used.").into()); }
    let tmp = d.join("ollama.new"); let _ = std::fs::remove_dir_all(&tmp); unpack(&part, p.from, &tmp)?; let to = d.join("ollama"); end(); let _ = std::fs::remove_dir_all(&to); std::fs::rename(&tmp, &to).map_err(|e| e.to_string())?; let _ = std::fs::remove_file(&part); Ok(())
}
/// Gets Ollama (step 0) and the model (step 1) into the folder of the program. A stopped download goes on the next time.
pub fn set_up(id: &str, stop: &AtomicBool, told: impl Fn(u8, f32)) -> Result<(), String> {
    if let Some(m) = model(id) { match Pc::here().fit(m) { Fit::NoDisk => return Err(format!("{} {:.0} GB: {}", t("There is not enough free space on the disk. Needed:"), m.size + 2.0 + extra() * 2.5, dir().display())), Fit::NoMemory if std::env::var_os("PVAI_TEST").is_none() => return Err(t("This model is too large for this computer.").into()), _ => {} } }
    get_engine(stop, &told)?; told(1, 0.0); start()?; ai::pull_from(&address(), id, stop, |x| told(1, x))
}
/// Deletes a model from the disk.
pub fn drop_model(id: &str) -> Result<(), String> { start()?; ai::delete(&address(), id) }

#[cfg(test)] mod tests {
    use super::*;
    fn pc(ram: f32, card: f32, birds: f32, disk: f32, cores: usize) -> Pc { Pc { ram, card, card_name: String::new(), birds, disk, cores, used: 0.0 } }
    #[test] fn the_advice_fits_the_computer() {
        let b = |p: Pc| p.best().map(|m| m.id);
        // a laptop with 6 GB on the card: the middle one is quick, but takes turns with the heavy bird model
        let p = pc(16.0, 6.0, 2.5, 200.0, 16); assert_eq!(b(p.clone()), Some("qwen3.5:4b")); assert_eq!(p.fit(model("qwen3.5:4b").unwrap()), Fit::Fast(false)); assert_eq!(p.fit(model("qwen3.5:9b").unwrap()), Fit::Slow);
        assert_eq!(b(pc(32.0, 12.0, 2.5, 200.0, 16)), Some("qwen3.5:9b")); assert_eq!(pc(32.0, 12.0, 2.5, 200.0, 16).fit(&MODELS[3]), Fit::Fast(true)); assert_eq!(b(pc(32.0, 8.0, 0.5, 200.0, 16)), Some("qwen3.5:4b")); assert_eq!(b(pc(8.0, 4.0, 0.5, 200.0, 8)), Some("qwen3.5:2b"));
        // no graphics card: room for Windows and RAW photos stays free
        assert_eq!(b(pc(16.0, 0.0, 0.5, 200.0, 12)), Some("qwen3.5:4b")); assert_eq!(b(pc(16.0, 0.0, 0.5, 200.0, 4)), Some("gemma4:e2b")); assert_eq!(b(pc(7.8, 0.0, 0.5, 200.0, 8)), Some("qwen3.5:2b")); assert_eq!(b(pc(4.0, 0.0, 0.5, 200.0, 4)), None);
        // a full disk
        assert_eq!(pc(32.0, 12.0, 2.5, 5.5, 16).fit(&MODELS[3]), Fit::NoDisk); assert_eq!(b(pc(32.0, 12.0, 2.5, 5.5, 16)).map(|x| x != "qwen3.5:9b"), Some(true)); assert_eq!(b(pc(32.0, 12.0, 2.5, 1.0, 16)), None);
    }
    #[test] fn the_end_of_a_zip_is_enough() { let f = std::env::temp_dir().join(format!("pvai-tail-{}", std::process::id())); std::fs::write(&f, b"end").unwrap(); let mut x = Tail { f: File::open(&f).unwrap(), from: WHOLE - 3, at: 0 }; assert!(x.read(&mut [0; 2]).is_err()); assert_eq!(x.seek(SeekFrom::End(-3)).unwrap(), WHOLE - 3); let mut s = String::new(); x.read_to_string(&mut s).unwrap(); assert_eq!(s, "end"); let _ = std::fs::remove_file(f); }
    #[test] fn a_full_card_is_left_alone() { assert!(too_full(5.85, 5.5, 3.4) && !too_full(5.85, 1.9, 3.4) && !too_full(5.85, 0.0, 3.4) && !too_full(0.0, 0.0, 3.4)); }
    #[test] fn free_room_is_known() { assert!(free(&std::env::temp_dir().join("not/there")) > 0.0); }
}
