//! Names of birds in the folder: the honest result for every picture, checking the unsure ones, folders by bird, the life list, and the size of the models.
use super::{dialogs::{title, Dialog}, groups::{look_at, month, names}, more::More, style::{self, ic}, App};
use crate::{brain, decode, know::{self, Birds, Seen, Verdict}, lang::{self, t}, meta, save, store::{Found, Store}};
use eframe::egui::{self, pos2, vec2, Align2, Color32, FontId, Key, Rect, RichText, Sense, Stroke, StrokeKind, TextureHandle};
use std::{collections::{BTreeMap, HashMap}, path::{Path, PathBuf}, sync::{atomic::Ordering::SeqCst, Arc}};

/// The result for one picture, after the shots of the same moment have helped each other.
#[derive(Clone, Debug)]
pub struct Told { pub id: u32, pub v: Verdict, pub list: Vec<(u32, f32)>, /// the user has said it himself
    pub mine: bool, /// other pictures of the same few seconds with the same bird
    pub burst: Vec<PathBuf> }
/// "This is not a bird", said by the user.
pub const NO_BIRD: u32 = 99_999;
pub struct Shot<'a> { pub path: &'a PathBuf, pub time: i64, pub gps: Option<(f64, f64)>, pub seen: Option<&'a Arc<Seen>>, pub mine: Option<u32> }
/// Judges all pictures of a list. Shots of the same bird within a few seconds are judged together.
pub fn judge(b: &know::Names, l: &[Shot], country: &str) -> HashMap<PathBuf, Told> {
    let mut out = HashMap::new(); let mut line: Vec<&Shot> = l.iter().filter(|s| s.seen.is_some_and(|x| x.bird) && s.time != 0 && s.mine.is_none_or(|i| i < know::ZOO && i != NO_BIRD)).collect(); line.sort_by(|a, b| (a.path.parent(), a.time, a.path).cmp(&(b.path.parent(), b.time, b.path)));
    // the same moment, and the pictures do not speak against each other: their first names appear in each other's lists
    let first = |s: &Shot| b.rank(s.seen.unwrap(), &b.birds().place(country, s.gps), month(s.time)); let ranks: Vec<Vec<(u32, f32)>> = { use rayon::prelude::*; line.par_iter().map(|s| first(s)).collect() };
    let near = |a: usize, z: usize| { let has = |l: &[(u32, f32)], i: u32| l.iter().take(6).any(|x| x.0 == i && x.1 > 0.004); let (p, q) = (&ranks[a], &ranks[z]); p.first().zip(q.first()).is_some_and(|(x, y)| x.0 == y.0 || has(p, y.0) || has(q, x.0)) };
    let mut team: HashMap<&PathBuf, (Vec<usize>, usize)> = HashMap::new(); let mut a = 0;
    while a < line.len() { let mut z = a + 1; while z < line.len() && z - a < 60 && line[z].path.parent() == line[a].path.parent() && line[z].time - line[z - 1].time <= 6 && near(z - 1, z) { z += 1; } for i in a..z { team.insert(line[i].path, ((a..z).collect(), i)); } a = z; }
    for s in l {
        let mates = team.get(s.path); let burst: Vec<PathBuf> = mates.map(|m| m.0.iter().filter(|i| **i != m.1).map(|i| line[*i].path.clone()).collect()).unwrap_or_default();
        if let Some(i) = s.mine { let v = if i == NO_BIRD { Verdict::Unknown } else { Verdict::Sure }; out.insert(s.path.clone(), Told { id: i, v, list: vec![(i, 1.0)], mine: true, burst }); continue; }
        let Some(x) = s.seen.filter(|x| x.bird) else { continue }; let mut r = mates.map(|m| ranks[m.1].clone()).unwrap_or_else(|| first(s)); let mut v = b.verdict(x, &r);
        if v != Verdict::Sure && !burst.is_empty() { let m = &mates.unwrap().0;
            // a neighbour that the user has named decides; otherwise the middle of all
            if let Some(i) = m.iter().filter_map(|i| line[*i].mine).next() { r.retain(|y| y.0 != i); r.insert(0, (i, 0.9)); v = Verdict::Probably; } else { let q = b.agree(&m.iter().map(|i| line[*i].seen.unwrap().as_ref()).collect::<Vec<_>>()); let q = b.rank(&q, &b.birds().place(country, s.gps), month(s.time)); let w = b.birds().verdict(x.level, &q); if q.first().zip(r.first()).is_some_and(|(a, b)| a.1 > b.1) { r = q; v = w; } } }
        let Some(id) = r.first().map(|y| y.0) else { continue }; r.truncate(8);
        // a bird that nobody has seen in this country is never sure
        if v == Verdict::Sure && !b.birds().known(id, &b.birds().place(country, s.gps)) { v = Verdict::Probably; } out.insert(s.path.clone(), Told { id, v, list: r, mine: false, burst });
    }
    out
}
fn cap(s: &str) -> String { let mut c = s.chars(); c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default() }
fn own<'a>(p: &'a (String, String)) -> &'a str { if lang::is_vi() && !p.1.is_empty() { &p.1 } else { &p.0 } }
/// Sign and words for a result. Words and signs, never only a colour.
pub fn words(b: &Birds, r: &Told) -> (&'static str, String) {
    if r.id == NO_BIRD { return (ic::PROHIBIT, t("Not a bird").into()); } let x = b.name(r.id); let mut n = names(&x).0; if x.auto && lang::is_vi() { n += &format!(" ({})", x.en); }
    match r.v { Verdict::Sure => (if r.mine { ic::SEAL_CHECK } else { ic::CHECK_CIRCLE }, n), Verdict::Probably => (ic::QUESTION, format!("{} {n}", t("Probably:"))), Verdict::Kind(k) => (ic::QUESTION, format!("{} {}", t("Only the type:"), own(&b.kind(k)))), Verdict::Unknown => (ic::MINUS_CIRCLE, t("I do not know").into()) }
}

/// The window "Check the names".
pub struct Check { pub list: Vec<PathBuf>, i: usize, seen: Option<Result<Seen, String>>, asked: bool, big: Option<TextureHandle>, q: String, burst: bool, done: usize, shots: HashMap<u32, Vec<(TextureHandle, String)>> }
impl Check { pub fn new(list: Vec<PathBuf>) -> Check { Check { list, i: 0, seen: None, asked: false, big: None, q: String::new(), burst: true, done: 0, shots: HashMap::new() } } fn go(&mut self, d: isize) { self.i = (self.i as isize + d).max(0) as usize; self.seen = None; self.asked = false; self.big = None; self.q.clear(); self.burst = true; } }
pub struct Life { l: Vec<(u32, Vec<Found>)>, q: String, by: u8, all: usize, sure_only: bool }
pub struct Sort { to: Option<PathBuf>, mv: bool, how: u8, v: Vec<(u32, Vec<PathBuf>)> }

impl App {
    /// The short text under a thumbnail.
    pub fn told_line(&self, p: &Path) -> Option<(&'static str, String, bool)> { let r = self.groups.told.get(p)?; let b = self.groups.book.as_ref()?; let (i, s) = words(b.birds(), r); Some((i, s, r.v == Verdict::Sure)) }
    pub fn unsure(&self) -> Vec<PathBuf> {
        let mut skip = std::collections::HashSet::new(); let mut v = vec![];
        for i in &self.shown { let p = &self.files[*i].path; let Some(r) = self.groups.told.get(p) else { continue }; if r.mine || r.v == Verdict::Sure || skip.contains(p) { continue; } skip.extend(r.burst.iter().filter(|q| self.groups.told.get(*q).is_some_and(|x| x.v != Verdict::Sure)).cloned()); v.push(p.clone()); } v
    }
    /// Checks the selected pictures (if several), or all unsure ones, beginning with the current one.
    pub fn start_check(&mut self) {
        if !know::have_birds() { self.dlg = Some(Dialog::More(More::Level(None))); return; } let s = self.targets(); let mut v = if s.len() > 1 { s } else { self.unsure() };
        if v.is_empty() { if let Some(p) = self.current() { v.push(p); } else { return; } } else if let Some(k) = self.current().and_then(|c| v.iter().position(|p| *p == c)) { v.rotate_left(k); } self.dlg = Some(Dialog::More(More::Check(Box::new(Check::new(v)))));
    }
    pub fn check_window(&mut self, ui: &mut egui::Ui, d: &mut Check, high: f32, keep: &mut bool) {
        let c = ui.ctx().clone(); let n = d.list.len(); let Some(book) = know::names() else { *keep = false; return };
        if d.i >= n { ui.vertical_centered(|ui| { ui.add_space(60.0); ui.label(RichText::new(ic::SEAL_CHECK).size(64.0).color(ui.visuals().hyperlink_color)); ui.label(style::bold(t("All checked. Thank you!")).size(22.0)); ui.label(format!("{}: {}", t("Names you gave"), d.done)); ui.add_space(20.0); ui.horizontal(|ui| { ui.add_space((ui.available_width() - 110.0) / 2.0); if style::primary(ui, t("Close")).clicked() || c.input(|i| i.key_pressed(Key::Enter)) { *keep = false; } }); ui.add_space(50.0); }); return; }
        let p = d.list[d.i].clone();
        if !d.asked { d.asked = true; if let Some(f) = self.file(&p) { let (k, s, q, x) = (f.key(), self.work.store.clone(), p.clone(), p.clone()); self.work.later(move || { let r = look_at(&s, &q, &k, 1); let at = r.as_ref().ok().map(|r| r.0.at); let big = decode::open(&q, 0, false).ok().map(|s| { let at = at.filter(|a| a.w > 0.0).unwrap_or(know::Part { x: 0.0, y: 0.0, w: 1.0, h: 1.0 }); let c = know::square(&s.pic, at, 1.4); let m = c.w.min(1100); c.resized(m, m) }); (r.map(|r| r.0), big) }, move |a, (r, big)| { let c = a.work.ctx.clone(); if let Ok(s) = &r { a.groups.birds.insert(x.clone(), Some(Arc::new(s.clone()))); } if let Some(Dialog::More(More::Check(d))) = &mut a.dlg { if d.list.get(d.i) == Some(&x) { d.seen = Some(r); d.big = big.map(|b| super::view::texture(&c, &b, super::view::smooth())); } } }); } }
        let (time, gps) = self.file(&p).and_then(|f| f.info.as_ref()).map(|i| (i.taken, i.gps)).unwrap_or((0, None)); let country = book.birds().place(&self.country(), gps); let told = self.groups.told.get(&p).cloned(); let burst = told.as_ref().map(|r| r.burst.clone()).unwrap_or_default(); let mut pick = None; let mut step = 0isize;
        ui.horizontal(|ui| { ui.label(style::bold(t("Which bird is it?")).size(21.0)); ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { ui.label(RichText::new(format!("{} / {n}", d.i + 1)).size(16.0)); ui.add(egui::ProgressBar::new((d.i + 1) as f32 / n as f32).desired_width(170.0).desired_height(8.0)); }); });
        let body = (high - 150.0).clamp(300.0, 620.0); let wide = ui.available_width(); let side = body.min(wide * 0.47);
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| { ui.set_width(side); let (r, _) = ui.allocate_exact_size(vec2(side, side), Sense::hover()); ui.painter().rect_filled(r, 10.0, ui.visuals().extreme_bg_color); let tx = d.big.clone().or_else(|| self.thumb(&p)); if let Some(x) = tx { let s = x.size_vec2(); let k = (side / s.x).min(side / s.y); ui.painter().add(egui::epaint::RectShape::filled(Rect::from_center_size(r.center(), s * k), 10.0, Color32::WHITE).with_texture(x.id(), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)))); } if d.big.is_none() { ui.put(Rect::from_center_size(r.center(), vec2(40.0, 40.0)), egui::Spinner::new()); }
                ui.add(egui::Label::new(RichText::new([p.file_name().unwrap_or_default().to_string_lossy().into_owned(), meta::date_text(time)].iter().filter(|s| !s.is_empty()).cloned().collect::<Vec<_>>().join("  ·  ")).small().weak()).truncate()); self.country_box(ui); });
            ui.vertical(|ui| { ui.set_width(ui.available_width()); egui::ScrollArea::vertical().max_height(body + 44.0).auto_shrink([false, true]).show(ui, |ui| match &d.seen {
                None => { ui.add_space(120.0); ui.horizontal(|ui| { ui.spinner(); ui.label(t("Looking at the picture ...")); }); }
                Some(Err(e)) => { ui.label(e); }
                Some(Ok(s)) => {
                    let l = match &told { Some(r) if !r.mine && r.list.len() > 2 => r.list.clone(), _ => book.rank(s, &country, month(time)) }; let v = told.as_ref().filter(|r| !r.mine).map(|r| r.v).unwrap_or_else(|| book.verdict(s, &l));
                    let (i, text) = match v { Verdict::Sure => (ic::CHECK_CIRCLE, t("Sure").to_string()), Verdict::Probably => (ic::QUESTION, t("Probably the first one. Please compare.").into()), Verdict::Kind(k) => (ic::QUESTION, format!("{} {}. {}", t("Only the type is certain:"), own(&book.birds().kind(k)), t("The names are a guess."))), Verdict::Unknown => (ic::MINUS_CIRCLE, t("I do not know. These names are only a guess.").into()) }; ui.label(RichText::new(format!("{i}  {text}")).size(16.0)); ui.add_space(4.0);
                    let first = l.first().map(|x| x.0).unwrap_or(0);
                    for (k, (id, share)) in l.iter().take(3).enumerate() {
                        let (a, z) = names(&book.birds().name(*id)); let z = z.split("  ·  *").next().unwrap_or_default().to_string(); let ex = d.shots.entry(*id).or_insert_with(|| book.birds().examples(*id).into_iter().take(2).filter_map(|(j, w)| Some((super::view::texture(&c, &decode::open_bytes(&j, "jpg", 0, false).ok()?.pic, super::view::smooth()), w))).collect());
                        // how it differs from the first name (or the first from the second), else what it looks like
                        let other = if k == 0 { l.get(1).map(|x| x.0) } else { Some(first) }; let b = book.birds(); let help = if k == 0 { b.note(*id).map(|n| own(n).to_string()) } else { other.and_then(|o| b.differ(*id, o)).map(|(e, v)| format!("{} {}", ic::ARROWS_LEFT_RIGHT, if lang::is_vi() { v } else { e })).or_else(|| b.note(*id).map(|n| own(n).to_string())) }.unwrap_or_default();
                        let w = ui.available_width(); let pic = 96.0; let tw = w - 52.0 - (pic + 6.0) * 2.0 - 8.0; let g = ui.painter().layout(help, FontId::proportional(13.0), style::soft(ui), tw.max(120.0)); let h = (62.0 + g.size().y).max(pic + 12.0);
                        let (r, e) = ui.allocate_exact_size(vec2(w, h), Sense::click()); let v = ui.visuals(); let q = ui.painter(); q.rect_filled(r, 9.0, if e.hovered() { v.widgets.hovered.bg_fill } else { v.widgets.inactive.weak_bg_fill }); if k == 0 { q.rect_stroke(r, 9.0, Stroke::new(1.5_f32, v.hyperlink_color), StrokeKind::Inside); }
                        q.text(r.left_top() + vec2(24.0, 26.0), Align2::CENTER_CENTER, (k + 1).to_string(), FontId::new(24.0, egui::FontFamily::Name("bold".into())), v.hyperlink_color);
                        let x0 = r.left() + 50.0; let line = |s: &str, y: f32, f: FontId, col: Color32| { let mut j = egui::text::LayoutJob::simple_singleline(s.into(), f, col); j.wrap = egui::text::TextWrapping::truncate_at_width(tw); let g = q.layout_job(j); q.galley(pos2(x0, r.top() + y), g, col); };
                        line(&a, 7.0, FontId::new(17.0, egui::FontFamily::Name("bold".into())), v.text_color()); line(&format!("{z}   ·   {:.0} %", share * 100.0), 32.0, FontId::proportional(12.5), style::soft(ui)); q.galley(pos2(x0, r.top() + 54.0), g, style::soft(ui));
                        for (m, (x, who)) in ex.iter().enumerate() { let q0 = Rect::from_min_size(pos2(r.right() - (pic + 6.0) * (ex.len() - m) as f32, r.top() + 6.0), vec2(pic, pic)); let s = x.size_vec2(); let uv = if s.x > s.y { vec2(s.y / s.x, 1.0) } else { vec2(1.0, s.x / s.y) }; q.add(egui::epaint::RectShape::filled(q0, 7.0, Color32::WHITE).with_texture(x.id(), Rect::from_center_size(pos2(0.5, 0.5), uv))); let e = ui.interact(q0, ui.id().with(("ex", k, m)), Sense::hover()); e.on_hover_ui(|ui| { let k = 420.0 / s.x.max(s.y); ui.image((x.id(), s * k)); ui.label(RichText::new(who).small()); }); }
                        e.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &a)); if e.clicked() || (d.q.is_empty() && !c.wants_keyboard_input() && c.input(|i| i.key_pressed([Key::Num1, Key::Num2, Key::Num3][k]))) { pick = Some(*id); }
                        ui.add_space(3.0);
                    }
                    ui.label(RichText::new(t("Press 1, 2 or 3, or click the right name.")).weak()); if l.iter().take(3).any(|x| book.birds().name(x.0).auto) { star_note(ui); }
                    let e = ui.add(egui::TextEdit::singleline(&mut d.q).hint_text(t("Another name: write a part of it")).desired_width(f32::INFINITY).margin(egui::Margin::symmetric(10, 8))); if e.lost_focus() && c.input(|i| i.key_pressed(Key::Escape)) { d.q.clear(); }
                    if d.q.trim().len() > 1 { let l = book.birds().find(&d.q, &country, month(time)); if l.is_empty() { ui.label(RichText::new(t("No bird or animal has this name.")).weak()); } ui.horizontal_wrapped(|ui| for n in l { let (a, z) = names(&n); if ui.button(a).on_hover_text(z).clicked() { pick = Some(n.id); } }); }
                }
            }); });
        });
        ui.separator(); let free = !c.wants_keyboard_input() && d.q.is_empty(); let key = |k: Key| free && c.input(|i| i.key_pressed(k));
        ui.horizontal_wrapped(|ui| {
            let big = |ui: &mut egui::Ui, s: String| ui.add(egui::Button::new(RichText::new(s).size(15.0)).min_size(vec2(0.0, 36.0)));
            if big(ui, format!("{}  {}  (B)", ic::PROHIBIT, t("Not a bird"))).clicked() || key(Key::B) { pick = Some(NO_BIRD); }
            if big(ui, format!("{}  {}  ({})", ic::ARROW_RIGHT, t("Later"), "→")).clicked() || key(Key::ArrowRight) { step = 1; } if d.i > 0 && (big(ui, format!("{}  {}", ic::ARROW_LEFT, t("Back"))).clicked() || key(Key::ArrowLeft)) { step = -1; }
            if !burst.is_empty() { ui.checkbox(&mut d.burst, format!("{} ({})", t("Also for the other shots of this moment"), burst.len())); }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| if ui.add(egui::Button::new(t("Close")).min_size(vec2(90.0, 36.0))).clicked() { *keep = false; });
        });
        if let Some(id) = pick { let mut v = vec![p.clone()]; if d.burst { v.extend(burst); } if id == NO_BIRD { self.no_bird(&v); } else { self.name_birds(&v, id, self.cfg.name_words); } d.done += v.len(); d.list.retain(|x| *x == p || !v.contains(x)); d.i = d.list.iter().position(|x| *x == p).unwrap_or(d.i); step = 1; }
        if step != 0 { d.go(step); }
    }
    /// The user says that there is no bird in these pictures.
    pub fn no_bird(&mut self, v: &[PathBuf]) { self.tell_maker(v, None); for p in v { self.groups.my_birds.insert(p.clone(), NO_BIRD); self.work.store.set_bird(p, Some(NO_BIRD)); self.work.store.unlearn(p); } self.learn_again(); }

    // ---------- the life list ----------
    pub fn life(&mut self) { let mut m: BTreeMap<u32, Vec<Found>> = BTreeMap::new(); let l = self.work.store.found(); let all = l.len(); for f in l { m.entry(f.id).or_default().push(f); } self.dlg = Some(Dialog::More(More::Life(Box::new(Life { l: m.into_iter().collect(), q: String::new(), by: 0, all, sure_only: false })))); }
    pub fn life_window(&mut self, ui: &mut egui::Ui, d: &mut Life, high: f32, keep: &mut bool) {
        let Some(b) = know::names() else { *keep = false; return }; let mut open = None;
        let mut l: Vec<(u32, (String, String), Vec<&Found>)> = d.l.iter().map(|(i, v)| (*i, names(&b.birds().name(*i)), v.iter().filter(|f| !d.sure_only || f.mine).collect::<Vec<_>>())).filter(|x| !x.2.is_empty()).collect(); let n = l.len(); let q = know::plain(&d.q); l.retain(|x| q.split_whitespace().all(|w| know::plain(&format!("{} {}", x.1.0, x.1.1)).contains(w)));
        let first = |v: &[&Found]| v.iter().map(|f| f.taken).filter(|t| *t != 0).min().unwrap_or(i64::MAX); match d.by { 0 => l.sort_by_key(|x| std::cmp::Reverse(match first(&x.2) { i64::MAX => 0, t => t })), 1 => l.sort_by(|a, b| a.1.0.cmp(&b.1.0)), _ => l.sort_by_key(|x| std::cmp::Reverse(x.2.len())) }
        ui.horizontal(|ui| { ui.label(style::bold(format!("{}: {n} {}", t("My bird list"), t("kinds of birds"))).size(21.0)); ui.label(RichText::new(format!("{} {}", d.all, t("pictures"))).weak()); });
        ui.label(RichText::new(t("Birds the app was sure about, and birds you named. It grows with every folder you open.")).weak()); if l.iter().any(|x| b.birds().name(x.0).auto) { star_note(ui); }
        ui.horizontal_wrapped(|ui| { ui.add(egui::TextEdit::singleline(&mut d.q).hint_text(format!("{}  {}", ic::MAGNIFYING_GLASS, t("Search a bird"))).desired_width(230.0).margin(egui::Margin::symmetric(10, 7))); for (i, s) in [t("Newest first"), t("By name"), t("Most pictures")].into_iter().enumerate() { ui.selectable_value(&mut d.by, i as u8, s); } ui.checkbox(&mut d.sure_only, t("Only names I gave")); });
        ui.separator(); egui::ScrollArea::vertical().max_height((high - 190.0).max(200.0)).auto_shrink([false, false]).show_rows(ui, 46.0, l.len(), |ui, r| for (id, (a, z), v) in &l[r] {
            let (r, e) = ui.allocate_exact_size(vec2(ui.available_width() - 8.0, 43.0), Sense::click()); let f = v.iter().filter(|f| f.taken != 0).min_by_key(|f| f.taken).or(v.first()).unwrap(); let last = v.iter().max_by_key(|f| f.taken).unwrap(); let vis = ui.visuals(); let p = ui.painter(); if e.hovered() { p.rect_filled(r, 7.0, vis.widgets.hovered.bg_fill); }
            let cut = |s: &str, at: egui::Pos2, w: f32, f: FontId, col: Color32| { let mut j = egui::text::LayoutJob::simple_singleline(s.into(), f, col); j.wrap = egui::text::TextWrapping::truncate_at_width(w); let g = p.layout_job(j); p.galley(at, g, col); }; let half = r.width() * 0.55;
            cut(a, r.min + vec2(8.0, 3.0), half - 20.0, FontId::new(15.5, egui::FontFamily::Name("bold".into())), vis.text_color()); cut(z, r.min + vec2(8.0, 24.0), half - 20.0, FontId::proportional(12.0), style::soft(ui));
            let d8 = |x: i64| if x == 0 { "–".to_string() } else { let d = meta::date_parts(x); format!("{:04}-{:02}-{:02}", d[0], d[1], d[2]) }; cut(&format!("{} {}{}", t("First:"), d8(f.taken), if f.taken != last.taken { format!("     {} {}", t("last:"), d8(last.taken)) } else { String::new() }), r.min + vec2(half, 3.0), r.width() - half - 60.0, FontId::proportional(13.0), vis.text_color());
            cut(&f.gps.map(|g| format!("{} {:.3}, {:.3}", ic::MAP_PIN, g.0, g.1)).unwrap_or_else(|| f.path.parent().and_then(|p| p.file_name()).map(|n| format!("{} {}", ic::FOLDER, n.to_string_lossy())).unwrap_or_default()), r.min + vec2(half, 23.0), r.width() - half - 60.0, FontId::proportional(12.0), style::soft(ui)); p.text(r.right_center() - vec2(10.0, 0.0), Align2::RIGHT_CENTER, v.len().to_string(), FontId::proportional(17.0), vis.text_color());
            e.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, a)); let _ = id; if e.on_hover_text(t("Click: open the newest picture")).clicked() { open = Some(last.path.clone()); }
        });
        ui.add_space(6.0); ui.horizontal(|ui| { if ui.add(egui::Button::new(t("Close")).min_size(vec2(90.0, 34.0))).clicked() { *keep = false; } if ui.button(format!("{}  {}", ic::FILE_CSV, t("Save as a table (CSV)"))).clicked() { let s = csv(b.birds(), &d.l); self.work.later(move || rfd::FileDialog::new().set_file_name("bird-list.csv").add_filter("CSV", &["csv"]).save_file().map(|p| std::fs::write(&p, s).map(|_| p).map_err(|e| e.to_string())), |a, r| match r { Some(Ok(p)) => a.say(format!("{}: {}", t("Saved"), p.display())), Some(Err(e)) => a.fail(e), None => {} }); } });
        if let Some(p) = open { if p.is_file() { *keep = false; self.open_file(p); } else { self.fail(t("This picture is not there any more.")); } }
    }

    // ---------- folders by bird ----------
    pub fn start_sort(&mut self) {
        let pick = self.targets(); let only = pick.len() > 1; let mut m: BTreeMap<u32, Vec<PathBuf>> = BTreeMap::new();
        for i in &self.shown { let p = &self.files[*i].path; if only && !pick.contains(p) { continue; } if let Some(r) = self.groups.told.get(p) { if r.v == Verdict::Sure && r.id < NO_BIRD { m.entry(r.id).or_default().push(p.clone()); } } }
        if m.is_empty() { self.say(t("There are no sure bird names in these pictures yet.")); return; } self.dlg = Some(Dialog::More(More::Sort(Box::new(Sort { to: self.dir.clone(), mv: false, how: if lang::is_vi() { 1 } else if lang::auto() { 4 } else { 0 }, v: m.into_iter().collect() }))));
    }
    pub fn sort_window(&mut self, ui: &mut egui::Ui, d: &mut Sort, high: f32, keep: &mut bool) {
        let Some(b) = know::names() else { *keep = false; return }; title(ui, t("Put the pictures into folders by bird")); let n: usize = d.v.iter().map(|x| x.1.len()).sum(); ui.label(format!("{n} {}  ·  {} {}", t("pictures"), d.v.len(), t("kinds of birds"))); ui.label(RichText::new(t("Only sure names and names you gave. Star files go along. Nothing is replaced.")).weak());
        let how = d.how; let name = |id: u32| { let n = b.birds().name(id); let s = match how { 1 if !n.vi.is_empty() => super::groups::vi_file(&n), 2 if !n.vi.is_empty() => format!("{} - {}", n.en, cap(&n.vi)), 3 => format!("{} ({})", n.en, n.sci), 4 if !n.own.is_empty() => cap(&n.own), 5 if !n.own.is_empty() => format!("{} ({})", cap(&n.own), n.en), _ => n.en }; s.chars().map(|c| if "\\/:*?\"<>|".contains(c) { '-' } else { c }).collect::<String>() };
        ui.add_space(6.0); ui.horizontal_wrapped(|ui| { ui.label(t("Folder names")); for (i, s) in ["English", "Tiếng Việt", "English - Tiếng Việt", "English (Latin)"].into_iter().enumerate() { ui.selectable_value(&mut d.how, i as u8, s); } if lang::auto() { ui.selectable_value(&mut d.how, 4, lang::own_name()); ui.selectable_value(&mut d.how, 5, format!("{} (English)", lang::own_name())); } });
        ui.horizontal(|ui| { ui.label(t("In this folder")); if ui.button(format!("{}  {}", ic::FOLDER, d.to.as_ref().map(|p| p.display().to_string()).unwrap_or_else(|| t("Choose folder").into()))).clicked() { let from = d.to.clone(); self.work.later(move || { let mut f = rfd::FileDialog::new(); if let Some(x) = from { f = f.set_directory(x); } f.pick_folder() }, |a, r| if let (Some(p), Some(Dialog::More(More::Sort(d)))) = (r, &mut a.dlg) { d.to = Some(p); }); } });
        ui.horizontal(|ui| { ui.radio_value(&mut d.mv, false, t("Copy (the pictures also stay where they are)")); ui.radio_value(&mut d.mv, true, t("Move")); });
        egui::ScrollArea::vertical().max_height((high - 330.0).clamp(90.0, 260.0)).auto_shrink([false, true]).show(ui, |ui| for (i, v) in &d.v { ui.label(format!("{}  {}   {}", ic::FOLDER, name(*i), v.len())); });
        if super::more::buttons(ui, if d.mv { t("Move") } else { t("Copy") }, d.to.is_some() && self.busy.is_none(), keep) {
            let to = d.to.clone().unwrap(); let mv = d.mv; let l: Vec<(PathBuf, PathBuf)> = d.v.iter().flat_map(|(i, v)| { let f = to.join(name(*i)); v.iter().map(move |p| (p.clone(), f.clone())).collect::<Vec<_>>() }).collect(); let st = self.work.store.clone();
            self.long(if mv { t("Moving") } else { t("Copying") }, move |pr| { pr.all.store(l.len(), SeqCst); let (mut ok, mut bad) = (vec![], vec![]); for (p, f) in l { if pr.stop.load(SeqCst) { break; } match put(&p, &f, mv) { Ok(q) => { if mv { st.file_moved(&p, &q); } ok.push(p); } Err(e) => bad.push(format!("{}: {e}", p.display())) } pr.done.fetch_add(1, SeqCst); } (ok, bad) }, move |a, (ok, bad)| { if mv { a.gone(&ok); } a.refresh(); a.tree.clear(); if let Some(d) = a.dir.clone() { a.need_tree(&d); } a.say(format!("{}: {}", if mv { t("Moved") } else { t("Copied") }, ok.len())); if let Some(b) = bad.first() { let s = format!("{b} ({})", bad.len()); a.fail(s); } });
        }
    }

    // ---------- the size of the models ----------
    pub fn level_window(&mut self, ui: &mut egui::Ui, d: &mut Option<Result<brain::Test, ()>>, keep: &mut bool) {
        title(ui, t("How should the birds be named?"));
        if brain::joining() { ui.horizontal(|ui| { ui.spinner(); ui.label(t("The model files are being put together. This happens only once and takes about a minute.")); }); ui.ctx().request_repaint_after(std::time::Duration::from_millis(300)); return; }
        if !know::have_birds() { ui.add(egui::Label::new(RichText::new(format!("{}  {}", ic::WARNING, t("The bird models are missing. The folder “models” must lie beside the program."))).color(ui.visuals().warn_fg_color)).wrap()); ui.add_space(10.0); if ui.button(t("Close")).clicked() { *keep = false; } return; }
        if d.is_none() { let id = egui::Id::new("testing"); if !ui.data(|x| x.get_temp::<bool>(id).unwrap_or(false)) { ui.data_mut(|x| x.insert_temp(id, true)); self.work.later(|| know::names().map(|b| brain::test(&b.birds().maps())), move |a, r| { a.work.ctx.data_mut(|x| x.insert_temp(id, false)); if let Some(r) = &r { if !a.cfg.level_asked { a.cfg.level = (1..=r.best).rev().find(|l| brain::have(*l)).unwrap_or(1); } } if let Some(Dialog::More(More::Level(d))) = &mut a.dlg { *d = Some(r.ok_or(())); } }); } ui.horizontal(|ui| { ui.spinner(); ui.label(t("Testing this computer ...")); }); }
        let best = match d { Some(Ok(x)) => { ui.label(format!("{}: {}", t("This computer"), [x.card.as_ref().map(|c| format!("{} ({:.0} GB)", c.0, c.1 as f32 / 1024.0)), Some(format!("{} {}", x.cores, t("processor threads"))), (x.memory > 0.0).then(|| format!("{:.0} GB {}", x.memory, t("memory"))), (x.light < 90.0).then(|| format!("{:.2} s {}", x.light, t("for one bird (light)")))].into_iter().flatten().collect::<Vec<_>>().join("  ·  "))); x.best } _ => 0 }; ui.add_space(6.0);
        for (l, name, a, b) in [(1u8, t("Light (small)"), t("For old or weak computers. Small and quick."), "BirdTrace"), (2, t("Medium"), t("For most computers. Says “sure” more often."), "BirdTrace + OSEA"), (3, t("Heavy"), t("Best names. For a graphics card with 4 GB, or if you can wait."), "BirdTrace + BioCLIP 2.5")] {
            let have = brain::have(l); let on = self.cfg.level == l; let (r, e) = ui.allocate_exact_size(vec2(ui.available_width(), 62.0), if have { Sense::click() } else { Sense::hover() }); let v = ui.visuals(); let p = ui.painter(); p.rect_filled(r, 9.0, if e.hovered() && have { v.widgets.hovered.bg_fill } else { v.widgets.inactive.weak_bg_fill }); if on { p.rect_stroke(r, 9.0, Stroke::new(2.5_f32, v.hyperlink_color), StrokeKind::Inside); }
            let col = if have { v.text_color() } else { style::soft(ui) }; p.text(r.left_center() + vec2(26.0, 0.0), Align2::CENTER_CENTER, if on { ic::CHECK_CIRCLE } else { ic::CIRCLE }, FontId::proportional(26.0), col); p.text(r.left_top() + vec2(52.0, 20.0), Align2::LEFT_CENTER, format!("{name}{}", if l == best { format!("   ·   {}", t("suggested for this computer")) } else { String::new() }), FontId::new(17.0, egui::FontFamily::Name("bold".into())), col); p.text(r.left_top() + vec2(52.0, 43.0), Align2::LEFT_CENTER, if have { format!("{a}   ({b})") } else { t("The files of this size are not here.").into() }, FontId::proportional(13.0), style::soft(ui));
            e.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, on, name)); if e.clicked() { self.cfg.level = l; self.cfg.level_asked = true; } if l == 3 && !have { super::groups::get_names(ui, &crate::fetch::HEAVY, 300.0); } ui.add_space(4.0);
        }
        if brain::card().is_some() { ui.checkbox(&mut self.cfg.card, t("Use the graphics card")); } ui.checkbox(&mut self.cfg.auto_names, t("Name the birds of every folder by itself, in the background"));
        ui.add(egui::Label::new(RichText::new(t("The birds are named on this computer. No program is always right: please check rare birds.")).weak()).wrap()); ui.add_space(8.0);
        if style::primary(ui, t("OK")).clicked() { *keep = false; self.cfg.level_asked = true; if !self.cfg.report.asked { self.dlg = Some(Dialog::More(More::Share)); } }
    }
    /// The models follow the settings; after a change the pictures are looked at again.
    pub fn follow_level(&mut self) { let now = (self.cfg.level, self.cfg.card); if self.groups.level != Some(now) { let first = self.groups.level.is_none(); self.groups.level = Some(now); brain::choose(now.0, now.1); if !first { self.groups.forget_birds(); } } }
}
/// What the star behind a name means.
pub(super) fn star_note(ui: &mut egui::Ui) { if lang::auto() { return; } ui.label(RichText::new(t("* Vietnamese name translated automatically. It can be wrong; the English name is right.")).small().weak()); }
/// Copies or moves one picture with its star files into a folder. Nothing is replaced.
fn put(p: &Path, dir: &Path, mv: bool) -> Result<PathBuf, String> {
    if p.parent() == Some(dir) { return Ok(p.into()); } std::fs::create_dir_all(dir).map_err(|e| e.to_string())?; let to = save::free_name(&dir.join(p.file_name().unwrap_or_default()));
    let one = |a: &Path, b: &Path| -> std::io::Result<()> { if mv && std::fs::rename(a, b).is_ok() { return Ok(()); } let n = std::fs::copy(a, b)?; if n != std::fs::metadata(a)?.len() { let _ = std::fs::remove_file(b); return Err(std::io::Error::other("the copy is not complete")); } if let Ok(m) = std::fs::metadata(a).and_then(|m| m.modified()) { let _ = std::fs::File::options().write(true).open(b).and_then(|f| f.set_modified(m)); } if mv { std::fs::remove_file(a)?; } Ok(()) };
    let side: Vec<(PathBuf, PathBuf)> = meta::sidecars(p).into_iter().zip(meta::sidecars(&to)).enumerate().filter(|(i, (s, q))| s.exists() && !q.exists() && (decode::is_raw(p) || *i != 0)).map(|x| x.1).collect(); one(p, &to).map_err(|e| e.to_string())?; for (s, q) in side { one(&s, &q).map_err(|e| e.to_string())?; } Ok(to)
}
fn csv(b: &Birds, l: &[(u32, Vec<Found>)]) -> Vec<u8> {
    let q = |s: &str| format!("\"{}\"", s.replace('"', "\"\"")); let d8 = |x: i64| if x == 0 { String::new() } else { let d = meta::date_parts(x); format!("{:04}-{:02}-{:02}", d[0], d[1], d[2]) };
    // the mark at the beginning tells Excel that the letters are Unicode
    let own = lang::auto(); let mut o = String::from("\u{feff}"); if own { o += &format!("{},", lang::own_name()); } o += "English,Tiếng Việt (* = tự dịch / automatic),Latin,Pictures,First date,Last date,Latitude,Longitude,Named by you,File\r\n";
    for (i, v) in l { let n = b.name(*i); let f = v.iter().filter(|f| f.taken != 0).min_by_key(|f| f.taken).unwrap_or(&v[0]); let last = v.iter().map(|f| f.taken).max().unwrap_or(0); if own { o += &format!("{},", q(&cap(&n.own))); } o += &format!("{},{},{},{},{},{},{},{},{},{}\r\n", q(&n.en), q(&format!("{}{}", cap(&n.vi), if n.auto { "*" } else { "" })), q(&n.sci), v.len(), d8(f.taken), d8(last), f.gps.map(|g| format!("{:.5}", g.0)).unwrap_or_default(), f.gps.map(|g| format!("{:.5}", g.1)).unwrap_or_default(), if v.iter().any(|f| f.mine) { "yes" } else { "no" }, q(&f.path.display().to_string())); } o.into_bytes()
}
/// Remembers what was found, for the life list.
pub fn keep_found(s: &Store, told: &HashMap<PathBuf, Told>, l: &[Shot], kept: &HashMap<PathBuf, (u32, bool, i64)>) -> Vec<(PathBuf, (u32, bool, i64))> { let v: Vec<Found> = l.iter().filter_map(|x| { let r = told.get(x.path)?; Some(Found { path: x.path.clone(), id: if r.v == Verdict::Sure && r.id < NO_BIRD { r.id } else { u32::MAX }, mine: r.mine, taken: x.time, gps: x.gps }) }).filter(|f| kept.get(&f.path) != Some(&(f.id, f.mine, f.taken))).collect(); if !v.is_empty() { s.put_found(&v); } v.into_iter().map(|f| (f.path, (f.id, f.mine, f.taken))).collect() }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn nothing_is_replaced() {
        let d = std::env::temp_dir().join(format!("pvai-put-{}", std::process::id())); let _ = std::fs::remove_dir_all(&d); std::fs::create_dir_all(d.join("x")).unwrap(); let a = d.join("a.nef"); std::fs::write(&a, b"new").unwrap(); std::fs::write(meta::sidecars(&a)[0].clone(), b"stars").unwrap(); std::fs::write(d.join("x/a.nef"), b"old").unwrap();
        let q = put(&a, &d.join("x"), false).unwrap(); assert_ne!(q, d.join("x/a.nef")); assert_eq!(std::fs::read(d.join("x/a.nef")).unwrap(), b"old"); assert_eq!(std::fs::read(&q).unwrap(), b"new"); assert_eq!(std::fs::read(&meta::sidecars(&q)[0]).unwrap(), b"stars"); assert!(a.exists());
        let q = put(&a, &d.join("y"), true).unwrap(); assert!(!a.exists() && q == d.join("y/a.nef") && meta::sidecars(&q)[0].exists()); let _ = std::fs::remove_dir_all(&d);
    }
    /// These need the folder with the models (PVAI_MODELS); without it they do nothing.
    #[test] fn places() {
        let Some(b) = know::names() else { eprintln!("no models: skipped"); return }; let p = |c: &str, a: f64, o: f64| b.birds().place(c, Some((a, o)));
        assert_eq!([p("", 16.05, 108.2), p("VN", 21.0, 105.8), p("VN", 10.8, 106.7), p("VN", 19.07, 72.87), p("VN", 51.5, -0.1), p("", 48.85, 2.35), p("LA", 17.96, 102.6), p("TH", 13.75, 100.5), p("AL", 16.05, 108.2)], ["VN-2", "VN-1", "VN-3", "IN", "GB", "FR", "LA", "TH", "VN-2"].map(String::from));
        assert_eq!([b.birds().place("VN", None), b.birds().place("VN-2", Some((0.0, 0.0))), b.birds().place("VN", Some((f64::NAN, 1.0)))], ["VN", "VN-2", "VN"].map(String::from));
    }
    fn seen(l: &[(u32, f32)]) -> Arc<Seen> { let mut v: Vec<(u32, f32)> = l.to_vec(); for i in 0..60 { v.push((9000 + i, -30.0 - i as f32)); } Arc::new(Seen { bird: true, best: v, level: 1, ..Default::default() }) }
    #[test] fn a_burst_helps_the_weak_picture() {
        let Some(b) = know::names() else { return }; let id = |s: &str| b.birds().find(s, "", 0).into_iter().find(|n| n.en == s).unwrap().id; let (x, y, z) = (id("Oriental Magpie-Robin"), id("White-rumped Shama"), id("Black-headed Gull"));
        let p: Vec<PathBuf> = (0..5).map(|i| PathBuf::from(format!("/a/{i}.jpg"))).collect(); let (good, weak, other) = (seen(&[(x, 0.0), (y, -9.0)]), seen(&[(y, -0.6), (x, -0.8)]), seen(&[(z, 0.0), (9100, -9.0)])); let t0 = 1_700_000_000;
        let s = |i: usize, t: i64, e: &'static str| (i, t, e); let l: Vec<Shot> = [s(0, 0, "g"), s(1, 2, "w"), s(2, 3, "g"), s(3, 5, "o"), s(4, 500, "w")].iter().map(|(i, t, e)| Shot { path: &p[*i], time: t0 + t, gps: None, seen: Some(match *e { "g" => &good, "w" => &weak, _ => &other }), mine: None }).collect();
        let r = judge(&b, &l, ""); assert_eq!((r[&p[0]].id, r[&p[0]].v), (x, Verdict::Sure)); assert_eq!(r[&p[1]].id, x, "the neighbours decide"); assert_eq!(r[&p[1]].burst.len(), 2); assert_eq!((r[&p[3]].id, r[&p[3]].burst.len()), (z, 0), "another bird in the same second stays alone"); assert_ne!(r[&p[4]].v, Verdict::Sure); assert!(r[&p[4]].burst.is_empty());
        // a name that the user gave counts for the weak neighbour, and "not a bird" is kept
        let mut l = l; l[0].mine = Some(y); l[4].mine = Some(NO_BIRD); let r = judge(&b, &l, ""); assert!(r[&p[0]].mine && r[&p[0]].id == y); assert_eq!((r[&p[1]].id, r[&p[1]].v), (y, Verdict::Probably)); assert_eq!((r[&p[4]].id, r[&p[4]].v), (NO_BIRD, Verdict::Unknown));
    }
    #[test] fn the_store_keeps_names() {
        let d = std::env::temp_dir().join(format!("pvai-store-{}", std::process::id())); let _ = std::fs::remove_dir_all(&d); std::env::set_var("PVAI_DATA", &d); let s = Store::open(); let (a, b) = (PathBuf::from("/x/a.nef"), PathBuf::from("/y/a.nef"));
        let f = Found { path: a.clone(), id: 7, mine: true, taken: 5, gps: Some((16.0, 108.0)) }; s.put_found(&[f.clone()]); s.set_bird(&a, Some(7)); s.learn(&a, 7, &[1, 255, 3]); for i in 0..15 { s.learn(Path::new(&format!("/z/{i}")), 9, &[i]); }
        assert_eq!(s.found(), [f.clone()]); assert_eq!(s.learned().iter().filter(|x| x.0 == 9).count(), 10); assert!(s.learned().contains(&(7, vec![1, -1, 3]))); s.file_moved(&a, &b); assert_eq!(s.found()[0].path, b); assert_eq!(s.my_birds()[&b], 7);
        s.put_found(&[Found { id: u32::MAX, path: b.clone(), ..f }]); s.unlearn(&b); assert!(s.found().is_empty()); assert!(!s.learned().iter().any(|x| x.0 == 7)); std::env::remove_var("PVAI_DATA"); let _ = std::fs::remove_dir_all(&d);
    }
}
