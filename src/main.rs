#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
//! Pure View with Ai: looks at photos quickly, rates, compares, edits and converts them.
mod ai; mod batch; mod brain; mod chimve; mod decode; mod deep; mod edit; mod extra; mod fetch; mod focus; mod know; mod lang; mod meta; mod raw; mod report; mod save; mod store; mod subject; mod sys; mod ui;
use std::path::{Path, PathBuf};

/// Commands without a window, also used by the tests:
///   --check FILES...                          opens every file and prints size and time
///   --convert OUT_FOLDER [--size N] [--format jpg] [--develop] FILES...
///   --rate STARS FILES...
///   --register, --unregister                  puts the app on the system's list of programs for pictures
fn cli(a: &[String]) -> Result<(), String> {
    let opt = |k: &str| a.iter().position(|x| x == k).and_then(|i| a.get(i + 1)).cloned();
    let with = ["--size", "--format", "--convert", "--rate", "--birds", "--level", "--ask", "--lang", "--model"];
    let mut files = vec![]; let mut skip = false;
    for x in a { if skip { skip = false; continue; } if with.contains(&x.as_str()) { skip = true; } else if !x.starts_with("--") { let p = PathBuf::from(x); if p.is_dir() { let mut v: Vec<PathBuf> = std::fs::read_dir(&p).map_err(|e| e.to_string())?.flatten().map(|e| e.path()).filter(|p| decode::is_picture(p)).collect(); v.sort(); files.extend(v); } else { files.push(p); } } }
    if a.iter().any(|x| x == "--check") {
        let (mut ok, mut bad) = (0, 0);
        for f in &files {
            let t = std::time::Instant::now(); let i = meta::read(f); let ti = t.elapsed(); let t = std::time::Instant::now(); let s = decode::open(f, 1920, a.iter().any(|x| x == "--develop")); let n = f.file_name().unwrap_or_default().to_string_lossy();
            match s { Ok(s) => { ok += 1; println!("ok   {n}: {}x{}, shown {}x{} in {} ms, info {} ms, {} stars, {} {}{}", s.full.0, s.full.1, s.pic.w, s.pic.h, t.elapsed().as_millis(), ti.as_millis(), i.rating, i.model, meta::date_text(i.taken), if s.developed { ", developed" } else { "" }); } Err(e) => { bad += 1; println!("FAIL {n}: {e}"); } }
        }
        println!("{ok} opened, {bad} not"); return Ok(());
    }
    if a.iter().any(|x| x == "--focus") { for f in &files { let t = std::time::Instant::now(); match focus::check(f) { Ok(r) => println!("{}: {:?} {:?} of {:?}; {:?} at {:?} blur {:?} best {:?} squares {} camera {:?} {} ms", f.display(), focus::verdict(r.on_subject), r.on_subject, r.subject, focus::verdict(r.at_spot), r.af.spots.first(), r.at_spot, r.best.map(|b| b.blur), r.cells.len(), r.af.camera, t.elapsed().as_millis()), Err(e) => println!("{}: {e}", f.display()) } } return Ok(()); }
    if a.iter().any(|x| x == "--get-animals") { fetch::now(&fetch::ANIMALS)?; println!("animal names ok: {}", know::have_animals()); return Ok(()); }
    // asks the AI on this computer without a window, for tests
    if let Some(q) = opt("--ask") {
        if let Some(n) = opt("--lang").and_then(|c| lang::LIST.iter().position(|l| l[0] == c)) { lang::set(n); } let t = std::time::Instant::now(); let r = ai::ready(0); println!("{r:?} after {:.1} s", t.elapsed().as_secs_f32()); let ai::Ready::Yes(l) = r else { return Err("no AI".into()) }; let m = opt("--model").unwrap_or(l[0].clone()); ai::wake(&m, !a.iter().any(|x| x == "--no-web")); println!("awake after {:.1} s", t.elapsed().as_secs_f32()); let t = std::time::Instant::now();
        let r = ai::ask(0, opt("--model").as_deref().unwrap_or(&l[0]), !a.iter().any(|x| x == "--no-web"), &[(true, q)], Box::new(|n, v| { println!("tool {n} {v}"); match n { "current_photo" => "photo 1 of 8\nbird: Violet Cuckoo (Tìm vịt tím; Latin: Chrysococcyx xanthorhynchus); sure\nISO: 800\nstars: 0".into(), _ => "done".into() } }), &Default::default(), |s| match s { ai::Step::Search(q) => println!("search {q}"), ai::Step::Read(u) => println!("read {u}"), _ => {} })?;
        println!("{:.1} s\n{}\n{:?}", t.elapsed().as_secs_f32(), r.text, r.pages); println!("{}", ai::where_is()); return Ok(());
    }
    // gets Ollama and the model without a window, for tests
    if a.iter().any(|x| x == "--setup-ai") { let last = std::cell::Cell::new(-1i32); ai::install(&Default::default(), |s, x| { let n = s as i32 * 100 + (x * 10.0) as i32 * 10; if n != last.get() { last.set(n); println!("step {s}: {:.0} %", x * 100.0); } })?; println!("{:?}", ai::ready(0)); return Ok(()); }
    if a.iter().any(|x| x == "--get-heavy") { fetch::now(&fetch::HEAVY)?; println!("heavy ok: {}", brain::have(3)); return Ok(()); }
    if a.iter().any(|x| x == "--report-test") { let c = report::Cfg { id: "0".repeat(32), names: true, errors: true, asked: true, log_at: 0 }; let s = store::Store::open(); report::names(&c, vec![report::Name { was: Some(("Alcedo atthis".into(), 0.91)), sure: "Probably".into(), list: vec!["Alcedo atthis".into()], right: Some("Halcyon smyrnensis".into()), country: "VN-2".into(), month: 5, level: 1, key: String::new() }], &s); println!("sent {}", report::all()); return report::message(&c.id, "Test message from the program", true); }
    if let Some(c) = opt("--birds") {
        let b = know::names().ok_or("birds.dat is missing")?; brain::choose(opt("--level").and_then(|s| s.parse().ok()).unwrap_or(1), !a.iter().any(|x| x == "--no-card")); eprintln!("level {} card {:?}", brain::level(), brain::card().filter(|_| brain::uses_card()));
        for f in &files { let t = std::time::Instant::now(); let i = meta::read(f); let mo = meta::date_parts(i.taken)[1] as usize; match b.look(f, 0) { Ok((s, _)) => { let at = b.birds().place(&c, i.gps); let l = b.rank(&s, &at, mo); let mut v = b.verdict(&s, &l); if v == know::Verdict::Sure && !b.birds().known(l[0].0, &at) { v = know::Verdict::Probably; } println!("{}|{}|{:?}|{}|{} ms", f.display(), if s.bird { "bird" } else if s.animal { "animal" } else { "-" }, v, l.iter().take(3).map(|x| { let n = b.name(x.0, &c); format!("{} / {} / {} {:.0}%", n.en, n.vi, n.sci, x.1 * 100.0) }).collect::<Vec<_>>().join("; "), t.elapsed().as_millis()) } Err(e) => println!("{}|{e}", f.display()) } } return Ok(());
    }
    if a.iter().any(|x| x == "--faces") { let mut l = vec![]; for f in &files { let t = std::time::Instant::now(); let r = know::faces(f)?; println!("{}: {} faces, {} ms", f.display(), r.len(), t.elapsed().as_millis()); for (x, _) in r { l.push((know::wide(&x.v), f.clone())); } } let v: Vec<Vec<f32>> = l.iter().map(|x| x.0.clone()).collect(); for g in know::together(&v) { println!("GROUP {}", g.iter().map(|i| l[*i].1.file_name().unwrap_or_default().to_string_lossy()).collect::<Vec<_>>().join(" ")); } return Ok(()); }
    if let Some(o) = opt("--convert") {
        let j = batch::Job { folder: Some(o.into()), size: if opt("--size").is_some() { batch::Size::LongSide } else { batch::Size::Keep }, amount: opt("--size").and_then(|s| s.parse().ok()).unwrap_or(2048), develop: a.iter().any(|x| x == "--develop"), save: save::SaveOpt { format: opt("--format").unwrap_or("jpg".into()), ..Default::default() }, ..Default::default() };
        let p = batch::Progress::default(); let t = std::time::Instant::now(); let v = batch::convert(&files, &j, &p); println!("{} converted in {:.1} s", v.len(), t.elapsed().as_secs_f32());
        let e = p.errors.into_inner().unwrap(); for x in &e { println!("FAIL {x}"); } return if e.is_empty() { Ok(()) } else { Err(format!("{} files had a problem", e.len())) };
    }
    if let Some(n) = opt("--rate").and_then(|n| n.parse().ok()) { for f in &files { let i = meta::read(f); meta::write_rating(f, n, i.label, true)?; println!("{}: {}", Path::new(f).display(), meta::read(f).rating); } return Ok(()); }
    if a.iter().any(|x| x == "--register" || x == "--unregister") { return sys::associate(a.iter().any(|x| x == "--register")); }
    #[cfg(windows)] if a.iter().any(|x| x == "--crash") { unsafe { std::ptr::read_volatile(8 as *const u32) }; }
    if a.iter().any(|x| x == "--version") { println!("Pure View with Ai {}", env!("CARGO_PKG_VERSION")); return Ok(()); }
    Err("Use: pure-view-with-ai [FILE or FOLDER] | --check FILES | --convert FOLDER [--size N] [--format jpg] [--develop] FILES | --rate STARS FILES".into())
}
/// A crash inside a library (not a Rust error) writes its place into log.txt before Windows closes the program.
#[cfg(windows)] fn note_crashes() {
    #[repr(C)] struct Rec { code: u32, flags: u32, next: *const Rec, at: usize, n: u32, info: [usize; 15] }
    #[repr(C)] struct Ptrs { rec: *const Rec, ctx: *const u8 }
    #[link(name = "kernel32")] extern "system" { fn SetUnhandledExceptionFilter(f: unsafe extern "system" fn(*const Ptrs) -> i32) -> usize; fn GetModuleHandleW(n: *const u16) -> usize; }
    unsafe extern "system" fn note(p: *const Ptrs) -> i32 { unsafe { let r = &*(*p).rec; let base = GetModuleHandleW(std::ptr::null()); store::log(&format!("crash {:08x} at {:x} (program + {:x}), version {}", r.code, r.at, r.at.wrapping_sub(base), env!("CARGO_PKG_VERSION"))); } 0 }
    unsafe { SetUnhandledExceptionFilter(note); }
}
fn main() {
    #[cfg(windows)] note_crashes();
    std::panic::set_hook(Box::new(|i| store::log(&format!("error: {i}"))));
    let _ = std::fs::create_dir_all(store::data_dir());
    let a: Vec<String> = std::env::args().skip(1).collect();
    if a.iter().any(|x| x.starts_with("--")) { brain::join(); if let Err(e) = cli(&a) { eprintln!("{e}"); std::process::exit(1); } return; }
    store::log(concat!("start ", env!("CARGO_PKG_VERSION"))); sys::taskbar_name(); std::thread::spawn(brain::join);
    let r = std::panic::catch_unwind(|| ui::run(a.first().map(PathBuf::from))).unwrap_or_else(|_| Err("The window failed.".into()));
    if let Err(e) = r {
        store::log(&e);
        // some computers have no OpenGL (virtual machines, Windows on ARM): try again with Direct3D
        #[cfg(windows)] if std::env::var_os("PVAI_D3D").is_none() { if let Ok(x) = std::env::current_exe() { if std::process::Command::new(x).args(&a).env("PVAI_D3D", "1").spawn().is_ok() { return; } } }
        rfd::MessageDialog::new().set_title("Pure View with Ai").set_description(format!("The window could not open.\n{e}")).show(); std::process::exit(1);
    }
}
