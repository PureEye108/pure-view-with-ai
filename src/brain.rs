//! The models that recognize birds, run by ONNX Runtime: on the graphics card (DirectML, Windows) or on the processor.
//! Three sizes: light (BirdTrace), medium (BirdTrace + OSEA), heavy (BirdTrace + BioCLIP 2.5). Everything stays on this computer.
use crate::{decode::Pic, store};
use fast_image_resize::FilterType;
use ort::{session::{builder::GraphOptimizationLevel, Session}, value::Tensor};
use rayon::prelude::*;
use std::{path::{Path, PathBuf}, sync::{atomic::{AtomicBool, AtomicU8, Ordering::SeqCst}, Mutex, OnceLock}, time::Instant};

/// How the points of the models are joined. Found with 279 public photos and checked with 521 others (see the notes of the project).
pub struct Mix { pub trace: f32, pub osea: f32, pub clip: f32, /// weight of place and month
    pub place: f32, /// from this share on the app says "sure"
    pub sure: f32 }
pub const MIX: [Mix; 3] = [Mix { trace: 0.75, osea: 0.0, clip: 0.0, place: 0.6, sure: 0.98 }, Mix { trace: 0.5, osea: 0.3, clip: 0.0, place: 0.45, sure: 0.90 }, Mix { trace: 0.3, osea: 0.0, clip: 0.3, place: 0.45, sure: 0.95 }];
pub fn mix(level: u8) -> &'static Mix { &MIX[(level.clamp(1, 3) - 1) as usize] }
const FILES: [&[&str]; 3] = [&["birdtrace.onnx"], &["birdtrace.onnx", "osea.onnx"], &["birdtrace.onnx", "bioclip-gpu.onnx", "bioclip-cpu.onnx", "bioclip.bin", "bioclip-names.bin"]];

/// The size the user has chosen: 1 light, 2 medium, 3 heavy.
static LEVEL: AtomicU8 = AtomicU8::new(1);
static NO_CARD: AtomicBool = AtomicBool::new(false);
pub fn level() -> u8 { let l = LEVEL.load(SeqCst); (1..=l).rev().find(|l| have(*l)).unwrap_or(1) }
pub fn choose(l: u8, card: bool) { let l = l.clamp(1, 3); let a = LEVEL.swap(l, SeqCst) != l; let b = NO_CARD.swap(!card, SeqCst) == card; if a || b { *lock(&BRAIN) = None; *lock(&FINDER) = None; } }
fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> { m.lock().unwrap_or_else(|e| e.into_inner()) }

fn beside() -> Option<PathBuf> { std::env::current_exe().ok()?.parent().map(|p| p.to_path_buf()) }
/// Where the model files are: beside the program, or in the app's data folder.
pub fn file(name: &str) -> Option<PathBuf> { let mut v = vec![]; if let Some(d) = std::env::var_os("PVAI_MODELS") { v.push(PathBuf::from(d)); } if let Some(b) = beside() { v.push(b.join("models")); v.push(b.join("../Resources/models")); } v.push(store::data_dir().join("models")); v.into_iter().map(|d| d.join(name)).find(|p| p.is_file()) }
/// The heavy model has its numbers in a separate file that must lie in the same folder. When the program has downloaded that file, it lies in the data folder, so the small part is put beside it.
fn whole(name: &str) -> Option<PathBuf> {
    let p = file(name)?; if !matches!(name, "bioclip-gpu.onnx" | "bioclip-cpu.onnx") { return Some(p); } let b = file("bioclip.bin")?; if b.parent() == p.parent() { return Some(p); }
    let to = b.with_file_name(name); let len = |p: &PathBuf| std::fs::metadata(p).map(|m| m.len()).ok(); if len(&to) != len(&p) { std::fs::copy(&p, &to).ok()?; } Some(to)
}
/// Are the bird models here, whether they are wanted or not?
pub fn there() -> bool { FILES[0].iter().all(|f| file(f).is_some()) && file("birds.dat").is_some() }
pub fn have(l: u8) -> bool { !crate::store::simple() && FILES[(l.clamp(1, 3) - 1) as usize].iter().all(|f| file(f).is_some()) && file("birds.dat").is_some() }

// ---------- large files that came in parts ----------
static JOINING: AtomicBool = AtomicBool::new(false);
pub fn joining() -> bool { JOINING.load(SeqCst) }
/// Large model files can come in parts: `models/parts/parts.txt` has a line for each file (name, size, SHA-256), the parts are called name.001, name.002 ... They are put together once and checked; only then the parts are deleted.
pub fn join() {
    let Some(d) = std::env::var_os("PVAI_MODELS").map(PathBuf::from).or_else(|| Some(beside()?.join("models"))) else { return }; let Ok(l) = std::fs::read_to_string(d.join("parts").join("parts.txt")) else { return }; JOINING.store(true, SeqCst);
    for l in l.lines() { let v: Vec<&str> = l.split_whitespace().collect(); let [name, size, sum] = v[..] else { continue }; if name.contains(['/', '\\']) { continue; } if let Err(e) = join_one(&d, name, size.parse().unwrap_or(0), sum) { store::log(&format!("{name}: {e}")); } }
    JOINING.store(false, SeqCst);
}
fn join_one(d: &Path, name: &str, size: u64, sum: &str) -> Result<(), String> {
    use {sha2::Digest, std::io::Write}; let e = |e: std::io::Error| e.to_string(); let to = d.join(name); let part = |i: usize| d.join("parts").join(format!("{name}.{i:03}")); let clean = || { let mut i = 1; while part(i).is_file() { let _ = std::fs::remove_file(part(i)); i += 1; } };
    if std::fs::metadata(&to).is_ok_and(|m| m.len() == size) { clean(); return Ok(()); } if !part(1).is_file() { return Ok(()); }
    let tmp = d.join(format!("{name}.tmp")); let mut f = std::fs::File::create(&tmp).map_err(e)?; let mut h = sha2::Sha256::new(); let (mut i, mut n) = (1, 0u64); while part(i).is_file() { let b = std::fs::read(part(i)).map_err(e)?; h.update(&b); n += b.len() as u64; f.write_all(&b).map_err(e)?; i += 1; } f.sync_all().map_err(e)?; drop(f);
    if n != size || h.finalize().iter().map(|x| format!("{x:02x}")).collect::<String>() != sum { let _ = std::fs::remove_file(&tmp); return Err(format!("the parts are not complete ({n} of {size})")); }
    std::fs::rename(&tmp, &to).map_err(e)?; clean(); Ok(())
}

static ENV: OnceLock<Result<ort::environment::Environment, String>> = OnceLock::new();
fn env() -> Result<&'static ort::environment::Environment, String> {
    ENV.get_or_init(|| {
        let n = if cfg!(windows) { "onnxruntime.dll" } else if cfg!(target_os = "macos") { "libonnxruntime.dylib" } else { "libonnxruntime.so" };
        // beside the program first: Windows then also takes the DirectML.dll that lies there and not its own older one
        let f = beside().map(|b| b.join(n)).filter(|f| f.is_file()).or_else(|| file(n)).ok_or_else(|| format!("{n} is missing"))?;
        ort::init_from(&f).map_err(|e| e.to_string())?.with_name("birds").build().map_err(|e| e.to_string())
    }).as_ref().map_err(|e| e.clone())
}
/// The graphics card with the most memory of its own: number, name, memory in MB. Laptops often have a small one inside the processor as number 0.
pub fn card() -> Option<(i32, String, u64)> {
    #[cfg(windows)] { static C: OnceLock<Option<(i32, String, u64)>> = OnceLock::new(); C.get_or_init(|| {
        use windows::Win32::Graphics::Dxgi::{CreateDXGIFactory1, IDXGIFactory1}; let mut best: Option<(i32, String, u64)> = None;
        // SAFETY: only asks Windows for the list of graphics cards
        unsafe { let f = CreateDXGIFactory1::<IDXGIFactory1>().ok()?; let mut i = 0; while let Ok(a) = f.EnumAdapters1(i) { if let Ok(d) = a.GetDesc1() { let m = d.DedicatedVideoMemory as u64 >> 20; if d.Flags & 2 == 0 && best.as_ref().is_none_or(|b| m > b.2) { best = Some((i as i32, String::from_utf16_lossy(&d.Description).trim_end_matches('\0').to_string(), m)); } } i += 1; } } best
    }).clone() }
    #[cfg(not(windows))] { None }
}
pub fn uses_card() -> bool { !NO_CARD.load(SeqCst) && card().is_some_and(|c| c.2 >= 900) }

struct Net { s: Session, pub gpu: bool }
impl Net {
    fn open(p: &Path, gpu: bool) -> Result<Net, String> {
        let f = |l: GraphOptimizationLevel| -> Result<Session, Box<dyn std::error::Error>> {
            let mut b = Session::builder(env()?)?.with_optimization_level(l).map_err(|e| e.to_string())?.with_log_level(ort::logging::LogLevel::Fatal).map_err(|e| e.to_string())?.with_quant_qdq(false).map_err(|e| e.to_string())?;
            if gpu { b = b.with_memory_pattern(false).map_err(|e| e.to_string())?.with_execution_providers([ort::ep::DirectML::default().with_device_id(card().map(|c| c.0).unwrap_or(0)).build().error_on_failure()]).map_err(|e| e.to_string())?; }
            else { let n = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4); b = b.with_intra_threads((n * 2 / 3).clamp(1, 12)).map_err(|e| e.to_string())?.with_intra_op_spinning(false).map_err(|e| e.to_string())?; }
            Ok(b.commit_from_file(p)?)
        };
        let mut r = f(GraphOptimizationLevel::All); if gpu && r.is_err() { r = f(GraphOptimizationLevel::Level1); }
        r.map(|s| Net { s, gpu }).map_err(|e| format!("{}: {e}", p.file_name().unwrap_or_default().to_string_lossy()))
    }
    fn run(&mut self, shape: &[usize], d: Vec<f32>) -> Result<Vec<Vec<f32>>, String> {
        let t = Tensor::from_array((shape.to_vec(), d)).map_err(|e| e.to_string())?; let o = self.s.run(ort::inputs![t]).map_err(|e| e.to_string())?;
        (0..o.len()).map(|i| o[i].try_extract_tensor::<f32>().map(|x| x.1.to_vec()).map_err(|e| e.to_string())).collect()
    }
}
/// On the card if possible; if that fails, on the processor.
fn open(gpu_file: &str, cpu_file: &str) -> Result<Net, String> {
    if uses_card() { match whole(gpu_file).ok_or("missing".to_string()).and_then(|p| Net::open(&p, true)) { Ok(n) => return Ok(n), Err(e) => store::log(&format!("graphics card: {e}")) } }
    Net::open(&whole(cpu_file).ok_or_else(|| format!("{cpu_file} is missing"))?, false)
}

// ---------- finding the bird ----------
static FINDER: Mutex<Option<Result<Net, String>>> = Mutex::new(None);
/// The numbers of the network that finds birds, people and animals (640 × 640). Nothing when ONNX Runtime is not there.
pub fn find(d: &[f32]) -> Option<Vec<f32>> {
    let mut f = lock(&FINDER); let n = f.get_or_insert_with(|| { let r = open("finder.onnx", "finder.onnx"); if let Err(e) = &r { store::log(&format!("finder: {e}")); } r }).as_mut().ok()?;
    match n.run(&[1, 3, 640, 640], d.to_vec()) { Ok(mut v) if !v.is_empty() => Some(v.swap_remove(0)), Ok(_) => None, Err(e) => { store::log(&format!("finder: {e}")); *f = Some(Err(e)); None } }
}

// ---------- naming it ----------
struct Brain { level: u8, trace: Net, osea: Option<Net>, clip: Option<(Net, Vec<i8>)> }
static BRAIN: Mutex<Option<Brain>> = Mutex::new(None);
pub struct Look { /// natural logarithm of the share of every bird, already weighted, without the place
    pub points: Vec<f32>, /// 1216 numbers that say how this bird looks
    pub print: Vec<i8>, pub level: u8 }
pub struct Maps<'a> { pub birds: usize, pub trace: &'a [Vec<u32>], pub osea: &'a [Vec<u32>] }
const NONE: f32 = -60.0; const DIM: usize = 1024;

fn picture(c: &Pic, n: usize, f: FilterType, mean: [f32; 3], std: [f32; 3], mirror: bool, d: &mut Vec<f32>) {
    let r = c.resized_with(n, n, f); for k in 0..3 { for y in 0..n { for x in 0..n { let sx = if mirror { n - 1 - x } else { x }; d.push((r.px[(y * n + sx) * 4 + k] as f32 / 255.0 - mean[k]) / std[k]); } } }
}
/// Points of a model become shares of the common list of birds.
fn shares(raw: &[f32], to: Option<&[Vec<u32>]>, birds: usize) -> Result<Vec<f32>, String> {
    if raw.iter().any(|x| !x.is_finite()) { return Err("the model gave no numbers".into()); }
    let mut v = vec![f32::NEG_INFINITY; birds]; match to { Some(m) => for (s, l) in raw.iter().zip(m) { for i in l { let x = &mut v[*i as usize]; *x = x.max(*s); } }, None => for (x, s) in v.iter_mut().zip(raw) { *x = *s; } }
    let top = v.iter().copied().fold(f32::MIN, f32::max); let sum = v.iter().map(|x| (x - top).exp()).sum::<f32>().ln() + top; for x in &mut v { *x = (*x - sum).max(NONE); } Ok(v)
}
impl Brain {
    fn open(level: u8) -> Result<Brain, String> {
        Ok(Brain { level, trace: open("birdtrace.onnx", "birdtrace.onnx")?, osea: if level == 2 { Some(open("osea.onnx", "osea.onnx")?) } else { None }, clip: if level == 3 { let n = std::fs::read(file("bioclip-names.bin").ok_or("bioclip-names.bin is missing")?).map_err(|e| e.to_string())?; Some((open("bioclip-gpu.onnx", "bioclip-cpu.onnx")?, n.into_iter().map(|b| b as i8).collect())) } else { None } })
    }
    fn look(&mut self, c: &Pic, m: &Maps) -> Result<Look, String> {
        let w = mix(self.level); let mut d = Vec::with_capacity(3 * 384 * 384); picture(c, 384, FilterType::CatmullRom, [0.0; 3], [1.0; 3], false, &mut d); let o = self.trace.run(&[1, 3, 384, 384], d)?;
        let mut points: Vec<f32> = shares(o.first().ok_or("no answer")?, Some(m.trace), m.birds)?.into_iter().map(|x| x * w.trace).collect();
        let print = o.get(1).map(|p| { let n = p.iter().map(|x| x * x).sum::<f32>().sqrt().max(1e-9); p.iter().map(|x| (x / n * 700.0).round().clamp(-127.0, 127.0) as i8).collect() }).unwrap_or_default();
        if let Some(n) = &mut self.osea { let mut d = Vec::with_capacity(6 * 224 * 224); for f in [false, true] { picture(c, 224, FilterType::Box, [0.485, 0.456, 0.406], [0.229, 0.224, 0.225], f, &mut d); } let o = n.run(&[2, 3, 224, 224], d)?; let o = o.first().ok_or("no answer")?; let h = o.len() / 2; let r: Vec<f32> = (0..h).map(|i| (o[i] + o[h + i]) / 1.8).collect(); for (a, b) in points.iter_mut().zip(shares(&r, Some(m.osea), m.birds)?) { *a += b * w.osea; } }
        if let Some((n, names)) = &mut self.clip {
            if names.len() != m.birds * DIM { return Err("bioclip-names.bin does not fit".into()); }
            let mut d = Vec::with_capacity(3 * 224 * 224); picture(c, 224, FilterType::CatmullRom, [0.48145466, 0.4578275, 0.40821073], [0.26862954, 0.261_302_6, 0.275_777_1], false, &mut d); let o = n.run(&[1, 3, 224, 224], d)?; let x = o.first().filter(|x| x.len() == DIM).ok_or("no answer")?; let l = x.iter().map(|x| x * x).sum::<f32>().sqrt().max(1e-9);
            let r: Vec<f32> = names.par_chunks_exact(DIM).map(|r| { let (mut s, mut q) = (0f32, 0f32); for (a, b) in r.iter().zip(x) { let a = *a as f32; s += a * b; q += a * a; } 98.8645 * s / l / q.sqrt().max(1.0) }).collect(); for (a, b) in points.iter_mut().zip(shares(&r, None, m.birds)?) { *a += b * w.clip; }
        }
        Ok(Look { points, print, level: self.level })
    }
    fn gpu(&self) -> bool { self.trace.gpu }
}
/// Takes the models out of the memory of the graphics card, if they are not at work.
pub fn rest() { if let Ok(mut b) = BRAIN.try_lock() { *b = None; } }
/// Looks at a bird that was cut out.
pub fn look(c: &Pic, m: &Maps) -> Result<Look, String> {
    crate::own::birds_turn();
    let want = level(); let mut b = lock(&BRAIN); if b.as_ref().is_none_or(|b| b.level != want) { *b = None; *b = Some(Brain::open(want)?); } let r = b.as_mut().unwrap().look(c, m);
    // the graphics card can fail while running (driver, too little memory): from now on the processor
    if let Err(e) = &r { store::log(&format!("naming: {e}")); if b.as_ref().unwrap().gpu() { NO_CARD.store(true, SeqCst); *b = None; *b = Some(Brain::open(want)?); return b.as_mut().unwrap().look(c, m); } *b = None; } r
}

// ---------- which size fits this computer ----------
#[derive(Clone, Debug)]
pub struct Test { pub card: Option<(String, u64)>, pub cores: usize, /// memory in GB, 0 when not known
    pub memory: f32, /// seconds for one bird with the light models on this computer
    pub light: f32, pub best: u8 }
pub fn memory() -> f32 {
    #[cfg(windows)] { use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX}; let mut m = MEMORYSTATUSEX { dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() }; /* SAFETY: the size is set */ if unsafe { GlobalMemoryStatusEx(&mut m) }.is_ok() { return m.ullTotalPhys as f32 / 1073741824.0; } }
    #[cfg(target_os = "linux")] { if let Some(k) = std::fs::read_to_string("/proc/meminfo").ok().and_then(|s| s.lines().next()?.split_whitespace().nth(1)?.parse::<f32>().ok()) { return k / 1048576.0; } }
    0.0
}
pub fn advise(card_mb: u64, cores: usize, memory: f32, light: f32) -> u8 { if card_mb >= 3800 && memory >= 7.0 { 3 } else if light > 1.2 || cores < 4 || (memory > 0.0 && memory < 3.8) { 1 } else { 2 } }
pub fn test(m: &Maps) -> Test {
    let c = Pic { w: 400, h: 400, px: (0..640_000usize).map(|i| if i % 4 == 3 { 255 } else { (i * 31 % 251) as u8 }).collect() }; let mut light = 99.0;
    if let Ok(mut b) = Brain::open(1) { let _ = b.look(&c, m); let t = Instant::now(); if b.look(&c, m).is_ok() && b.look(&c, m).is_ok() { light = t.elapsed().as_secs_f32() / 2.0; } }
    let cores = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(2); let g = card().filter(|c| c.2 >= 900); let memory = memory(); Test { best: advise(g.as_ref().map(|c| c.2).unwrap_or(0), cores, memory, light), card: g.map(|c| (c.1, c.2)), cores, memory, light }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn advice() { assert_eq!([advise(6144, 16, 16.0, 0.03), advise(0, 8, 16.0, 0.4), advise(0, 2, 4.0, 0.9), advise(2048, 8, 8.0, 0.1), advise(0, 8, 8.0, 3.0)], [3, 2, 1, 2, 1]); }
    #[test] fn parts_are_joined() {
        use sha2::Digest; let d = std::env::temp_dir().join(format!("pvai-join-{}", std::process::id())); let _ = std::fs::remove_dir_all(&d); std::fs::create_dir_all(d.join("parts")).unwrap(); let s: String = sha2::Sha256::digest(b"abcdef").iter().map(|x| format!("{x:02x}")).collect();
        std::fs::write(d.join("parts/m.001"), b"abc").unwrap(); assert!(join_one(&d, "m", 6, &s).is_err()); assert!(!d.join("m").exists() && d.join("parts/m.001").exists(), "nothing is lost when a part is missing");
        std::fs::write(d.join("parts/m.002"), b"def").unwrap(); join_one(&d, "m", 6, &s).unwrap(); assert_eq!(std::fs::read(d.join("m")).unwrap(), b"abcdef"); assert!(!d.join("parts/m.001").exists()); join_one(&d, "m", 6, &s).unwrap(); let _ = std::fs::remove_dir_all(&d);
    }
    #[test] fn far_points_are_kept() { let v = shares(&[-97.0, -137.0, -99.0], Some(&[vec![0, 1], vec![2], vec![]]), 4).unwrap(); assert!((v[0].exp() - 0.5).abs() < 1e-3 && (v[0] - v[1]).abs() < 1e-6 && (v[2] + 40.7).abs() < 0.1 && v[3] == NONE); assert!(shares(&[f32::NAN], None, 1).is_err()); }
}
