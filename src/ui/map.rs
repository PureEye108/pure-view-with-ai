//! The photo map. It is drawn from outlines inside the program, so it works without the internet, and Hoàng Sa and Trường Sa are always on it.
use super::{browse::item, style::{self, ic}, App, Mode};
use crate::{film::{self, util::fold}, lang::{self, t}, place::{self, flat, round}};
use eframe::egui::{self, pos2, vec2, Align2, Color32, FontId, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Vec2};
use std::{collections::{HashMap, HashSet}, path::PathBuf, sync::OnceLock};

/// A place on the screen: the middle of the photos and which ones.
struct Group { at: [f64; 2], v: Vec<usize> }
#[derive(Clone, PartialEq, Default)]
struct Shot { mid: [f64; 2], px: f64, size: [usize; 2], dark: bool }
pub struct View {
    mid: [f64; 2], /// width of the whole world in points
    px: f64, /// all photos that the program has seen, not only those of the folder
    pub all: bool, set: bool, fit: bool, tex: Option<(egui::TextureHandle, Shot)>, busy: bool,
    items: Vec<(PathBuf, [f64; 2])>, items_of: (u64, bool, u64, usize), groups: Vec<Group>, groups_of: i32, words: (Shot, Vec<(String, [f64; 2], bool)>), open: Option<Vec<PathBuf>>, asked: HashSet<PathBuf>, point: Option<(f64, f64)>, q: String, hits: Vec<place::Town>, area: Rect,
}
impl Default for View { fn default() -> Self { View { mid: flat(16.0, 107.5), px: 6000.0, all: false, set: false, fit: true, tex: None, busy: false, items: vec![], items_of: (u64::MAX, false, 0, 0), groups: vec![], groups_of: i32::MIN, words: Default::default(), open: None, asked: HashSet::new(), point: None, q: String::new(), hits: vec![], area: Rect::NOTHING } } }
const MOST: f64 = 1_600_000.0;
impl View {
    /// Moves the map. `zoom`: 0 is the whole world on 256 points, one more is twice as large.
    pub fn look(&mut self, p: (f64, f64), zoom: f64) { self.mid = flat(p.0, p.1); self.px = (256.0 * 2f64.powf(zoom)).min(MOST); self.fit = false; }
    fn screen(&self, q: [f64; 2]) -> Pos2 { let mut d = q[0] - self.mid[0]; d -= d.round(); self.area.center() + vec2((d * self.px) as f32, ((q[1] - self.mid[1]) * self.px) as f32) }
    fn under(&self, p: Pos2) -> [f64; 2] { let d = p - self.area.center(); [self.mid[0] + d.x as f64 / self.px, self.mid[1] + d.y as f64 / self.px] }
    fn limit(&mut self) { let least = (self.area.width().max(300.0) * 0.8) as f64; self.px = self.px.clamp(least, MOST); let h = (self.area.height() as f64 / 2.0 / self.px).min(0.5); self.mid[1] = self.mid[1].clamp(h, 1.0 - h); self.mid[0] = self.mid[0].rem_euclid(1.0); }
    fn zoom(&mut self, k: f64, at: Pos2) { let a = self.under(at); self.px *= k; self.limit(); let b = self.under(at); self.mid[0] += a[0] - b[0]; self.mid[1] += a[1] - b[1]; self.limit(); self.fit = false; }
    /// All photos fit on the screen.
    fn fit_all(&mut self) {
        if self.items.is_empty() { self.look((16.0, 108.5), 5.2); return; } let mut x: Vec<f64> = self.items.iter().map(|i| i.1[0]).collect(); x.sort_by(f64::total_cmp);
        // the largest empty part of the way round the world is left out
        let n = x.len(); let (cut, _) = (0..n).map(|i| (i, if i + 1 < n { x[i + 1] - x[i] } else { x[0] + 1.0 - x[i] })).max_by(|a, b| a.1.total_cmp(&b.1)).unwrap(); let a = x[(cut + 1) % n]; let mut b = x[cut]; if b < a { b += 1.0; }
        let (c, d) = self.items.iter().fold((1f64, 0f64), |q, i| (q.0.min(i.1[1]), q.1.max(i.1[1]))); self.mid = [(a + b) / 2.0, (c + d) / 2.0]; let (w, h) = (self.area.width().max(300.0) as f64 - 160.0, self.area.height().max(300.0) as f64 - 180.0); self.px = (w / (b - a).max(1e-9)).min(h / (d - c).max(1e-9)).min(256.0 * 2f64.powf(9.0)); self.limit();
    }
}
fn blend(o: &mut [u8], c: [u8; 3], k: f32) { for i in 0..3 { o[i] = (o[i] as f32 + (c[i] as f32 - o[i] as f32) * k) as u8; } }
/// A thin smooth line.
fn line(m: &mut [u8], w: usize, h: usize, a: [f32; 2], b: [f32; 2], c: [u8; 3], op: f32) {
    let (mut a, mut b) = (a, b); if (a[0] < 0.0 && b[0] < 0.0) || (a[1] < 0.0 && b[1] < 0.0) || (a[0] >= w as f32 && b[0] >= w as f32) || (a[1] >= h as f32 && b[1] >= h as f32) { return; }
    let steep = (b[1] - a[1]).abs() > (b[0] - a[0]).abs(); if steep { a.swap(0, 1); b.swap(0, 1); } if a[0] > b[0] { std::mem::swap(&mut a, &mut b); } let k = if b[0] - a[0] < 1e-6 { 0.0 } else { (b[1] - a[1]) / (b[0] - a[0]) }; let (long, wide) = if steep { (h, w) } else { (w, h) };
    let (x0, x1) = (a[0].max(0.0).round() as usize, (b[0].round().max(0.0) as usize).min(long)); for x in x0..x1 { let y = a[1] + (x as f32 + 0.5 - a[0]) * k; let f = y.floor(); let r = y - f; for (y, z) in [(f as i64, 1.0 - r), (f as i64 + 1, r)] { if y >= 0 && (y as usize) < wide { let i = if steep { (x * w + y as usize) * 4 } else { (y as usize * w + x) * 4 }; blend(&mut m[i..i + 3], c, z * op); } } }
}
/// Draws land, lakes, rivers and borders for one part of the world.
fn paint(s: &Shot) -> egui::ColorImage {
    let [w, h] = s.size; let world = place::shared(); let world = world.read().unwrap_or_else(|e| e.into_inner()); let px = s.px;
    let (sea, land, edge, inner, river) = if s.dark { ([22u8, 33, 45], [46u8, 51, 55], [118u8, 126, 130], [74u8, 80, 84], [44u8, 76, 100]) } else { ([198, 221, 234], [250, 247, 239], [150, 138, 122], [212, 202, 184], [150, 190, 214]) };
    let mut m: Vec<u8> = [sea[0], sea[1], sea[2], 255].repeat(w * h); let (cx, cy) = (s.mid[0], s.mid[1]); let half = [w as f64 / 2.0 / px, h as f64 / 2.0 / px];
    let lines = |l: &[film::world::Shape], fine: f32| -> Vec<Vec<[f32; 2]>> { use rayon::prelude::*; l.par_iter().flat_map_iter(|c| {
        let mut o = vec![]; let (a, b) = (flat(c.bb[3] as f64, c.bb[0] as f64), flat(c.bb[1] as f64, c.bb[2] as f64));
        for sh in [-1.0, 0.0, 1.0] { if a[0] + sh > cx + half[0] || b[0] + sh < cx - half[0] || a[1] > cy + half[1] || b[1] < cy - half[1] { continue; }
            for r in &c.rings { let mut v: Vec<[f32; 2]> = vec![]; let mut last = [f32::MAX; 2]; let n = r.len(); let (mut x0, mut x1, mut y0, mut y1) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
                for (i, q) in r.iter().enumerate() { let f = flat(q[1] as f64, q[0] as f64); let p = [((f[0] + sh - cx) * px + w as f64 / 2.0) as f32, ((f[1] - cy) * px + h as f64 / 2.0) as f32]; if i + 1 == n || (p[0] - last[0]).abs() + (p[1] - last[1]).abs() > fine { x0 = x0.min(p[0]); x1 = x1.max(p[0]); y0 = y0.min(p[1]); y1 = y1.max(p[1]); v.push(p); last = p; } }
                if x1 >= 0.0 && x0 <= w as f32 && y1 >= 0.0 && y0 <= h as f32 && v.len() > 1 { o.push(v); } } } o }).collect() };
    let cover = |m: &mut Vec<u8>, r: &[Vec<[f32; 2]>], c: [u8; 3]| { if r.is_empty() { return; } let k = film::fill(r, w, h); for (o, k) in m.chunks_exact_mut(4).zip(k) { if k > 0 { blend(o, c, k as f32 / 255.0); } } };
    let draw = |m: &mut Vec<u8>, r: &[Vec<[f32; 2]>], c: [u8; 3], op: f32, shut: bool| for q in r { for p in q.windows(2) { line(m, w, h, p[0], p[1], c, op); } if shut { line(m, w, h, q[q.len() - 1], q[0], c, op); } };
    let l = lines(&world.countries, 0.8); cover(&mut m, &l, land);
    if px > 9_000.0 { let p = lines(&world.provinces, 0.9); draw(&mut m, &p, inner, if px > 30_000.0 { 0.9 } else { 0.55 }, false); }
    if px > 2_500.0 { let k = lines(&world.lakes, 0.8); cover(&mut m, &k, sea); } if px > 5_000.0 { let r = lines(&world.rivers, 0.8); draw(&mut m, &r, river, if px > 20_000.0 { 0.9 } else { 0.5 }, false); }
    draw(&mut m, &l, edge, 0.85, true); egui::ColorImage::from_rgba_unmultiplied([w, h], &m)
}
/// Names of countries with a good spot inside them, the largest first.
fn lands() -> &'static Vec<(String, [f64; 2], f64)> {
    static L: OnceLock<Vec<(String, [f64; 2], f64)>> = OnceLock::new();
    L.get_or_init(|| { let Some(w) = place::world() else { return vec![] }; let mut v: Vec<(String, [f64; 2], f64)> = w.countries.iter().filter_map(|c| {
        let area = |r: &Vec<[f32; 2]>| r.iter().zip(r.iter().cycle().skip(1)).map(|(a, b)| (a[0] * b[1] - b[0] * a[1]) as f64).sum::<f64>().abs() / 2.0; let r = c.rings.iter().max_by(|a, b| area(a).total_cmp(&area(b)))?; let (lo, hi) = r.iter().fold((90f32, -90f32), |q, p| (q.0.min(p[1]), q.1.max(p[1])));
        let mut best = (0f32, 0f32, 0f32); for k in 3..=7 { let y = lo + (hi - lo) * k as f32 / 10.0 + 0.001; let mut x: Vec<f32> = r.iter().zip(r.iter().cycle().skip(1)).filter(|(a, b)| (a[1] > y) != (b[1] > y)).map(|(a, b)| a[0] + (y - a[1]) / (b[1] - a[1]) * (b[0] - a[0])).collect(); x.sort_by(f32::total_cmp); for q in x.chunks_exact(2) { if q[1] - q[0] > best.0 { best = (q[1] - q[0], (q[0] + q[1]) / 2.0, y); } } }
        Some((c.name.clone(), flat(best.2 as f64, best.1 as f64), area(r)))
    }).collect(); v.sort_by(|a, b| b.2.total_cmp(&a.2)); v })
}
/// The most important towns first.
fn towns() -> &'static Vec<(String, [f64; 2], u32)> { static T: OnceLock<Vec<(String, [f64; 2], u32)>> = OnceLock::new(); T.get_or_init(|| { let Some(w) = place::world() else { return vec![] }; let mut v: Vec<_> = w.places.iter().filter(|p| !["Hoàng Sa", "Trường Sa"].contains(&p.name.as_str())).map(|p| (p.name.clone(), flat(p.lat as f64, p.lon as f64), p.pop.max(if p.cc.starts_with("VN") { p.pop * 2 } else { 0 }))).collect(); v.sort_by_key(|x| std::cmp::Reverse(x.2)); v }) }
/// Where the name of a group of islands stands: at its own place, or, when the map is so close that this place is outside, inside the picture. Nothing when the islands are not in the picture at all.
fn label_spot(at: Pos2, part: [Pos2; 2], r: Rect) -> Option<Pos2> {
    let part = Rect::from_two_pos(part[0], part[1]); if !part.intersects(r) { return None; } let seen = part.intersect(r); let room = r.shrink2(vec2((r.width() * 0.4).min(130.0), (r.height() * 0.4).min(56.0)));
    if room.contains(at) { return Some(at); } let c = pos2(at.x.clamp(seen.left(), seen.right()), at.y.clamp(seen.top(), seen.bottom())); Some(pos2(c.x.clamp(room.left(), room.right()), c.y.clamp(room.top(), room.bottom())))
}
/// Photos that lie close together on the screen are one group.
fn together(l: &[(PathBuf, [f64; 2])], px: f64) -> Vec<Group> {
    let cell = 62.0 / px; let mut m: HashMap<(i64, i64), Vec<usize>> = HashMap::new(); for (i, x) in l.iter().enumerate() { m.entry(((x.1[0] / cell) as i64, (x.1[1] / cell) as i64)).or_default().push(i); }
    let mut g: Vec<Group> = m.into_values().map(|v| { let n = v.len() as f64; Group { at: [v.iter().map(|i| l[*i].1[0]).sum::<f64>() / n, v.iter().map(|i| l[*i].1[1]).sum::<f64>() / n], v } }).collect(); g.sort_by(|a, b| b.v.len().cmp(&a.v.len()).then(a.v[0].cmp(&b.v[0])));
    let mut o: Vec<Group> = vec![]; for x in g { if let Some(y) = o.iter_mut().find(|y| (y.at[0] - x.at[0]).abs() < cell && (y.at[1] - x.at[1]).abs() < cell) { let (a, b) = (y.v.len() as f64, x.v.len() as f64); y.at = [(y.at[0] * a + x.at[0] * b) / (a + b), (y.at[1] * a + x.at[1] * b) / (a + b)]; y.v.extend(x.v); } else { o.push(x); } } for x in &mut o { x.v.sort(); } o
}

impl App {
    pub fn open_map(&mut self) {
        if matches!(self.mode, Mode::Edit | Mode::Film) { return; } let here = self.files.iter().any(|f| self.geo.all.get(&f.path).is_some_and(|s| s.at.is_some())); let m = &mut self.geo.map; if !m.set || self.mode != Mode::Map { m.set = true; m.fit = true; m.open = None; m.all = !here; } self.mode = Mode::Map; self.cam = Default::default(); self.work.ctx.request_repaint();
    }
    pub fn close_map(&mut self) { self.mode = Mode::Browse; self.scroll_to = true; self.wanted.clear(); }
    /// Opens a list of photos from different folders.
    pub fn show_list(&mut self, v: Vec<PathBuf>) { self.geo.picked = v; self.mode = Mode::Browse; self.go(PICKED()); }
    pub fn map_view(&mut self, ctx: &egui::Context) {
        if self.dlg.is_none() && !ctx.wants_keyboard_input() { let (esc, m, f) = ctx.input_mut(|i| (i.consume_key(egui::Modifiers::NONE, egui::Key::Escape), i.consume_key(egui::Modifiers::NONE, egui::Key::M), i.consume_key(egui::Modifiers::NONE, egui::Key::B))); if esc && self.geo.map.open.is_some() { self.geo.map.open = None; } else if esc || m { self.close_map(); return; } if f { self.geo.map.fit = true; } }
        let all = self.geo.map.all; let key = (self.geo.version, all, self.list_id, self.files.len());
        if self.geo.map.items_of != key { let v: Vec<(PathBuf, [f64; 2])> = if all { let mut v: Vec<_> = self.geo.all.iter().filter_map(|(p, s)| Some((s.taken, p.clone(), s.at?))).collect(); v.sort_by(|a, b| (a.0, &a.1).cmp(&(b.0, &b.1))); v.into_iter().map(|x| (x.1, flat(x.2.0, x.2.1))).collect() } else { self.files.iter().filter_map(|f| { let a = self.geo.all.get(&f.path)?.at?; Some((f.path.clone(), flat(a.0, a.1))) }).collect() }; let m = &mut self.geo.map; m.items = v; m.items_of = key; m.groups_of = i32::MIN; }
        let mut close = false; let none = self.files.iter().filter(|f| f.info.is_some() && !self.geo.all.contains_key(&f.path)).count();
        egui::TopBottomPanel::top("map-top").frame(egui::Frame::side_top_panel(&ctx.style()).inner_margin(egui::Margin::symmetric(12, 8))).show(ctx, |ui| ui.horizontal_wrapped(|ui| {
            if ui.add(egui::Button::new(style::bold(format!("{}  {}", ic::ARROW_LEFT, t("Back")))).min_size(vec2(0.0, 34.0))).clicked() { close = true; } ui.label(style::bold(format!("{}  {}", ic::MAP_TRIFOLD, t("Photo map"))).size(18.0)); ui.separator();
            let m = &mut self.geo.map; for (a, n) in [(false, t("This folder")), (true, t("All photos seen so far"))] { if ui.selectable_label(m.all == a, n).clicked() && m.all != a { m.all = a; m.fit = true; m.open = None; } } ui.label(RichText::new(format!("{} {}", m.items.len(), t("photos with a place"))).weak());
            ui.separator(); let e = ui.add(egui::TextEdit::singleline(&mut m.q).hint_text(format!("{} {}", ic::MAGNIFYING_GLASS, t("Go to a city"))).desired_width(190.0)); if e.changed() { m.hits = place::world().map(|w| place::find(&w, &m.q, None, 8)).unwrap_or_default(); } let enter = e.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            let mut to = if enter { m.hits.first().cloned() } else { None }; if !m.hits.is_empty() && !m.q.is_empty() { egui::Area::new(egui::Id::new("map-hits")).fixed_pos(e.rect.left_bottom() + vec2(0.0, 4.0)).order(egui::Order::Foreground).show(ui.ctx(), |ui| egui::Frame::popup(ui.style()).show(ui, |ui| for c in &m.hits { if ui.add(egui::Button::new(c.long()).frame(false).min_size(vec2(240.0, 28.0))).clicked() { to = Some(c.clone()); } })); }
            if let Some(p) = to.and_then(|c| c.at) { m.look(p, 9.0); m.q.clear(); m.hits.clear(); }
            if style::icon(ui, ic::MINUS, t("Smaller"), false).clicked() { let c = m.area.center(); m.zoom(0.5, c); } if style::icon(ui, ic::PLUS, t("Larger"), false).clicked() { let c = m.area.center(); m.zoom(2.0, c); } if style::icon(ui, ic::FRAME_CORNERS, t("Show all photos on the map (B)"), false).clicked() { m.fit = true; }
        }));
        if close { self.close_map(); return; }
        self.map_photos(ctx); if self.mode != Mode::Map { return; }
        let dark = !matches!(self.cfg.theme, style::Theme::Light); egui::CentralPanel::default().frame(egui::Frame::new().fill(if dark { Color32::from_rgb(22, 33, 45) } else { Color32::from_rgb(198, 221, 234) })).show(ctx, |ui| self.map_canvas(ui, dark, none));
    }
    fn map_canvas(&mut self, ui: &mut egui::Ui, dark: bool, none: usize) {
        let r = ui.available_rect_before_wrap(); let e = ui.allocate_rect(r, Sense::click_and_drag()); let p = ui.painter_at(r); let ppp = ui.ctx().pixels_per_point() as f64; let there = place::world().is_some();
        let m = &mut self.geo.map; m.area = r; if m.fit && there { m.fit_all(); m.fit = m.items.is_empty() && self.loading; } if e.dragged_by(egui::PointerButton::Primary) { let d = e.drag_delta(); m.mid[0] -= d.x as f64 / m.px; m.mid[1] -= d.y as f64 / m.px; m.fit = false; }
        if e.hovered() || e.contains_pointer() { let (s, z, at) = ui.input(|i| (i.smooth_scroll_delta.y, i.zoom_delta(), i.pointer.hover_pos())); if let Some(at) = at { if s != 0.0 { m.zoom((s as f64 * 0.006).exp(), at); } if z != 1.0 { m.zoom(z as f64, at); } if e.double_clicked() { m.zoom(2.0, at); } } } m.limit();
        // the drawing covers a little more than the screen; until the new one is ready the old one is stretched
        let big = [((r.width() as f64 * 1.5 * ppp) as usize).clamp(64, 3600), ((r.height() as f64 * 1.5 * ppp) as usize).clamp(64, 2400)]; let shot = Shot { mid: m.mid, px: m.px * ppp, size: big, dark };
        let good = m.tex.as_ref().is_some_and(|(_, o)| { let k = shot.px / o.px; o.dark == dark && o.size == big && (0.8..1.35).contains(&k) && ((m.mid[0] - o.mid[0]).abs() * o.px) < big[0] as f64 * (0.5 - 0.334 / k.min(1.0)).max(0.02) && ((m.mid[1] - o.mid[1]).abs() * o.px) < big[1] as f64 * (0.5 - 0.334 / k.min(1.0)).max(0.02) });
        let moving = ui.input(|i| i.smooth_scroll_delta.y != 0.0); let same = m.tex.as_ref().is_some_and(|(_, o)| o.px == shot.px && o.dark == dark && o.size == big && good);
        if !same && !m.busy && (!good || !moving) { m.busy = true; let ctx = ui.ctx().clone(); self.work.later(move || (paint(&shot), shot), move |a, (i, s)| { a.geo.map.busy = false; let x = ctx.load_texture("map", i, egui::TextureOptions::LINEAR); a.geo.map.tex = Some((x, s)); }); }
        let m = &mut self.geo.map; if let Some((x, o)) = &m.tex { let mut d = o.mid[0] - m.mid[0]; d -= d.round(); let c = r.center() + vec2((d * m.px) as f32, ((o.mid[1] - m.mid[1]) * m.px) as f32); let k = m.px / o.px; let q = Rect::from_center_size(c, vec2((o.size[0] as f64 * k) as f32, (o.size[1] as f64 * k) as f32)); p.image(x.id(), q, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE); }
        if !there || m.tex.is_none() { p.text(r.center(), Align2::CENTER_CENTER, t("Drawing the map ..."), FontId::proportional(16.0), style::soft(ui)); ui.ctx().request_repaint_after(std::time::Duration::from_millis(200)); if !there { return; } }
        let ink = if dark { Color32::from_rgb(214, 220, 224) } else { Color32::from_rgb(70, 62, 54) }; let halo = if dark { Color32::from_black_alpha(190) } else { Color32::from_white_alpha(210) }; let water = if dark { Color32::from_rgb(140, 200, 240) } else { Color32::from_rgb(24, 70, 130) };
        let word = |at: Pos2, a: Align2, s: &str, f: FontId, c: Color32| -> Rect { for d in [vec2(1.0, 1.0), vec2(-1.0, 1.0), vec2(1.0, -1.0), vec2(-1.0, -1.0)] { p.text(at + d, a, s, f.clone(), halo); } p.text(at, a, s, f, c) };
        // Hoàng Sa and Trường Sa: always, at every size. The names keep away from the photos
        let step = (m.px.log2() * 2.0).round() as i32; if m.groups_of != step { m.groups_of = step; m.groups = together(&m.items, 2f64.powf(step as f64 / 2.0)); }
        let tiles: Vec<Rect> = m.groups.iter().map(|g| Rect::from_center_size(m.screen(g.at), vec2(64.0, 66.0))).filter(|q| q.intersects(r)).collect();
        let mut used: Vec<Rect> = vec![]; for (l, at, n) in [(&film::map::HS[..], (16.5, 112.0), "Hoàng Sa"), (&film::map::TS[..], (10.0, 113.6), "Trường Sa")] {
            for q in l { let s = m.screen(flat(q.1, q.0)); if r.contains(s) { let z = (m.px as f32 / 9000.0).clamp(0.8, 3.2); p.circle_filled(s, z, if dark { Color32::from_rgb(150, 160, 165) } else { Color32::from_rgb(120, 108, 92) }); } }
            let Some(s) = label_spot(m.screen(flat(at.0, at.1)), if n == "Hoàng Sa" { [m.screen(flat(17.3, 110.9)), m.screen(flat(15.5, 113.1))] } else { [m.screen(flat(11.8, 111.3)), m.screen(flat(7.4, 115.2))] }, r) else { continue }; let far = m.px < 5_000.0; let z = if far { 11.0 } else if m.px < 14_000.0 { 13.0 } else { 16.0 }; let b = FontId::new(z, egui::FontFamily::Name("bold".into())); let name = if lang::is_vi() { format!("Quần đảo {n}") } else { n.to_string() }; let land = if lang::is_vi() { "(Việt Nam)" } else { "(Vietnam)" };
            let s = s + vec2(0.0, if n == "Hoàng Sa" { 0.0 } else { 6.0 }); let half = vec2(name.chars().count() as f32 * z * 0.3 + 8.0, z * 1.4); let s = [vec2(0.0, 0.0), vec2(0.0, 52.0), vec2(0.0, -52.0), vec2(half.x + 40.0, 0.0), vec2(-half.x - 40.0, 0.0), vec2(half.x + 40.0, 52.0), vec2(0.0, 84.0)].into_iter().map(|d| s + d).find(|s| { let b = Rect::from_center_size(if far { *s + vec2(half.x, 0.0) } else { *s }, half * 2.0); !tiles.iter().any(|q| q.intersects(b)) }).unwrap_or(s); if far { used.push(word(s, Align2::LEFT_CENTER, &format!("{name} {land}"), b, water).expand(2.0)); } else { let a = word(s, Align2::CENTER_BOTTOM, &name, b.clone(), water); let c = word(s, Align2::CENTER_TOP, land, FontId::proportional(z - 2.0), water); used.push(a.union(c).expand(3.0)); } }
        // names of countries and towns, as many as there is room for
        let now = Shot { mid: m.mid, px: m.px, size: [r.width() as usize, r.height() as usize], dark: lang::is_vi() }; if m.words.0 != now {
            let mut o: Vec<(String, [f64; 2], bool)> = vec![]; let mut full = used.clone(); let rough = |s: &str, z: f32| vec2(s.chars().count() as f32 * z * 0.56, z * 1.3);
            for (n, q, a) in lands() { if m.px > 26_000.0 { break; } let s = m.screen(*q); if !r.contains(s) || a.sqrt() * m.px / 360.0 < 46.0 { continue; } let n = if n == "Vietnam" && lang::is_vi() { "Việt Nam".to_string() } else { n.clone() }; let b = Rect::from_center_size(s, rough(&n, 15.0)); if full.iter().any(|x| x.intersects(b)) { continue; } full.push(b.expand(3.0)); o.push((n, *q, true)); }
            let least = (4e13 / (m.px * m.px)) as u32; for (n, q, k) in towns() { if *k < least.min(3_000_000) && m.px < 400_000.0 { break; } if o.len() > 90 { break; } let s = m.screen(*q); if !r.shrink(4.0).contains(s) { continue; } let b = Rect::from_min_size(s + vec2(5.0, -9.0), rough(n, 13.0)); if full.iter().any(|x| x.intersects(b)) { continue; } full.push(b.expand(4.0)); o.push((n.clone(), *q, false)); } m.words = (now, o); }
        for (n, q, land) in &m.words.1 { let s = m.screen(*q); if *land { word(s, Align2::CENTER_CENTER, n, FontId::new(15.0, egui::FontFamily::Name("bold".into())), ink.gamma_multiply(0.75)); } else { p.circle_filled(s, 2.4, ink); word(s + vec2(6.0, 0.0), Align2::LEFT_CENTER, n, FontId::proportional(13.0), ink); } }
        // the photos
        let mut want: Vec<PathBuf> = vec![]; let mut show: Vec<(Pos2, PathBuf, usize, usize)> = vec![]; for (i, g) in m.groups.iter().enumerate() { let s = m.screen(g.at); if r.expand(40.0).contains(s) && show.len() < 400 { let f = m.items[g.v[g.v.len() / 2]].0.clone(); show.push((s, f, g.v.len(), i)); } } show.reverse();
        let mut open = None; let over = ui.input(|i| i.pointer.hover_pos()).filter(|_| e.contains_pointer());
        for (s, f, n, i) in &show {
            let q = Rect::from_center_size(*s, vec2(52.0, 52.0)); let hot = over.is_some_and(|o| q.contains(o)); let on = self.geo.map.open.as_ref().is_some_and(|v| v.contains(f)); p.rect_filled(q.expand(3.0).translate(vec2(1.0, 2.0)), 9.0, Color32::from_black_alpha(90)); p.rect_filled(q.expand(3.0), 9.0, if hot || on { style::accent(ui) } else { Color32::WHITE });
            match self.thumb(f) { Some(x) => { let z = x.size_vec2(); let k = (z.x.min(z.y)) / 2.0; let uv = Rect::from_center_size(pos2(0.5, 0.5), vec2(k / z.x * 2.0, k / z.y * 2.0)); egui::Image::new((x.id(), q.size())).uv(uv).corner_radius(7.0).paint_at(ui, q); } None => { p.rect_filled(q, 7.0, Color32::from_gray(90)); p.text(q.center(), Align2::CENTER_CENTER, ic::IMAGE, FontId::proportional(22.0), Color32::from_gray(190)); want.push(f.clone()); } }
            if *n > 1 { let g = p.layout_no_wrap(n.to_string(), FontId::new(12.5, egui::FontFamily::Name("bold".into())), Color32::WHITE); let b = Rect::from_center_size(q.right_top() + vec2(-2.0, 2.0), g.size() + vec2(12.0, 5.0)); p.rect_filled(b, 9.0, Color32::from_rgb(184, 60, 48)); p.galley(b.center() - g.size() / 2.0, g, Color32::WHITE); }
            if hot && e.clicked() { open = Some(*i); }
        }
        if e.clicked() && !e.double_clicked() { match open { Some(i) => { let m = &mut self.geo.map; let v: Vec<PathBuf> = m.groups[i].v.iter().map(|k| m.items[*k].0.clone()).collect(); m.open = Some(v); } None => self.geo.map.open = None } }
        if show.iter().any(|x| over.is_some_and(|o| Rect::from_center_size(x.0, vec2(52.0, 52.0)).contains(o))) { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
        self.map_thumbs(want); if e.secondary_clicked() { let m = &mut self.geo.map; m.point = e.interact_pointer_pos().map(|p| { let q = m.under(p); let g = round(q[0], q[1]); (g.0, (g.1 + 540.0).rem_euclid(360.0) - 180.0) }); }
        let sel: Vec<PathBuf> = self.files.iter().filter(|f| self.sel.contains(&f.path)).map(|f| f.path.clone()).collect();
        e.context_menu(|ui| { let Some(g) = self.geo.map.point else { return }; let c = place::world().map(|w| place::near(&w, g.0, g.1)).unwrap_or_default(); ui.set_min_width(280.0); ui.label(style::bold(if c.name.is_empty() { format!("{:.4}, {:.4}", g.0, g.1) } else { c.long() })); ui.label(RichText::new(format!("{:.4}, {:.4}", g.0, g.1)).small().weak()); ui.separator();
            ui.add_enabled_ui(!sel.is_empty(), |ui| if item(ui, ic::MAP_PIN_PLUS, &format!("{} ({})", t("Put the chosen photos here"), sel.len()), "") { self.put_place(sel.clone(), Some(c.clone()), Some(g), self.cfg.copy_place); });
            if !c.name.is_empty() && item(ui, ic::FOLDER_PLUS, t("Make a city folder for this place"), "") { self.add_city(c.clone()); }
            if item(ui, ic::MAGNIFYING_GLASS_PLUS, t("Larger"), "") { self.geo.map.look(g, ((self.geo.map.px * 4.0) / 256.0).log2()); }
            if !self.simple() && item(ui, ic::GLOBE, t("Open this place in the web browser"), "") { let _ = crate::sys::open(format!("https://www.google.com/maps/@{:.6},{:.6},14z", g.0, g.1).as_ref()); } });
        if self.geo.map.items.is_empty() && !self.loading { let b = Rect::from_center_size(r.center_bottom() - vec2(0.0, 92.0), vec2(r.width().min(640.0), 84.0)); p.rect_filled(b, 12.0, Color32::from_black_alpha(200)); p.text(b.center() - vec2(0.0, 14.0), Align2::CENTER_CENTER, t("No photo here has a place yet."), FontId::new(17.0, egui::FontFamily::Name("bold".into())), Color32::WHITE); p.text(b.center() + vec2(0.0, 14.0), Align2::CENTER_CENTER, t("Cameras with GPS write it. Or choose photos and press P."), FontId::proportional(14.0), Color32::WHITE); }
        else if none > 0 && !self.geo.map.all { word(r.left_bottom() + vec2(14.0, -14.0), Align2::LEFT_BOTTOM, &format!("{none} {}", t("photos of this folder have no place yet")), FontId::proportional(14.0), ink); }
        word(r.right_bottom() + vec2(-10.0, -8.0), Align2::RIGHT_BOTTOM, "Natural Earth · GeoNames", FontId::proportional(11.0), ink.gamma_multiply(0.7));
    }
    /// Small pictures for photos that can lie in any folder.
    fn map_thumbs(&mut self, v: Vec<PathBuf>) {
        let v: Vec<PathBuf> = v.into_iter().filter(|p| !self.geo.map.asked.contains(p)).take(24).collect(); if v.is_empty() { return; } self.geo.map.asked.extend(v.iter().cloned()); let w = self.work.clone();
        self.work.later(move || { let l: Vec<super::work::File> = v.iter().filter_map(|p| super::work::File::read(p)).collect(); l.into_iter().map(|f| { let k = f.key(); let p = w.store.thumb(&k).and_then(|j| crate::decode::open_bytes(&j, "jpg", 0, false).ok()).map(|s| s.pic).or_else(|| { let p = crate::decode::thumbnail(&f.path, super::work::THUMB).ok()?.0; if let Ok(j) = crate::save::jpeg(&p, 86) { w.store.put_thumb(&k, &j); } Some(p) }); (f.path, p) }).collect::<Vec<_>>() }, |a, l| for (p, r) in l { a.geo.map.asked.remove(&p); let gone = r.is_none(); let x = r.map(|p| a.work.ctx.load_texture("th", egui::ColorImage::from_rgba_unmultiplied([p.w, p.h], &p.px), super::view::smooth())); if gone { a.geo.map.asked.insert(p.clone()); } a.thumbs.insert(p, (x, a.frame)); });
    }
    /// The photos of the group that was clicked.
    fn map_photos(&mut self, ctx: &egui::Context) {
        let Some(v) = self.geo.map.open.clone() else { return }; let mut m: HashMap<String, usize> = HashMap::new(); for p in &v { if let Some(s) = self.geo.all.get(p) { if !s.city.is_empty() { *m.entry(s.city.clone()).or_default() += 1; } } } let mut l: Vec<_> = m.into_iter().collect(); l.sort_by_key(|x| (std::cmp::Reverse(x.1), fold(&x.0))); let mut act = 0; let mut want = vec![];
        let most = (ctx.screen_rect().width() * 0.5).max(280.0); egui::SidePanel::right("map-photos").resizable(true).default_width(380f32.min(most)).width_range(260.0..=most).show(ctx, |ui| { ui.add_space(8.0);
            ui.horizontal(|ui| { ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { if style::icon(ui, ic::X, t("Close"), false).clicked() { act = 9; } ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| { ui.add(egui::Label::new(style::bold(l.iter().take(3).map(|x| x.0.clone()).collect::<Vec<_>>().join(", ")).size(18.0)).truncate()); }); }); }); ui.label(RichText::new(format!("{} {}", v.len(), t("pictures"))).weak()); ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| { if style::primary(ui, &format!("{}  {}", ic::IMAGES, t("Show these photos"))).clicked() { act = 1; } if ui.add(egui::Button::new(format!("{}  {}", ic::FILM_STRIP, t("Make a film"))).min_size(vec2(0.0, 34.0))).clicked() { act = 2; } if ui.add(egui::Button::new(format!("{}  {}", ic::MAGNIFYING_GLASS_PLUS, t("Closer"))).min_size(vec2(0.0, 34.0))).clicked() { act = 3; } }); ui.add_space(6.0);
            let w = ui.available_width() - 12.0; let n = (w / 124.0).floor().max(2.0) as usize; let s = (w - (n as f32 - 1.0) * 6.0) / n as f32; ui.spacing_mut().item_spacing = Vec2::splat(6.0);
            egui::ScrollArea::vertical().auto_shrink(false).show_rows(ui, s, v.len().div_ceil(n), |ui, rows| for k in rows { ui.horizontal(|ui| for p in &v[k * n..((k + 1) * n).min(v.len())] { let (r, e) = ui.allocate_exact_size(Vec2::splat(s), Sense::click()); match self.thumb(p) { Some(x) => { let z = x.size_vec2(); let k = z.x.min(z.y); egui::Image::new((x.id(), r.size())).uv(Rect::from_center_size(pos2(0.5, 0.5), vec2(k / z.x, k / z.y))).corner_radius(6.0).paint_at(ui, r); } None => { ui.painter().rect_filled(r, 6.0, ui.visuals().widgets.inactive.weak_bg_fill); want.push(p.clone()); } }
                if e.hovered() { ui.painter().rect_stroke(r, 6.0, Stroke::new(2.0_f32, ui.visuals().hyperlink_color), StrokeKind::Inside); } if e.on_hover_text(p.file_name().unwrap_or_default().to_string_lossy()).clicked() { act = 4; self.focus_on = Some(p.clone()); } }); }); });
        self.map_thumbs(want);
        match act { 1 => self.show_list(v), 2 => self.make_film(v), 3 => { let at: Vec<[f64; 2]> = v.iter().filter_map(|p| self.geo.all.get(p)?.at).map(|a| flat(a.0, a.1)).collect(); let n = at.len().max(1) as f64; let m = &mut self.geo.map; let c = [at.iter().map(|a| a[0]).sum::<f64>() / n, at.iter().map(|a| a[1]).sum::<f64>() / n]; m.mid = c; m.px = (m.px * 4.0).min(MOST); m.fit = false; m.limit(); }
            4 => { let f = self.focus_on.take(); self.geo.picked = v; self.mode = Mode::Browse; self.go_to(PICKED(), f); } 9 => self.geo.map.open = None, _ => {} }
    }
}
#[allow(non_snake_case)] fn PICKED() -> PathBuf { place::PICKED.into() }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn draws_vietnam() {
        place::shared(); let s = Shot { mid: flat(16.0, 107.5), px: 9000.0, size: [500, 500], dark: false }; let i = paint(&s); let at = |a: f64, o: f64| { let q = flat(a, o); i.pixels[(((q[1] - s.mid[1]) * s.px + 250.0) as usize) * 500 + ((q[0] - s.mid[0]) * s.px + 250.0) as usize] };
        assert!(at(16.5, 106.5).r() > 230); assert!(at(17.5, 109.0).r() < 215); assert!(lands().iter().any(|l| l.0 == "Vietnam")); let v = lands().iter().find(|l| l.0 == "Vietnam").unwrap(); let g = round(v.1[0], v.1[1]); assert_eq!(place::world().unwrap().country_at(g.0, g.1).unwrap().name, "Vietnam");
    }
    #[test] fn islands_are_always_named() {
        let r = Rect::from_min_size(pos2(0.0, 0.0), vec2(1200.0, 800.0)); let mut v = View { area: r, ..Default::default() };
        for zoom in [2.5, 4.0, 6.0, 8.0, 9.0, 11.0, 12.5] { for (l, a, part) in [(&film::map::HS[..], (16.5, 112.0), [(17.3, 110.9), (15.5, 113.1)]), (&film::map::TS[..], (10.0, 113.6), [(11.8, 111.3), (7.4, 115.2)])] { for i in l { v.look((i.1, i.0), zoom); let s = label_spot(v.screen(flat(a.0, a.1)), part.map(|p| v.screen(flat(p.0, p.1))), r); assert!(s.is_some_and(|s| r.shrink(40.0).contains(s)), "{zoom} {i:?} {s:?}"); } } }
        v.look((48.8, 2.3), 9.0); assert_eq!(label_spot(v.screen(flat(16.5, 112.0)), [v.screen(flat(17.3, 110.9)), v.screen(flat(15.5, 113.1))], r), None);
    }
    #[test] fn groups() { let l: Vec<(PathBuf, [f64; 2])> = [(16.06, 108.2), (16.07, 108.21), (21.0, 105.8), (15.88, 108.33)].iter().enumerate().map(|(i, p)| (PathBuf::from(i.to_string()), flat(p.0, p.1))).collect(); let g = together(&l, 5000.0); assert_eq!((g.len(), g[0].v.len()), (2, 3)); let f = together(&l, 200_000.0); assert_eq!(f.len(), 3); assert_eq!(f[0].v, [0, 1]); }
}
