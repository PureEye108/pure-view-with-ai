//! Where photos were taken: GPS of the camera, the name of a town that somebody has written, a town found by itself, and good guesses.
//! The map and the 130,000 places are inside the program. Nothing here uses the internet.
use crate::{film::{util::{fold, km}, world::World}, lang, meta::Info};
use std::{collections::{HashMap, HashSet}, path::{Path, PathBuf}, sync::{Arc, Mutex, OnceLock, RwLock, RwLockReadGuard}};

/// The place of one photo. `hand`: somebody has written it; otherwise it comes from the GPS of the camera.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Spot { pub city: String, pub land: String, pub at: Option<(f64, f64)>, pub hand: bool, pub taken: i64 }
/// A town or another named place. `land` is the short name of the country: VN.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Town { pub name: String, pub other: String, pub land: String, pub at: Option<(f64, f64)> }
impl Town { pub fn same(&self, city: &str, land: &str) -> bool { self.land == land && self.name == city } pub fn long(&self) -> String { let c = country(&self.land); if c.is_empty() { self.name.clone() } else { format!("{}, {c}", self.name) } } }

static W: OnceLock<Arc<RwLock<World>>> = OnceLock::new();
/// The world, shared with the film part. Loading takes a moment, so it is done beside.
pub fn shared() -> Arc<RwLock<World>> { W.get_or_init(|| Arc::new(RwLock::new(World::load()))).clone() }
pub fn start(done: impl FnOnce() + Send + 'static) { static ONE: std::sync::Once = std::sync::Once::new(); let mut d = Some(done); ONE.call_once(|| { let d = d.take().unwrap(); std::thread::spawn(move || { shared(); d(); }); }); }
/// The world, when it is there already.
pub fn world() -> Option<RwLockReadGuard<'static, World>> { W.get().map(|w| w.read().unwrap_or_else(|e| e.into_inner())) }

/// Hoàng Sa and Trường Sa belong to Vietnam: a photo from there gets their own names.
fn islands(a: f64, o: f64) -> Option<&'static str> { if (15.5..=17.3).contains(&a) && (110.9..=113.1).contains(&o) { Some("Hoàng Sa") } else if (6.9..=11.8).contains(&a) && (111.3..=115.7).contains(&o) { Some("Trường Sa") } else { None } }
/// The town that people would name for this point.
pub fn near(w: &World, a: f64, o: f64) -> Town {
    if let Some(n) = islands(a, o) { return Town { name: n.into(), other: String::new(), land: "VN".into(), at: Some((a, o)) }; }
    w.near(a, o).map(town).unwrap_or_default()
}
fn town(p: &crate::film::world::Place) -> Town { Town { name: p.name.clone(), other: p.alt.clone(), land: p.cc.trim_end_matches('+').into(), at: Some((p.lat as f64, p.lon as f64)) } }
/// Searches a town by its name, also without the Vietnamese marks. Towns near `by` come first.
pub fn find(w: &World, q: &str, by: Option<(f64, f64)>, n: usize) -> Vec<Town> {
    let k = fold(q); let mut v: Vec<Town> = [("truong sa", 8.64, 111.92), ("hoang sa", 16.53, 111.61)].into_iter().filter(|x| k.len() > 2 && x.0.starts_with(&k)).map(|x| Town { name: if x.0 == "hoang sa" { "Hoàng Sa".into() } else { "Trường Sa".into() }, other: String::new(), land: "VN".into(), at: Some((x.1, x.2)) }).collect();
    for p in w.search(q, by, n) { let t = town(p); if !v.iter().any(|x| x.name == t.name && x.land == t.land && x.at.zip(t.at).is_some_and(|(a, b)| km(a, b) < 40.0)) { v.push(t); } } v.truncate(n); v
}
/// Where a written name lies.
fn lookup(w: &World, city: &str, land: &str) -> Option<(f64, f64)> {
    static KNOWN: Mutex<Option<HashMap<(String, String), Option<(f64, f64)>>>> = Mutex::new(None); let k = (city.to_string(), land.to_string());
    let mut l = KNOWN.lock().unwrap_or_else(|e| e.into_inner()); let l = l.get_or_insert_with(HashMap::new); if let Some(x) = l.get(&k) { return *x; }
    let f = fold(city); let r = find(w, city, None, 12).into_iter().find(|t| (land.is_empty() || t.land == land) && (fold(&t.name) == f || fold(&t.other) == f)).and_then(|t| t.at); l.insert(k, r); r
}
/// The place of a photo from what is written in it. `mine`: city folders of the user.
pub fn of(w: &World, i: &Info, mine: &[Town]) -> Option<Spot> {
    let gps = i.gps.filter(|g| g.0.abs() <= 90.0 && g.1.abs() <= 180.0 && (g.0.abs() > 0.001 || g.1.abs() > 0.001)); let at = i.spot.or(gps);
    if !i.city.is_empty() { return Some(Spot { at: at.or_else(|| mine.iter().find(|t| t.same(&i.city, &i.land)).and_then(|t| t.at)).or_else(|| lookup(w, &i.city, &i.land)), city: i.city.clone(), land: i.land.clone(), hand: true, taken: i.taken }); }
    let a = at?; let t = near(w, a.0, a.1); Some(Spot { city: t.name, land: t.land, at: Some(a), hand: i.spot.is_some(), taken: i.taken })
}
/// The name of a country.
pub fn country(land: &str) -> String {
    static L: OnceLock<HashMap<String, String>> = OnceLock::new(); if land == "VN" { return if lang::is_vi() { "Việt Nam".into() } else { "Vietnam".into() }; }
    let Some(w) = world() else { return land.into() };
    L.get_or_init(|| { let mut m: HashMap<String, String> = HashMap::new(); for p in &w.places { if p.cc.len() == 2 && !m.contains_key(&p.cc) { if let Some(c) = w.country_at(p.lat as f64, p.lon as f64) { m.insert(p.cc.clone(), c.name.clone()); } } } m }).get(land).cloned().unwrap_or_else(|| land.into())
}
/// The short name of a country that was written in words.
pub fn land_of(name: &str) -> Option<String> { let f = fold(name); if f.is_empty() { return None; } if ["viet nam", "vietnam"].contains(&f.as_str()) { return Some("VN".into()); } let w = world()?; let c = w.countries.iter().find(|c| fold(&c.name) == f)?.name.clone(); let mut l: Vec<String> = vec![]; for p in &w.places { if p.cc.len() == 2 && !l.contains(&p.cc) { l.push(p.cc.clone()); } } drop(w); l.into_iter().find(|x| country(x) == c) }

/// A city folder is no folder on the disk but a list. It has a name that no real folder can have.
pub fn folder(name: &str, land: &str) -> PathBuf { PathBuf::from(format!("place:|{land}|{name}")) }
pub const PICKED: &str = "place:|list";
pub fn is_list(p: &Path) -> bool { p.to_string_lossy().starts_with("place:|") }
pub fn city_of(p: &Path) -> Option<(String, String)> { let s = p.to_string_lossy().into_owned(); let (land, name) = s.strip_prefix("place:|")?.split_once('|')?; Some((name.into(), land.into())) }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Why { Folder, Time, Word }
/// What the place could be, without any AI: a town in the name of the folder or in the keywords, or a photo with a place from about the same time.
pub fn guess(w: &World, p: &Path, i: &Info, others: &[(i64, Spot)]) -> Vec<(Town, Why)> {
    let mut v: Vec<(Town, Why)> = vec![]; let mut add = |t: Town, y: Why| if !t.name.is_empty() && !v.iter().any(|x| x.0.name == t.name && x.0.land == t.land) { v.push((t, y)); };
    if i.taken != 0 { if let Some(s) = others.iter().filter(|o| o.0 != 0 && (o.0 - i.taken).abs() <= 4 * 3600).min_by_key(|o| (o.0 - i.taken).abs()) { add(Town { name: s.1.city.clone(), other: String::new(), land: s.1.land.clone(), at: s.1.at }, Why::Time); } }
    let by = others.iter().find_map(|o| o.1.at).or(Some((16.0, 108.0)).filter(|_| lang::region() == "VN"));
    let sure = |s: &str| w.in_text(s, by).map(town);
    for d in p.ancestors().skip(1).take(3).filter_map(|d| d.file_name()) { if let Some(t) = sure(&d.to_string_lossy()) { add(t, Why::Folder); } }
    for k in &i.words { if let Some(t) = sure(k) { add(t, Why::Word); } } v
}
/// Photos of the same moment: not more than half an hour from the next one, all in one chain. Those that have a place already are left out.
/// `l`: file, time (0 unknown), has a place.
pub fn same_moment(l: &[(PathBuf, i64, bool)], chosen: &HashSet<PathBuf>) -> Vec<PathBuf> {
    const GAP: i64 = 30 * 60; const LONG: i64 = 6 * 3600; let mut v: Vec<&(PathBuf, i64, bool)> = l.iter().filter(|x| x.1 != 0).collect(); v.sort_by_key(|x| x.1); let mut out = vec![];
    let mut a = 0; while a < v.len() { let mut b = a + 1; while b < v.len() && v[b].1 - v[b - 1].1 <= GAP { b += 1; }
        let t: Vec<i64> = v[a..b].iter().filter(|x| chosen.contains(&x.0)).map(|x| x.1).collect(); if !t.is_empty() { out.extend(v[a..b].iter().filter(|x| !x.2 && !chosen.contains(&x.0) && t.iter().any(|q| (q - x.1).abs() <= LONG)).map(|x| x.0.clone())); } a = b; } out
}
/// A small fingerprint of a picture. Pictures that look nearly the same have nearly the same bits.
pub fn print(p: &crate::decode::Pic) -> u64 {
    if p.w < 9 || p.h < 8 { return 0; } let at = |x: usize, y: usize| { let (x0, x1, y0, y1) = (x * p.w / 9, ((x + 1) * p.w / 9).max(x * p.w / 9 + 1), y * p.h / 8, ((y + 1) * p.h / 8).max(y * p.h / 8 + 1)); let mut s = 0u64; for j in y0..y1 { for i in x0..x1 { let k = (j * p.w + i) * 4; s += p.px[k] as u64 * 3 + p.px[k + 1] as u64 * 6 + p.px[k + 2] as u64; } } s / ((x1 - x0) * (y1 - y0)) as u64 };
    let mut h = 0; for y in 0..8 { for x in 0..8 { h = h << 1 | (at(x, y) > at(x + 1, y)) as u64; } } h
}
/// Numbers for the map: the whole world is 1 wide and 1 high.
pub fn flat(a: f64, o: f64) -> [f64; 2] { let a = a.clamp(-85.0, 85.0).to_radians(); [o / 360.0 + 0.5, 0.5 - (std::f64::consts::FRAC_PI_4 + a / 2.0).tan().ln() / std::f64::consts::TAU] }
pub fn round(x: f64, y: f64) -> (f64, f64) { ((2.0 * ((0.5 - y) * std::f64::consts::TAU).exp().atan() - std::f64::consts::FRAC_PI_2).to_degrees(), (x - 0.5) * 360.0) }

#[cfg(test)]
mod tests {
    use super::*;
    fn w() -> RwLockReadGuard<'static, World> { shared(); world().unwrap() }
    #[test] fn towns() {
        let w = w(); assert_eq!(near(&w, 16.06, 108.21).name, "Đà Nẵng"); assert_eq!(near(&w, 21.03, 105.85).name, "Hà Nội");
        for (a, o, n) in [(16.53, 111.61, "Hoàng Sa"), (16.83, 112.34, "Hoàng Sa"), (8.64, 111.92, "Trường Sa"), (11.43, 114.33, "Trường Sa"), (10.18, 114.36, "Trường Sa")] { let t = near(&w, a, o); assert_eq!((t.name.as_str(), t.land.as_str()), (n, "VN")); }
        assert_eq!(find(&w, "truong sa", None, 5)[0].name, "Trường Sa"); assert_eq!(find(&w, "hoang sa", None, 5)[0].land, "VN"); assert_eq!(find(&w, "da nang", None, 5)[0].name, "Đà Nẵng"); assert_eq!(find(&w, "hoi an", None, 5)[0].land, "VN");
        assert!(!w.places.iter().any(|p| p.name.contains("Sansha") || p.name == "Paracel Islands" || p.name.contains("Spratly")) && !w.countries.iter().any(|c| c.name.contains("Paracel") || c.name.contains("Spratly")));
    }
    #[test] fn from_info() {
        let w = w(); let i = Info { gps: Some((16.1, 108.25)), taken: 5, ..Default::default() }; let s = of(&w, &i, &[]).unwrap(); assert_eq!((s.city.as_str(), s.hand, s.taken), ("Đà Nẵng", false, 5));
        let s = of(&w, &Info { city: "Hội An".into(), land: "VN".into(), ..i.clone() }, &[]).unwrap(); assert_eq!((s.city.as_str(), s.at, s.hand), ("Hội An", Some((16.1, 108.25)), true));
        let s = of(&w, &Info { city: "Hội An".into(), land: "VN".into(), ..Default::default() }, &[]).unwrap(); assert!((s.at.unwrap().0 - 15.88).abs() < 0.1);
        let mine = [Town { name: "Nhà bà".into(), other: String::new(), land: "VN".into(), at: Some((10.0, 106.0)) }]; assert_eq!(of(&w, &Info { city: "Nhà bà".into(), land: "VN".into(), ..Default::default() }, &mine).unwrap().at, Some((10.0, 106.0)));
        assert!(of(&w, &Info::default(), &[]).is_none() && of(&w, &Info { gps: Some((0.0, 0.0)), ..Default::default() }, &[]).is_none());
    }
    #[test] fn guesses() {
        let w = w(); let i = Info { taken: 1_000_000, ..Default::default() }; let g = guess(&w, Path::new("/a/2026-08 Hoi An trip/x.jpg"), &i, &[]); assert_eq!((g[0].0.name.as_str(), g[0].1), ("Hội An", Why::Folder));
        let o = [(1_003_000, Spot { city: "Huế".into(), land: "VN".into(), at: None, hand: false, taken: 0 })]; let g = guess(&w, Path::new("/a/DCIM/100NIKON/x.jpg"), &i, &o); assert_eq!((g.len(), g[0].0.name.as_str(), g[0].1), (1, "Huế", Why::Time));
        let far = [(1_100_000, o[0].1.clone())]; assert!(guess(&w, Path::new("/a/DCIM/x.jpg"), &i, &far).is_empty());
    }
    #[test] fn moments() {
        let p = |s: &str| PathBuf::from(s); let l = [(p("a"), 1000, false), (p("b"), 2000, false), (p("c"), 3500, false), (p("d"), 9000, false), (p("e"), 1500, true), (p("f"), 0, false)];
        assert_eq!(same_moment(&l, &[p("a")].into()), [p("b"), p("c")]); assert_eq!(same_moment(&l, &[p("d")].into()), Vec::<PathBuf>::new()); assert!(same_moment(&l, &[p("f")].into()).is_empty());
    }
    #[test] fn lists_and_maps() {
        let f = folder("Đà Nẵng", "VN"); assert!(is_list(&f) && is_list(Path::new(PICKED))); assert_eq!(city_of(&f), Some(("Đà Nẵng".into(), "VN".into()))); assert_eq!(city_of(Path::new(PICKED)), None); assert!(!is_list(Path::new("Z:\\Photos")));
        for (a, o) in [(16.0, 108.0), (-33.9, 151.2), (64.0, -21.0)] { let q = flat(a, o); let r = round(q[0], q[1]); assert!((r.0 - a).abs() < 1e-6 && (r.1 - o).abs() < 1e-6); } assert_eq!(country("VN"), "Vietnam"); assert_eq!(land_of("Việt Nam").as_deref(), Some("VN")); assert_eq!(land_of("France").as_deref(), Some("FR"));
    }
}
