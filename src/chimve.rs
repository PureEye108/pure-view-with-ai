//! The website Chim Ve (birds of Vietnam) in the program: its calendar works without the internet, its news are fetched from there.
use crate::{ai, know, lang, store};
use serde_json::Value;
use std::{collections::HashMap, sync::OnceLock};
pub const SITE: &str = "https://chim-ve.pureeye.workers.dev/";

pub struct Bird { key: String, pub en: String, sci: String, pub vi: String, kind: String, from: i64, to: i64, /// threatened: places are never told
    rare: bool, look: [String; 2], find: [String; 2], year: Vec<u32>, at: Vec<(usize, Vec<u32>)>, spring: Vec<i64>, autumn: Vec<i64>, most: bool }
pub struct Place { id: String, pub en: String, pub vi: String, prov: String, text: [Vec<String>; 2] }
pub struct Book { birds: Vec<Bird>, places: Vec<Place>, same: HashMap<String, String> }

pub fn book() -> &'static Book {
    static B: OnceLock<Book> = OnceLock::new(); B.get_or_init(|| {
        let v: Value = serde_json::from_str(include_str!("../assets/chimve.json")).unwrap_or(Value::Null); let s = |x: &Value| x.as_str().unwrap_or("").to_string(); let digits = |x: &Value| x.as_str().unwrap_or("").bytes().map(|b| (b - b'0') as u32).collect::<Vec<_>>(); let nums = |x: &Value| x.as_array().into_iter().flatten().filter_map(|n| n.as_i64()).collect::<Vec<_>>();
        Book { birds: v["birds"].as_array().into_iter().flatten().map(|b| Bird { key: s(&b[0]), en: s(&b[1]), sci: s(&b[2]), vi: s(&b[3]), kind: s(&b[4]), from: b[5].as_i64().unwrap_or(-1), to: b[6].as_i64().unwrap_or(-1), rare: b[7] != "", look: [s(&b[8]), s(&b[9])], find: [s(&b[10]), s(&b[11])], year: digits(&b[12]), at: b[13].as_object().into_iter().flatten().filter_map(|(k, m)| Some((k.parse().ok()?, digits(m)))).collect(), spring: nums(&b[14]), autumn: nums(&b[15]), most: b[16] == 1 }).collect(),
            places: v["places"].as_array().into_iter().flatten().map(|p| { let l = |x: &Value| x.as_array().into_iter().flatten().map(&s).collect::<Vec<_>>(); Place { id: s(&p[0]), en: s(&p[1]), vi: s(&p[2]), prov: s(&p[3]), text: [l(&p[4]), l(&p[5])] } }).collect(), same: v["same"].as_object().into_iter().flatten().map(|(k, x)| (k.clone(), s(x))).collect() }
    })
}
const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
fn half(b: i64) -> String { format!("{} {}", if b % 2 == 1 { "late" } else { "early" }, MONTHS[(b / 2).clamp(0, 11) as usize]) }
fn span(l: &[i64]) -> String { match l { [a, b, ..] if a == b => half(*a), [a, b, ..] => format!("{} to {}", half(*a), half(*b)), _ => String::new() } }
/// The month a user wrote: a number, or a name in English or Vietnamese.
pub fn month(s: &str) -> Option<usize> { let p = know::plain(s); let n: String = p.chars().filter(|c| c.is_ascii_digit()).collect(); if let Ok(n) = n.parse::<usize>() { if (1..=12).contains(&n) { return Some(n); } } MONTHS.iter().position(|m| p.split(|c: char| !c.is_alphabetic()).any(|w| w.len() > 2 && m.to_lowercase().starts_with(w))).map(|i| i + 1) }
impl Bird {
    fn when(&self) -> String {
        match self.kind.as_str() {
            "resident" => "lives in Vietnam all year".into(), "scarce" => "rare visitor, no reliable dates".into(),
            "passage" => { let mut v = vec![]; if !self.spring.is_empty() { v.push(format!("in spring {}", span(&self.spring))); } if !self.autumn.is_empty() { v.push(format!("in autumn {}", span(&self.autumn))); } format!("passes through Vietnam {}", v.join(" and ")) }
            k if self.most => format!("{}, seen most of the year", if k == "summer" { "comes to breed" } else { "winter visitor" }),
            k => format!("{} from {} to {}", if k == "summer" { "comes to breed" } else { "winter visitor" }, half(self.from), half(self.to)),
        }
    }
    fn here(&self, m: usize) -> u32 { let i = (m - 1) * 2; self.year.get(i).copied().unwrap_or(0).max(self.year.get(i + 1).copied().unwrap_or(0)) }
    fn name(&self) -> String { format!("{} ({}; Latin: {})", self.en, self.vi, self.sci) }
}
fn hit(q: &str, l: &[&str]) -> u32 { let q = know::plain(q); let q = q.trim(); if q.len() < 2 { return 0; } l.iter().map(|x| { let x = know::plain(x); if x == q { 3 } else if x.starts_with(q) || x.contains(&format!(" {q}")) { 2 } else if q.split_whitespace().all(|w| x.contains(w)) { 1 } else { 0 } }).max().unwrap_or(0) }

/// Answers for the AI: a bird (when and where), a place (what is there), or a month.
pub fn find(bird: &str, place: &str, when: &str) -> String {
    let b = book(); let vi = lang::is_vi() as usize; let m = month(when).unwrap_or_else(|| chrono::Datelike::month(&chrono::Local::now()) as usize); let mut o = String::new();
    if !bird.trim().is_empty() {
        let mut l: Vec<(u32, &Bird)> = b.birds.iter().map(|x| (hit(bird, &[&x.en, &x.vi, &x.sci]), x)).filter(|x| x.0 > 0).collect(); let top = l.iter().map(|x| x.0).max().unwrap_or(0); l.retain(|x| x.0 == top); l.sort_by_key(|x| std::cmp::Reverse(x.1.year.iter().sum::<u32>()));
        if l.is_empty() { return format!("No bird named \"{bird}\" is in the calendar of Vietnam."); }
        for (_, x) in l.iter().take(if l.len() == 1 { 1 } else { 5 }) {
            o += &format!("{}: {}.", x.name(), x.when());
            if x.rare { o += " It is threatened, so places are not told; say so."; } else { let mut p: Vec<_> = x.at.iter().map(|(i, v)| (v[m - 1], v.iter().sum::<u32>(), *i)).collect(); p.sort_by(|a, b| b.cmp(a)); let now: Vec<_> = p.iter().filter(|y| y.0 > 0).take(5).collect(); if now.is_empty() { o += &format!(" No records in the well-known places in {}. Best places in other months: {}.", MONTHS[m - 1], p.iter().take(4).map(|y| b.places[y.2].en.clone()).collect::<Vec<_>>().join("; ")); } else { o += &format!(" Best places in {}: {}.", MONTHS[m - 1], now.iter().map(|y| format!("{} ({})", b.places[y.2].en, b.places[y.2].prov)).collect::<Vec<_>>().join("; ")); } }
            for (a, t) in [("How it looks", &x.look), ("How to find it", &x.find)] { if !t[vi].is_empty() { o += &format!(" {a}: {}", t[vi]); } } o.push('\n');
        }
    }
    if !place.trim().is_empty() {
        // "Đà Nẵng" is a province: all its places
        let mut l: Vec<(u32, usize)> = b.places.iter().enumerate().map(|(i, p)| (hit(place, &[&p.en, &p.vi, &p.prov, &p.id.replace('-', " ")]), i)).filter(|x| x.0 > 0).collect(); l.sort_by(|a, b| b.0.cmp(&a.0)); let top = l.first().map(|x| x.0).unwrap_or(0); l.retain(|x| x.0 + 1 >= top);
        if l.is_empty() { o += &format!("\"{place}\" is not one of the 30 places in the calendar. The places are: {}.\n", b.places.iter().map(|p| p.en.as_str()).collect::<Vec<_>>().join("; ")); }
        for (_, i) in l.iter().take(3) { let p = &b.places[*i]; o += &format!("PLACE {} ({}). {}\n", if vi == 1 { &p.vi } else { &p.en }, p.prov, { let s = p.text[vi].join(" "); let n = s.char_indices().filter(|(i, c)| *c == '.' && *i < 330).last().map(|x| x.0 + 1).unwrap_or(s.len()); s[..n].to_string() }); let mut v: Vec<(u32, u32, &Bird)> = b.birds.iter().filter_map(|x| x.at.iter().find(|a| a.0 == *i).map(|a| (a.1[m - 1], (x.kind != "resident") as u32, x))).filter(|x| x.0 > 0).collect(); v.sort_by(|a, b| (b.1, b.0).cmp(&(a.1, a.0))); let t = |k: u32| v.iter().filter(|x| x.1 == k).take(if k == 1 { 8 } else { 5 }).map(|x| format!("{} ({})", x.2.en, x.2.vi)).collect::<Vec<_>>().join("; "); o += &format!("Migrating birds there in {}: {}. Birds that live there: {}.\n", MONTHS[m - 1], t(1), t(0)); }
    }
    if bird.trim().is_empty() && place.trim().is_empty() {
        let mut v: Vec<&Bird> = b.birds.iter().filter(|x| matches!(x.kind.as_str(), "winter" | "passage" | "summer") && x.here(m) >= 3).collect(); v.sort_by_key(|x| (x.look[0].is_empty(), std::cmp::Reverse(x.here(m)))); let bin = (m as i64 - 1) * 2; let near = |a: i64| a == bin || a == bin + 1; let some = |l: Vec<&&Bird>| l.iter().take(15).map(|x| format!("{} ({})", x.en, x.vi)).collect::<Vec<_>>().join("; ");
        o += &format!("Migrating birds in Vietnam in {}: {}.\n", MONTHS[m - 1], some(v.iter().collect())); let mut all: Vec<&Bird> = b.birds.iter().filter(|x| matches!(x.kind.as_str(), "winter" | "summer") && !x.most).collect(); all.sort_by_key(|x| std::cmp::Reverse(x.year.iter().sum::<u32>())); for (w, l) in [("Arriving now", all.iter().filter(|x| near(x.from)).collect::<Vec<_>>()), ("Leaving now", all.iter().filter(|x| near(x.to)).collect())] { if !l.is_empty() { o += &format!("{w}: {}.\n", some(l)); } }
        let mut s: Vec<(u32, &str)> = b.places.iter().enumerate().map(|(i, p)| (b.birds.iter().filter(|x| x.kind != "resident" && x.at.iter().any(|a| a.0 == i && a.1[m - 1] > 0)).count() as u32, p.en.as_str())).collect(); s.sort_by(|a, b| b.cmp(a)); o += &format!("Places with the most kinds of migrating birds in {}: {}.\n", MONTHS[m - 1], s.iter().take(6).map(|x| format!("{} ({} kinds)", x.1, x.0)).collect::<Vec<_>>().join("; "));
    }
    o + "Source: the website Chim Ve, records of birdwatchers since 2015. A bird can be missed or come at another time."
}
/// What the calendar says about the birds, places and months that stand in a question. `photo` is the Latin name of the bird on the screen.
/// Small models do not always look by themselves and then invent a season.
pub fn hints(question: &str, photo: &str) -> String {
    let b = book(); let clean = |s: &str| know::plain(s).split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" "); let q = format!(" {} ", clean(question)); let there = |n: &str, min: usize| { let n = clean(n); n.len() >= min && q.contains(&format!(" {n} ")) };
    let m = (1..=12).rev().find(|n| q.contains(&format!(" thang {n} "))).or_else(|| MONTHS.iter().position(|x| q.contains(&format!(" {} ", x.to_lowercase())) && *x != "May" || *x == "May" && q.contains(" in may ")).map(|i| i + 1)).map(|n| MONTHS[n - 1]).unwrap_or("");
    let mut o = vec![]; let mut l: Vec<&Bird> = b.birds.iter().filter(|x| there(&x.en, 5) || there(&x.vi, 6) || there(&x.sci, 6)).collect(); l.sort_by_key(|x| std::cmp::Reverse(x.en.len())); for x in l.iter().take(2) { o.push(find(&x.sci, "", m)); }
    if l.is_empty() && !photo.is_empty() { if let Some(x) = b.birds.iter().find(|x| x.sci == photo) { o.push(find(&x.sci, "", m)); } }
    if let Some(p) = b.places.iter().find(|p| there(&p.id.replace('-', " "), 5) || there(&p.vi, 5)).map(|p| p.id.replace('-', " ")).or_else(|| b.places.iter().find(|p| there(p.prov.split('(').next().unwrap_or(""), 5)).map(|p| p.prov.split('(').next().unwrap_or("").trim().to_string())) { o.push(find("", &p, m)); }
    if o.is_empty() && !m.is_empty() && q.contains(" viet nam ") | q.contains(" vietnam ") { o.push(find("", "", m)); } o.join("\n")
}
/// Small models change Vietnamese bird names. Where "a name (English name)" stands in a Vietnamese answer, the name of the calendar takes its place.
pub fn right_names(s: &str) -> String {
    let b = book(); let mut o = String::new(); let mut rest = s;
    while let Some(i) = rest.find('(') {
        let Some(z) = rest[i..].find(')') else { break }; let en = rest[i + 1..i + z].split([';', ',']).next().unwrap_or("").trim(); let head = &rest[..i];
        if let Some(x) = b.birds.iter().find(|x| x.en.eq_ignore_ascii_case(en) && !x.vi.is_empty()) {
            let from = [", ", ": ", "; ", ". ", "•  ", "• ", "\n", " như ", " và ", " là ", " có ", " hoặc ", " loài ", " với ", " thấy ", " gặp ", " của "].iter().filter_map(|w| head.rfind(w).map(|k| k + w.len())).max().unwrap_or(0); let name = head[from..].trim();
            // only a short piece that is clearly a name, not a half sentence
            if !name.is_empty() && name.chars().count() <= 48 && !know::plain(name).contains(&know::plain(&x.vi)) { o += &head[..from]; o += &x.vi; o.push(' '); } else { o += head; }
        } else { o += head; }
        o += &rest[i..=i + z]; rest = &rest[i + z + 1..];
    }
    o + rest
}
/// The page of the website that fits, for the button under an answer.
pub fn link(part: &str) -> (String, String) { let v = lang::is_vi(); (format!("Chim Về · {}", if v { "chim Việt Nam" } else { "birds of Vietnam" }), format!("{SITE}?lang={}{}", if v { "vi" } else { "en" }, if part.is_empty() { String::new() } else { format!("#{part}") })) }

// ---------- news ----------
#[derive(Clone, Debug, PartialEq)]
pub struct News { pub title: String, pub url: String, pub day: String, pub from: String, /// 0 Vietnam, 1 the world, 2 research
    pub kind: u8 }
#[derive(Clone, Debug, Default)]
pub struct Paper { pub news: Vec<News>, /// first birds of the season: (day, bird, province or empty)
    pub first: Vec<(String, String, String)> }
fn read(s: &str) -> Option<Paper> {
    let v: Value = serde_json::from_str(s).ok()?; v["news"].as_array()?; let b = book(); let mut p = Paper::default(); let t = |x: &Value| x.as_str().unwrap_or("").trim().chars().filter(|c| !c.is_control()).take(300).collect::<String>();
    for (k, n) in [("news", 0u8), ("gnews", 1), ("sci", 2)] { for x in v[k].as_array().into_iter().flatten().take(30) { let u = t(&x["u"]); if u.starts_with("https://") || u.starts_with("http://") { p.news.push(News { title: t(&x["t"]), url: u, day: t(&x["d"]).chars().take(10).collect(), from: t(&x["s"]), kind: n }); } } }
    p.news.sort_by(|a, b| b.day.cmp(&a.day)); for x in v["log"].as_array().into_iter().flatten() { let k = t(&x["k"]); let k = b.same.get(&k).unwrap_or(&k); if let Some(i) = b.birds.iter().find(|i| i.key == *k) { p.first.push((t(&x["d"]), format!("{} ({})", i.en, i.vi), if i.rare { String::new() } else { t(&x["p"]) })); } } p.first.sort_by(|a, b| b.0.cmp(&a.0)); Some(p)
}
/// The news, at most three hours old. Without the internet the last ones that were read.
pub fn news(again: bool) -> Result<Paper, String> {
    let f = store::data_dir().join("news.json"); let age = std::fs::metadata(&f).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).map(|d| d.as_secs()).unwrap_or(u64::MAX); let old = || std::fs::read_to_string(&f).ok().and_then(|s| read(&s));
    if age < if again { 60 } else { 10_800 } { if let Some(p) = old() { return Ok(p); } }
    let base = std::env::var("PVAI_NEWS").unwrap_or_else(|_| SITE.into()); match ai::quick(&format!("{base}api/state"), &[], None, 25) { Ok((200, s)) => match read(&s) { Some(p) => { let _ = std::fs::write(&f, &s); Ok(p) } None => old().ok_or_else(|| "bad answer".into()) }, Ok((c, _)) => old().ok_or(format!("the website says {c}")), Err(e) => old().ok_or(e) }
}
/// For the AI: the newest first, those that fit the words at the top.
pub fn tell(p: &Paper, about: &str) -> (String, Vec<(String, String)>) {
    let q = know::plain(about); let words: Vec<&str> = q.split_whitespace().filter(|w| w.len() > 2 && !["news", "new", "bird", "birds", "chim", "tin", "tuc", "moi", "vietnam", "viet", "nam", "the", "about", "latest", "world"].contains(w)).collect(); let fit = |n: &News| words.iter().filter(|w| know::plain(&n.title).contains(**w)).count();
    let mut l: Vec<&News> = p.news.iter().collect(); l.sort_by(|a, b| fit(b).cmp(&fit(a))); // the same story from five newspapers is told once
    let bag = |n: &News| know::plain(&n.title).split(|c: char| !c.is_alphanumeric()).filter(|w| w.len() > 1).map(|w| w.to_string()).collect::<std::collections::HashSet<_>>(); let some = |k: u8, n: usize| { let mut o: Vec<&News> = vec![]; for x in l.iter().filter(|x| x.kind == k) { let a = bag(x); if o.len() < n && !o.iter().any(|y| { let b = bag(y); a.intersection(&b).count() * 2 >= a.len().min(b.len()).max(1) }) { o.push(x); } } o }; let (a, b, c) = (some(0, 6), some(1, 5), some(2, 3)); let vi = lang::is_vi(); let pages: Vec<&News> = if vi { a.iter().chain(&b) } else { b.iter().chain(&a) }.chain(&c).copied().collect(); let show = |v: &[&News]| v.iter().map(|x| format!("[{}] {} | {} | {}", pages.iter().position(|y| y == x).unwrap_or(0) + 1, x.day, x.title, x.from)).collect::<Vec<_>>().join("\n");
    let mut o = format!("NEWS ABOUT BIRDS IN VIETNAM ([number] day | title | newspaper)\n{}\nBIRDS IN THE WORLD\n{}\nRESEARCH\n{}\nFIRST BIRDS OF THIS SEASON IN VIETNAM\n", show(&a), show(&b), show(&c)); for x in p.first.iter().take(8) { o += &format!("- {} {}{}\n", x.0, x.1, if x.2.is_empty() { String::new() } else { format!(", {}", x.2) }); }
    o += "Tell the user four or five different ones (Vietnam first when he writes in Vietnamese), each on its own line in one full sentence in his language, with the day and the newspaper. Then one line about the first birds of the season. Say only what the titles say. The program shows buttons to the pages under your answer, so do not write addresses."; (o, pages.into_iter().map(|x| (x.title.clone(), x.url.clone())).collect())
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn calendar() {
        let b = book(); assert!(b.birds.len() > 700 && b.places.len() == 30); let s = find("Chích mày lớn", "", "January"); assert!(s.contains("Yellow-browed Warbler") && s.contains("winter visitor from") && s.contains("Best places in January"), "{s}");
        let s = find("Black-faced Spoonbill", "", "1"); assert!(s.contains("threatened") && !s.contains("Best places"), "{s}"); assert!(b.birds.iter().filter(|x| x.rare).all(|x| x.at.is_empty() && x.find[0].is_empty()));
        let s = find("", "Đà Nẵng", "tháng 1"); assert!(s.contains("PLACE") && s.contains("January"), "{s}"); let s = find("", "", "October"); assert!(s.contains("Migrating birds in Vietnam in October") && s.contains("Arriving"), "{s}"); assert_eq!(month("tháng 12"), Some(12)); assert_eq!(month("march"), Some(3)); assert_eq!(month(""), None); assert!(find("Purple Unicorn", "", "").contains("No bird"));
        let s = hints("Tháng 1 ở Đà Nẵng có chim gì?", ""); assert!(s.contains("PLACE") && s.contains("in January"), "{s}"); let s = hints("Where can I see it?", "Chrysococcyx xanthorhynchus"); assert!(s.contains("Violet Cuckoo"), "{s}"); let s = hints("When does the Black-faced Spoonbill come?", ""); assert!(s.contains("winter visitor") && s.contains("threatened"), "{s}"); assert!(hints("How do I start?", "").is_empty() && hints("What is the capital of France in May?", "").is_empty());
    }
    #[test] fn names_are_put_right() { let s = right_names("•  Sơn Trà: Nơi này có nhiều loài như Chim sẻ chân nâu (Yellow-browed Warbler), Chim đuôi nhỏ xám (Grey Wagtail), và Cắt lớn (Peregrine Falcon). Hội An (gần biển) có Nhạn bụng trắng (Barn Swallow)."); assert!(s.contains("như Chích mày lớn (Yellow-browed Warbler), ") && !s.contains("đuôi nhỏ") && s.contains("Cắt lớn (Peregrine Falcon)") && s.contains("Hội An (gần biển) có Nhạn bụng trắng (Barn Swallow)."), "{s}"); assert_eq!(right_names("no names here (x"), "no names here (x"); }
    #[test] fn paper() { let p = read(r#"{"news":[{"t":"Sếu đầu đỏ","u":"https://a.vn/1","d":"2026-12-24","s":"Báo"},{"t":"x","u":"javascript:1","d":"","s":""}],"gnews":[{"t":"Stork","u":"https://b.com","d":"2026-12-25","s":"B"}],"log":[{"k":"2493095","d":"2026-10-01","p":"Hà Nội"}]}"#).unwrap(); assert_eq!(p.news.len(), 2); assert_eq!(p.first.len(), 1); let (s, l) = tell(&p, "sếu"); assert!(s.contains("Sếu đầu đỏ") && s.contains("Yellow-browed") && l.len() == 2); assert!(read("<html>").is_none()); }
}
