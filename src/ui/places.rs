//! Places of photos in the window: city folders (lists, nothing is copied), giving a place to photos, similar photos, guesses, and the way into the film part.
use super::{browse::item, dialogs::{count, title, Dialog}, layout::Drop, more::More, style::{self, ic}, App, Mode};
use crate::{ai, decode, film, lang::t, meta::{self, Info}, place::{self, Spot, Town, Why}, save};
use eframe::egui::{self, pos2, vec2, Align2, Color32, FontId, RichText, Sense, Stroke, StrokeKind};
use std::{collections::{HashMap, HashSet}, path::{Path, PathBuf}, sync::{atomic::{AtomicBool, Ordering::SeqCst}, Arc}, time::Instant};

/// What was written before: name, country, point.
type Old = (String, String, Option<(f64, f64)>);
#[derive(Default)]
pub struct Geo {
    /// every photo that the program has seen and that has a place
    pub all: HashMap<PathBuf, Spot>, loaded: bool, pub mine: Vec<Town>, pub cities: Vec<(Town, usize)>, pub version: u64, listed: u64, listed_at: Option<Instant>,
    fresh: Vec<PathBuf>, dirty: Vec<(PathBuf, Option<Spot>)>, /// photos of a group on the map that is shown as a list
    pub picked: Vec<PathBuf>, pub undo: Option<(Instant, String, Vec<(PathBuf, Old)>)>, pub map: super::map::View, saving: Option<Instant>,
}
/// The window "Where was this?"
pub struct Ask { pub v: Vec<PathBuf>, q: String, asked: String, hits: Vec<Town>, guess: Vec<(Town, Why)>, ready: bool, ai: Option<Result<(Town, u8, String), String>>, busy: bool, stop: Arc<AtomicBool>, first: bool }
impl std::ops::Drop for Ask { fn drop(&mut self) { self.stop.store(true, SeqCst); } }

impl App {
    /// No AI, no bird names, no internet.
    pub fn simple(&self) -> bool { crate::store::simple() }
    pub fn news_of(&mut self, p: PathBuf) { self.geo.fresh.push(p); }
    /// Keeps the list of places up to date with what was read from the files.
    pub fn geo_step(&mut self, ctx: &egui::Context) {
        if !self.geo.loaded { self.geo.loaded = true; let w = self.work.clone(); place::start(move || { let (p, c) = (w.store.places(), w.store.cities()); w.send(super::Msg::Call(Box::new(move |a: &mut App| { for (f, s) in p { a.geo.all.entry(f).or_insert(s); } a.geo.mine = c; a.geo.version += 1; }))); }); }
        if place::world().is_none() { return; }
        if !self.geo.fresh.is_empty() {
            let w = place::world().unwrap(); let n = self.geo.fresh.len().min(1500); let mut any = false;
            for p in self.geo.fresh.drain(..n).collect::<Vec<_>>() { let Some(i) = self.file(&p).and_then(|f| f.info.as_ref()) else { continue }; let s = place::of(&w, i, &self.geo.mine); if self.geo.all.get(&p) != s.as_ref() { match &s { Some(s) => { self.geo.all.insert(p.clone(), s.clone()); } None => { self.geo.all.remove(&p); } } self.geo.dirty.push((p, s)); any = true; } }
            if any { self.geo.version += 1; } if !self.geo.fresh.is_empty() { ctx.request_repaint(); }
        }
        if !self.geo.dirty.is_empty() && self.geo.saving.is_none_or(|t| t.elapsed().as_secs() >= 2) { self.geo.saving = Some(Instant::now()); let (l, s) = (std::mem::take(&mut self.geo.dirty), self.work.store.clone()); std::thread::spawn(move || s.put_places(&l)); }
        if !self.geo.dirty.is_empty() { ctx.request_repaint_after(std::time::Duration::from_secs(2)); }
        if self.geo.listed != self.geo.version && self.geo.listed_at.is_none_or(|t| t.elapsed().as_millis() > 400) { self.geo.listed = self.geo.version; self.geo.listed_at = Some(Instant::now()); let mut m: HashMap<(&str, &str), (usize, Option<(f64, f64)>)> = HashMap::new(); for s in self.geo.all.values() { if s.city.is_empty() { continue; } let e = m.entry((&s.city, &s.land)).or_insert((0, s.at)); e.0 += 1; }
            for t in &self.geo.mine { m.entry((&t.name, &t.land)).or_insert((0, t.at)); } let mut v: Vec<(Town, usize)> = m.into_iter().map(|((n, l), (k, at))| (Town { name: n.into(), other: String::new(), land: l.into(), at }, k)).collect(); let k = |t: &Town| (t.land != "VN", t.land.clone(), film::util::fold(&t.name)); v.sort_by(|a, b| k(&a.0).cmp(&k(&b.0))); self.geo.cities = v; }
        else if self.geo.listed != self.geo.version { ctx.request_repaint_after(std::time::Duration::from_millis(420)); }
    }
    /// The files of a list: a city, or a group from the map.
    pub fn list_of(&self, d: &Path) -> Vec<PathBuf> { match place::city_of(d) { Some((n, l)) => { let mut v: Vec<PathBuf> = self.geo.all.iter().filter(|x| x.1.city == n && x.1.land == l).map(|x| x.0.clone()).collect(); v.sort(); v } None => self.geo.picked.clone() } }
    /// Photos that are gone are taken off the lists.
    pub fn geo_gone(&mut self, v: &[PathBuf]) { for p in v { if self.geo.all.remove(p).is_some() { self.geo.dirty.push((p.clone(), None)); self.geo.version += 1; } } }
    pub fn place_line(&self, p: &Path) -> Option<String> { let s = self.geo.all.get(p)?; (!s.city.is_empty()).then(|| s.city.clone()) }

    // ---------- the list at the left ----------
    pub fn city_rows(&mut self, ui: &mut egui::Ui, most: f32) {
        ui.horizontal(|ui| { ui.label(style::bold(t("Cities and places")).small()); if style::icon_sized(ui, ic::PLUS, t("New city folder"), false, 24.0).clicked() { self.dlg = Some(Dialog::More(More::City(String::new(), vec![]))); } if style::icon_sized(ui, ic::MAP_TRIFOLD, t("Photo map (M)"), self.mode == Mode::Map, 24.0).clicked() { self.open_map(); } if !self.geo.cities.is_empty() && style::icon_sized(ui, if self.cfg.cities_shut { ic::CARET_RIGHT } else { ic::CARET_DOWN }, t("Open or close the list"), false, 24.0).clicked() { self.cfg.cities_shut = !self.cfg.cities_shut; } });
        if self.geo.cities.is_empty() { ui.add(egui::Label::new(RichText::new(t("Make a city folder with + and drag photos onto it.")).small().weak()).wrap()); return; }
        // while photos are dragged the list is open, so that they can be dropped
        if self.cfg.cities_shut && self.drag.is_none() { return; }
        let many = self.geo.cities.iter().any(|c| c.0.land != self.geo.cities[0].0.land); let mut last = String::new(); let mut go = None;
        egui::ScrollArea::vertical().id_salt("cities").max_height(most).auto_shrink([false, true]).show(ui, |ui| for (c, n) in self.geo.cities.clone() {
            if many && c.land != last { last = c.land.clone(); ui.label(RichText::new(place::country(&c.land)).small().weak()); }
            let d = place::folder(&c.name, &c.land); let here = self.dir.as_deref() == Some(d.as_path());
            let g = ui.painter().layout_no_wrap(c.name.clone(), FontId::proportional(14.0), if here { Color32::WHITE } else { ui.visuals().text_color() }); let k = ui.painter().layout_no_wrap(n.to_string(), FontId::proportional(12.0), if here { Color32::WHITE } else { style::soft(ui) });
            let (r, a) = ui.allocate_exact_size(vec2((g.size().x + k.size().x + 56.0).max(ui.available_width()), 27.0), Sense::click()); if !ui.is_rect_visible(r) { continue; } let v = ui.visuals().clone();
            if here { ui.painter().rect_filled(r, 6.0, v.selection.bg_fill); } else if a.hovered() { ui.painter().rect_filled(r, 6.0, v.widgets.hovered.bg_fill); }
            ui.painter().text(pos2(r.left() + 15.0, r.center().y), Align2::CENTER_CENTER, ic::MAP_PIN, FontId::proportional(17.0), if here { Color32::WHITE } else { v.hyperlink_color }); let w = g.size().x; ui.painter().galley(pos2(r.left() + 30.0, r.center().y - g.size().y / 2.0), g, Color32::WHITE); ui.painter().galley(pos2(r.left() + 38.0 + w, r.center().y - k.size().y / 2.0), k, Color32::WHITE);
            a.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &c.name));
            if self.drag.is_some() && ui.input(|i| i.pointer.hover_pos()).is_some_and(|q| r.contains(q) && ui.clip_rect().contains(q)) { self.drop_to = Some(Drop::City(c.clone())); ui.painter().rect_stroke(r, 6.0, Stroke::new(2.0_f32, v.hyperlink_color), StrokeKind::Inside); }
            if a.clicked() { go = Some(d.clone()); }
            a.context_menu(|ui| {
                if item(ui, ic::MAP_TRIFOLD, t("Show on the map"), "") { self.open_map(); if let Some(p) = c.at { self.geo.map.look(p, 9.5); } }
                if n > 0 && item(ui, ic::FILM_STRIP, t("Make a film"), "") { let v = self.list_of(&d); self.make_film(v); }
                if n == 0 && item(ui, ic::TRASH, t("Remove the empty city folder"), "") { self.work.store.put_city(&c, false); self.geo.mine.retain(|m| !m.same(&c.name, &c.land)); self.geo.version += 1; }
            });
        });
        if let Some(d) = go { if self.mode != Mode::Browse { self.set_mode(Mode::Browse); } self.go(d); }
    }
    pub fn new_city(&mut self, ui: &mut egui::Ui, q: &mut String, hits: &mut Vec<Town>) -> bool {
        let mut keep = true; title(ui, t("New city folder")); ui.add(egui::Label::new(t("Then drag photos onto it. No photo is copied or moved: it only gets the name of the place and appears in this list.")).wrap()); ui.add_space(6.0);
        let e = ui.add(egui::TextEdit::singleline(q).hint_text(t("Name of a city or place")).desired_width(f32::INFINITY).margin(egui::Margin::symmetric(10, 8))); if !e.has_focus() && !ui.input(|i| i.key_pressed(egui::Key::Enter)) { e.request_focus(); }
        if e.changed() { *hits = place::world().map(|w| place::find(&w, q, self.here(), 8)).unwrap_or_default(); } let mut new = self.town_list(ui, hits, "new"); let own = q.trim().to_string();
        if !own.is_empty() && ui.link(format!("{} “{own}”", t("Use my own name:"))).clicked() { new = Some(self.own_town(&own)); }
        if new.is_none() && ui.input(|i| i.key_pressed(egui::Key::Enter)) && !own.is_empty() { new = Some(hits.first().cloned().unwrap_or_else(|| self.own_town(&own))); }
        if let Some(c) = new { self.add_city(c); keep = false; } ui.add_space(10.0); if ui.add(egui::Button::new(t("Cancel")).min_size(vec2(90.0, 36.0))).clicked() { keep = false; } keep
    }
    fn own_town(&self, n: &str) -> Town { let n = n.replace('|', " "); Town { name: n.trim().into(), other: String::new(), land: crate::lang::region(), at: None } }
    pub fn add_city(&mut self, c: Town) { self.work.store.put_city(&c, true); if !self.geo.mine.iter().any(|m| m.same(&c.name, &c.land)) { self.geo.mine.push(c.clone()); } self.geo.version += 1; self.cfg.cities_shut = false; self.say(format!("{}: {}", t("New city folder"), c.name)); }
    /// Where most photos of this folder are: towns near it come first in the search.
    fn here(&self) -> Option<(f64, f64)> { self.files.iter().filter_map(|f| self.geo.all.get(&f.path).and_then(|s| s.at)).next().or_else(|| (crate::lang::region() == "VN").then_some((16.0, 108.0))) }
    fn town_list(&self, ui: &mut egui::Ui, l: &[Town], id: &str) -> Option<Town> {
        let mut r = None; for (i, c) in l.iter().enumerate() { ui.push_id((id, i), |ui| { let s = if c.other.is_empty() || c.other == c.name { c.long() } else { format!("{}  ({})", c.long(), c.other) }; if ui.add(egui::Button::new(format!("{}   {s}", ic::MAP_PIN)).fill(Color32::TRANSPARENT).min_size(vec2(ui.available_width(), 32.0)).truncate()).clicked() { r = Some(c.clone()); } }); } r
    }

    // ---------- giving a place ----------
    pub fn ask_place(&mut self) {
        let v = self.targets(); if v.is_empty() { return; } self.dlg = Some(Dialog::More(More::Place(Box::new(Ask { q: String::new(), asked: String::new(), hits: vec![], guess: vec![], ready: false, ai: None, busy: false, stop: Arc::new(AtomicBool::new(false)), first: true, v }))));
        self.guess_now();
    }
    fn guess_now(&mut self) {
        let Some(Dialog::More(More::Place(a))) = &self.dlg else { return }; let p = a.v[0].clone(); let i = self.file(&p).and_then(|f| f.info.clone()); let me: HashSet<PathBuf> = a.v.iter().cloned().collect(); let o: Vec<(i64, Spot)> = self.geo.all.iter().filter(|x| !me.contains(x.0)).map(|x| (x.1.taken, x.1.clone())).collect();
        self.work.later(move || { place::shared(); let i = i.unwrap_or_else(|| meta::read(&p)); let w = place::world().unwrap(); (place::guess(&w, &p, &i, &o), p) }, |a, (g, p)| if let Some(Dialog::More(More::Place(k))) = &mut a.dlg { if k.v[0] == p { k.guess = g; k.ready = true; } });
    }
    /// The window that asks for the place of the chosen photos. False closes it.
    pub fn place_window(&mut self, ui: &mut egui::Ui, k: &mut Ask, high: f32) -> bool {
        let mut keep = true; let mut new: Option<Option<Town>> = None; title(ui, t("Where was this?"));
        ui.horizontal(|ui| { if let Some(x) = self.thumb(&k.v[0]) { let s = x.size_vec2(); let z = (170.0 / s.x).min(112.0 / s.y); ui.image((x.id(), s * z)); } ui.vertical(|ui| { ui.add(egui::Label::new(style::bold(count(&k.v))).truncate());
            match self.geo.all.get(&k.v[0]) { Some(s) if !s.city.is_empty() => { ui.label(format!("{} {}", ic::MAP_PIN, Town { name: s.city.clone(), other: String::new(), land: s.land.clone(), at: None }.long())); ui.label(RichText::new(if s.hand { t("written by you") } else { t("from the GPS of the camera") }).small().weak()); } _ => { ui.label(RichText::new(t("No place yet")).weak()); } } }); });
        ui.add_space(6.0);
        egui::ScrollArea::vertical().max_height((high - 250.0).max(150.0)).auto_shrink([false, true]).show(ui, |ui| {
            let e = ui.add(egui::TextEdit::singleline(&mut k.q).hint_text(t("Name of a city or place")).desired_width(f32::INFINITY).margin(egui::Margin::symmetric(10, 8))); if k.first { k.first = false; e.request_focus(); }
            if k.q != k.asked { k.asked = k.q.clone(); k.hits = place::world().map(|w| place::find(&w, &k.q, self.here(), 7)).unwrap_or_default(); }
            if let Some(c) = self.town_list(ui, &k.hits, "hit") { new = Some(Some(c)); }
            let own = k.q.trim().to_string(); if !own.is_empty() { if ui.link(format!("{} “{own}”", t("Use my own name:"))).clicked() { new = Some(Some(self.own_town(&own))); } if e.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) { new = Some(Some(k.hits.first().cloned().unwrap_or_else(|| self.own_town(&own)))); } }
            if own.is_empty() {
                if !k.ready { ui.horizontal(|ui| { ui.spinner(); ui.label(t("Looking for a hint ...")); }); }
                if !k.guess.is_empty() { ui.add_space(4.0); ui.label(style::bold(t("Perhaps here?"))); for (i, (c, y)) in k.guess.iter().enumerate() { ui.push_id(("g", i), |ui| ui.horizontal(|ui| { if style::primary(ui, &format!("{}  {}", ic::CHECK, c.long())).clicked() { new = Some(Some(c.clone())); } ui.label(RichText::new(match y { Why::Folder => t("the name is in the folder"), Why::Time => t("a photo from about the same time is from there"), Why::Word => t("the name is in the keywords") }).small().weak()); })); } }
                let l: Vec<Town> = { let mut m: Vec<&(Town, usize)> = self.geo.cities.iter().filter(|c| !k.guess.iter().any(|g| g.0.same(&c.0.name, &c.0.land))).collect(); m.sort_by_key(|c| std::cmp::Reverse(c.1)); m.into_iter().take(12).map(|c| c.0.clone()).collect() };
                if !l.is_empty() { ui.add_space(6.0); ui.label(style::bold(t("Your places"))); ui.horizontal_wrapped(|ui| for c in &l { if ui.button(&c.name).on_hover_text(c.long()).clicked() { new = Some(Some(c.clone())); } }); }
                if !self.simple() { ui.add_space(8.0); ui.separator(); ui.horizontal_wrapped(|ui| { if ui.add_enabled(!k.busy, egui::Button::new(format!("{}  {}", ic::ROBOT, t("Let the AI look at the photo"))).min_size(vec2(0.0, 34.0))).clicked() { k.busy = true; k.ai = None; self.ai_place(&k.v[0], k.stop.clone()); } if k.busy { ui.spinner(); ui.label(t("The AI is looking. This can take a minute.")); } });
                    match &k.ai { Some(Ok((c, n, y))) => { ui.add_space(4.0); ui.horizontal(|ui| { if style::primary(ui, &format!("{}  {}", ic::CHECK, c.long())).clicked() { new = Some(Some(c.clone())); } ui.label(format!("{n} %")); }); ui.add(egui::Label::new(RichText::new(format!("{} {y}", t("Only a guess, it is often wrong.")))).wrap()); } Some(Err(e)) => { ui.add(egui::Label::new(RichText::new(e).color(ui.visuals().warn_fg_color)).wrap()); } None => { if !k.busy { ui.label(RichText::new(t("The AI on this computer guesses from what it sees. The photo does not leave the computer.")).small().weak()); } } } }
            }
        });
        ui.add_space(6.0); ui.checkbox(&mut self.cfg.copy_place, t("Also give it to similar photos of the same moment that have no place yet"));
        ui.add_space(8.0); ui.horizontal(|ui| { if ui.add(egui::Button::new(t("Cancel")).min_size(vec2(90.0, 36.0))).clicked() { keep = false; } if k.v.iter().any(|p| self.geo.all.get(p).is_some_and(|s| s.hand)) && ui.add(egui::Button::new(t("Take the place away")).min_size(vec2(90.0, 36.0))).clicked() { new = Some(None); } if ui.add(egui::Button::new(format!("{}  {}", ic::MAP_TRIFOLD, t("Photo map (M)"))).min_size(vec2(90.0, 36.0))).on_hover_text(t("On the map: right click, then “Put the chosen photos here”.")).clicked() { keep = false; self.open_map(); } });
        if let Some(c) = new { self.put_place(k.v.clone(), c, None, self.cfg.copy_place); keep = false; } keep
    }
    fn ai_place(&mut self, p: &Path, stop: Arc<AtomicBool>) {
        let q = p.to_path_buf(); let p = q.clone(); let taken = self.file(&p).and_then(|f| f.info.as_ref()).map(|i| i.taken).unwrap_or(0);
        self.work.later(move || -> Result<(Town, u8, String), String> {
            let (pic, _) = decode::thumbnail(&p, 1024)?; let j = save::jpeg(&pic, 88)?; let (city, land, sure, why) = ai::see_place(&j, taken, &stop)?; place::shared(); let l = place::land_of(&land); let w = place::world().unwrap(); let c = place::find(&w, &city, None, 8); let c = c.iter().find(|c| Some(&c.land) == l.as_ref()).or(if l.is_none() { c.first() } else { None }).cloned().unwrap_or(Town { name: city, other: String::new(), land: l.unwrap_or_default(), at: None }); Ok((c, sure, why))
        }, move |a, r| if let Some(Dialog::More(More::Place(k))) = &mut a.dlg { if k.v[0] == q { k.busy = false; k.ai = Some(r); } });
    }
    /// Writes the place beside the photos (or into the JPEG, when the user has chosen that for stars too). Nothing: takes it away.
    pub fn put_place(&mut self, v: Vec<PathBuf>, to: Option<Town>, spot: Option<(f64, f64)>, similar: bool) {
        if v.is_empty() { return; } let known: HashMap<PathBuf, Info> = self.files.iter().filter_map(|f| Some((f.path.clone(), f.info.clone()?))).collect(); let similar = similar && to.is_some();
        let l: Vec<(PathBuf, i64, bool, String)> = if similar { self.files.iter().map(|f| { let i = f.info.as_ref(); (f.path.clone(), i.map(|i| i.taken).unwrap_or(0), i.is_none_or(|i| i.gps.is_some() || i.spot.is_some() || !i.city.is_empty()), f.key()) }).collect() } else { vec![] };
        let (inside, store, n) = (self.cfg.jpeg_inside, self.work.store.clone(), v.len()); self.writing += 1; let c = to.clone().unwrap_or_default(); let name = if to.is_some() { c.long() } else { String::new() };
        self.work.later(move || {
            place::shared(); let set: HashSet<PathBuf> = v.iter().cloned().collect(); let mut all = v; let land = place::country(&c.land);
            if similar { let k: Vec<(PathBuf, i64, bool)> = l.iter().map(|x| (x.0.clone(), x.1, x.2)).collect(); all.extend(place::same_moment(&k, &set));
                // photos without a date: only those that look nearly the same
                let look = |x: &(PathBuf, i64, bool, String)| store.thumb(&x.3).and_then(|j| decode::open_bytes(&j, "jpg", 0, false).ok()).map(|s| place::print(&s.pic)).filter(|h| *h != 0); let mine: Vec<u64> = l.iter().filter(|x| x.1 == 0 && set.contains(&x.0)).filter_map(&look).collect(); if !mine.is_empty() { for x in l.iter().filter(|x| x.1 == 0 && !x.2 && !set.contains(&x.0)) { if look(x).is_some_and(|h| mine.iter().any(|m| (m ^ h).count_ones() <= 9)) { all.push(x.0.clone()); } } } }
            let todo = all.into_iter().map(|p| (p, (c.name.clone(), c.land.clone(), spot))).collect::<Vec<_>>(); write(todo, known, inside, &store, &land)
        }, move |a, (done, bad)| { let more = done.len().saturating_sub(n); let s = if name.is_empty() { format!("{}: {}", t("Place taken away"), done.len()) } else if more > 0 { format!("{name}: {n} + {more} {}", t("similar photos")) } else { format!("{name}: {}", done.len()) }; a.places_done(done, bad, Some(s)); });
    }
    pub fn undo_place(&mut self) {
        let Some((_, _, l)) = self.geo.undo.take() else { return }; let known: HashMap<PathBuf, Info> = self.files.iter().filter_map(|f| Some((f.path.clone(), f.info.clone()?))).collect(); let (inside, store) = (self.cfg.jpeg_inside, self.work.store.clone()); self.writing += 1;
        self.work.later(move || write(l, known, inside, &store, ""), |a, (done, bad)| { let n = done.len(); a.places_done(done, bad, None); a.say(format!("{}: {n}", t("Taken back"))); });
    }
    fn places_done(&mut self, done: Vec<Done>, bad: Vec<String>, told: Option<String>) {
        self.writing -= 1; if let Some(b) = bad.first() { self.fail(format!("{} ({}) {b}", t("The place could not be saved."), bad.len())); }
        let mut files = vec![]; for d in &done { if let Some(i) = self.index.get(&d.0).copied() { self.files[i].info = Some(d.2.clone()); if let Some(f) = &d.3 { files.push(f.clone()); } self.geo.fresh.push(d.0.clone()); } else if let Some(w) = place::world() { let s = place::of(&w, &d.2, &self.geo.mine); match &s { Some(s) => { self.geo.all.insert(d.0.clone(), s.clone()); } None => { self.geo.all.remove(&d.0); } } self.geo.dirty.push((d.0.clone(), s)); self.geo.version += 1; } } self.renew(files);
        if let (Some(s), false) = (told, done.is_empty()) { self.geo.undo = Some((Instant::now(), s, done.into_iter().map(|d| (d.0, d.1)).collect())); }
    }
    /// The line with "Take back" after a place was given.
    pub fn undo_line(&mut self, ctx: &egui::Context) {
        let Some((at, s, _)) = &self.geo.undo else { return }; if at.elapsed().as_secs() > 14 { return; } let s = s.clone(); let mut back = false; let mut shut = false; ctx.request_repaint_after(std::time::Duration::from_secs(1));
        egui::Area::new(egui::Id::new("place-undo")).anchor(Align2::CENTER_TOP, [0.0, 96.0]).order(egui::Order::Tooltip).show(ctx, |ui| { egui::Frame::new().fill(Color32::from_rgb(24, 72, 70)).corner_radius(10).inner_margin(egui::Margin::symmetric(16, 9)).show(ui, |ui| ui.horizontal(|ui| { ui.label(RichText::new(format!("{}  {s}", ic::MAP_PIN)).color(Color32::WHITE).size(15.5)); if ui.button(format!("{}  {}", ic::ARROW_U_UP_LEFT, t("Take back"))).clicked() { back = true; } if ui.add(egui::Button::new(RichText::new(ic::X).color(Color32::WHITE)).frame(false)).clicked() { shut = true; } })); });
        if back { self.undo_place(); } else if shut { if let Some(u) = &mut self.geo.undo { u.0 = Instant::now() - std::time::Duration::from_secs(60); } }
    }

    // ---------- films ----------
    /// Opens the film part. With photos: they go into a new film, with the places that are known.
    pub fn make_film(&mut self, v: Vec<PathBuf>) {
        if self.mode == Mode::Edit { return; } place::shared(); film::lang::follow(crate::lang::code());
        let ctx = self.work.ctx.clone(); let f = self.film.get_or_insert_with(|| Box::new(film::ui::App::new(&ctx, None)));
        if !v.is_empty() { let k = v.iter().filter_map(|p| { let s = self.geo.all.get(p)?; let a = s.at?; Some((p.clone(), (a.0, a.1, s.city.clone()))) }).collect(); f.give(v, k); }
        film::ui::App::dress(&ctx); self.came_from = Mode::Browse; self.mode = Mode::Film; self.drag = None; ctx.request_repaint();
    }
    /// The chosen photos; when only one is chosen, all that are shown.
    pub fn film_targets(&self) -> Vec<PathBuf> { let v = self.targets(); if v.len() > 1 { v } else { self.shown.iter().map(|i| self.files[*i].path.clone()).collect() } }
    pub fn film_view(&mut self, ctx: &egui::Context) {
        ctx.set_zoom_factor(self.cfg.scale.min(ctx.screen_rect().width() * ctx.zoom_factor() / 1120.0).clamp(0.6, 2.0)); let Some(f) = &mut self.film else { self.mode = Mode::Browse; return }; f.show(ctx);
        if f.back { f.back = false; f.keep(); self.leave_film(ctx); }
    }
    pub fn leave_film(&mut self, ctx: &egui::Context) { self.mode = Mode::Browse; style::fonts(ctx); style::apply(ctx, self.cfg.theme, self.cfg.scale); self.scroll_to = true; ctx.request_repaint(); }
    /// While the user looks at photos, a film can be made in the background.
    pub fn film_tick(&mut self, ctx: &egui::Context) {
        let Some(f) = &mut self.film else { return }; let was = f.making(); f.messages(ctx); let now = f.making(); if was.is_some() && now.is_none() { self.say(t("The film is ready. You find it in “Films”.")); } if now.is_some() { ctx.request_repaint_after(std::time::Duration::from_millis(500)); }
    }
}
/// File, what was written before, what is known now, the file itself.
type Done = (PathBuf, Old, Info, Option<super::work::File>);
fn write(l: Vec<(PathBuf, Old)>, known: HashMap<PathBuf, Info>, inside: bool, store: &crate::store::Store, land: &str) -> (Vec<Done>, Vec<String>) {
    let (mut done, mut bad) = (vec![], vec![]);
    for (p, (city, short, spot)) in l {
        let mut i = known.get(&p).cloned().unwrap_or_else(|| meta::read(&p)); let old = (i.city.clone(), i.land.clone(), i.spot); let land = if land.is_empty() && !short.is_empty() { place::country(&short) } else { land.to_string() };
        match meta::write_place(&p, &city, &short, &land, spot, inside) { Ok(()) => { (i.city, i.land, i.spot) = (city, short, spot); let f = super::work::File::read(&p); if let Some(f) = &f { store.put_info(&f.key(), &i); } done.push((p, old, i, f)); } Err(e) => bad.push(format!("{}: {e}", p.file_name().unwrap_or_default().to_string_lossy())) }
    }
    (done, bad)
}
