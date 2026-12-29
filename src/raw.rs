//! Camera RAW files through LibRaw: camera previews, shooting data and developing.
use std::ffi::c_void;

#[repr(C)]
pub struct CInfo {
    pub width: i32, pub height: i32, pub flip: i32, pub thumbs: i32, pub iso: i32, _unused: i32,
    pub shutter: f32, pub aperture: f32, pub focal: f32,
    pub time: i64,
    pub lat: f64, pub lon: f64,
    pub has_gps: i32,
    make: [u8; 64], model: [u8; 64], lens: [u8; 128],
}
#[repr(C)]
#[derive(Default, Clone, Copy)]
struct CThumb { width: i32, height: i32, jpeg: i32 }

extern "C" {
    fn ppv_open(data: *const u8, len: usize, err: *mut i32) -> *mut c_void;
    fn ppv_close(h: *mut c_void);
    fn ppv_info(h: *mut c_void, o: *mut CInfo);
    fn ppv_thumb_info(h: *mut c_void, i: i32, o: *mut CThumb);
    fn ppv_thumb(h: *mut c_void, i: i32, p: *mut *const u8, len: *mut usize, w: *mut i32, ht: *mut i32, kind: *mut i32) -> i32;
    fn ppv_develop(h: *mut c_void, half: i32, p: *mut *mut u8, w: *mut i32, ht: *mut i32) -> i32;
    fn ppv_free(p: *mut u8);
}

/// An opened RAW file. It borrows the file's bytes.
pub struct Raw<'a> { h: *mut c_void, _data: &'a [u8] }

pub enum Preview { Jpeg(Vec<u8>), Rgb(usize, usize, Vec<u8>) }

fn text(b: &[u8]) -> String {
    String::from_utf8_lossy(&b[..b.iter().position(|c| *c == 0).unwrap_or(b.len())]).trim().to_string()
}

impl CInfo {
    pub fn make(&self) -> String { text(&self.make) }
    pub fn model(&self) -> String { text(&self.model) }
    pub fn lens(&self) -> String { text(&self.lens) }
    /// EXIF orientation number for LibRaw's flip value.
    pub fn orientation(&self) -> u8 { match self.flip { 3 => 3, 5 => 8, 6 => 6, _ => 1 } }
}

impl<'a> Raw<'a> {
    pub fn open(data: &'a [u8]) -> Result<Raw<'a>, String> {
        let mut e = 0;
        // SAFETY: LibRaw reads `data` only while the handle lives, and the handle borrows it.
        let h = unsafe { ppv_open(data.as_ptr(), data.len(), &mut e) };
        if h.is_null() { Err(format!("not a RAW file this version knows (code {e})")) } else { Ok(Raw { h, _data: data }) }
    }
    pub fn info(&self) -> CInfo {
        // SAFETY: CInfo is plain data that ppv_info fills completely.
        unsafe { let mut i = std::mem::zeroed(); ppv_info(self.h, &mut i); i }
    }
    /// The camera's own preview: the smallest one at least `want` pixels long, otherwise the largest.
    pub fn preview(&self, want: u32) -> Result<Preview, String> {
        let n = self.info().thumbs;
        let mut list: Vec<(i32, i32)> = (0..n).map(|i| {
            let mut t = CThumb::default();
            // SAFETY: i is below the count LibRaw reported.
            unsafe { ppv_thumb_info(self.h, i, &mut t) };
            (if t.width > 0 { t.width.max(t.height) } else { 1500 }, i) // 0: size not known yet
        }).collect();
        list.sort();
        let start = list.iter().position(|t| t.0 >= want as i32).unwrap_or(list.len().saturating_sub(1));
        // the best fit first, then larger ones, then smaller ones
        let order = list[start.min(list.len())..].iter().chain(list[..start.min(list.len())].iter().rev()).map(|t| t.1);
        let mut err = -9;
        for i in order.chain(std::iter::once(-1)) {
            let (mut p, mut len, mut w, mut h, mut k) = (std::ptr::null(), 0usize, 0, 0, 0);
            // SAFETY: on success p points to len bytes owned by the handle; they are copied at once.
            err = unsafe { ppv_thumb(self.h, i, &mut p, &mut len, &mut w, &mut h, &mut k) };
            if err != 0 || p.is_null() || len == 0 { continue; }
            let v = unsafe { std::slice::from_raw_parts(p, len) }.to_vec();
            if k == 1 { return Ok(Preview::Jpeg(v)); }
            let (w, h) = (w.max(0) as usize, h.max(0) as usize);
            if w * h > 0 && v.len() >= w * h * 3 { return Ok(Preview::Rgb(w, h, v)); }
        }
        Err(format!("no preview inside (code {err})"))
    }
    /// Develops the sensor data. Returns width, height and RGB pixels, already turned upright.
    pub fn develop(&self, half: bool) -> Result<(usize, usize, Vec<u8>), String> {
        let (mut p, mut w, mut h) = (std::ptr::null_mut(), 0, 0);
        // SAFETY: on success p points to w*h*3 bytes that we copy and free.
        unsafe {
            let e = ppv_develop(self.h, half as i32, &mut p, &mut w, &mut h);
            if e != 0 { return Err(format!("this RAW compression cannot be developed (code {e})")); }
            let v = std::slice::from_raw_parts(p, w as usize * h as usize * 3).to_vec();
            ppv_free(p);
            Ok((w as usize, h as usize, v))
        }
    }
}
impl Drop for Raw<'_> { fn drop(&mut self) { unsafe { ppv_close(self.h) } } }

/// The second reader (rawler), for what LibRaw leaves out: DNG files packed as JPEG, JPEG XL or Deflate. Gives sRGB, not turned.
pub fn second(d: &[u8]) -> Result<(usize, usize, Vec<u8>), String> {
    use rawler::imgop::develop::RawDevelop; let go = || -> Result<(usize, usize, Vec<u8>), String> { let s = rawler::rawsource::RawSource::new_from_slice(d); let r = rawler::decode(&s, &Default::default()).map_err(|e| e.to_string())?; let i = RawDevelop::default().develop_intermediate(&r).map_err(|e| e.to_string())?.to_dynamic_image().ok_or("no picture")?.into_rgb8(); Ok((i.width() as usize, i.height() as usize, i.into_raw())) };
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(go)).unwrap_or_else(|_| Err("the second reader stopped".into()))
}

/// Small action cameras and drones write the bare numbers of the sensor without a word about them. The length of the file tells which camera it was.
/// Bytes, width, height, bits (10 and 12: packed, the low part first), where red is in the first square (0 to 3).
const BARE: &[(usize, usize, usize, u8, usize)] = &[(18_325_296, 4024, 3036, 12, 0) /* SJCAM SJ6 */, (17_496_000, 4320, 3240, 10, 0) /* Xiro Xplorer V */, (16_588_800, 3840, 2160, 16, 0) /* Paralenz */, (15_335_424, 4608, 3328, 8, 1) /* I'm Back 35 */];
pub fn bare(d: &[u8]) -> Option<(usize, usize, Vec<u8>)> {
    let &(_, w, h, bits, red) = BARE.iter().find(|b| b.0 == d.len())?;
    let v: Vec<u16> = match bits { 8 => d.iter().map(|b| *b as u16).collect(), 16 => d.chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]])).collect(),
        12 => d.chunks_exact(3).flat_map(|b| { let b = [b[0] as u16, b[1] as u16, b[2] as u16]; [b[0] | (b[1] & 15) << 8, b[1] >> 4 | b[2] << 4] }).collect(),
        _ => d.chunks_exact(5).flat_map(|b| { let b = [b[0] as u16, b[1] as u16, b[2] as u16, b[3] as u16, b[4] as u16]; [b[0] | (b[1] & 3) << 8, b[1] >> 2 | (b[2] & 15) << 6, b[2] >> 4 | (b[3] & 63) << 4, b[3] >> 6 | b[4] << 2] }).collect() };
    let colour = |x: usize, y: usize| match ((x ^ red) & 1, (y ^ red >> 1) & 1) { (0, 0) => 0, (1, 1) => 2, _ => 1 };
    // the darkest and the average of every colour: black, and a white balance for want of anything better
    let mut seen = [vec![], vec![], vec![]]; for y in (0..h).step_by(7) { for x in (0..w).step_by(5) { seen[colour(x, y)].push(v[y * w + x]); } }
    let (mut low, mut gain) = ([0f32; 3], [1f32; 3]); let top = seen.iter_mut().map(|s| { s.sort_unstable(); s[s.len() * 998 / 1000] as f32 }).fold(1.0, f32::max); for (k, s) in seen.iter().enumerate() { low[k] = s[s.len() / 200] as f32; let m = s.iter().map(|x| *x as f32).sum::<f32>() / s.len() as f32 - low[k]; gain[k] = 1.0 / m.max(1.0); } let g = gain[1]; let light = (0.20 / (1.0 / g) * (top - low[1])).clamp(1.0, 4.0); for x in &mut gain { *x = (*x / g).clamp(0.4, 3.5) * light; }
    let mut out = vec![0u8; w * h * 3]; use rayon::prelude::*;
    out.par_chunks_exact_mut(w * 3).enumerate().for_each(|(y, row)| for x in 0..w { let (mut s, mut n) = ([0f32; 3], [0f32; 3]); for b in y.saturating_sub(1)..(y + 2).min(h) { for a in x.saturating_sub(1)..(x + 2).min(w) { let k = colour(a, b); let f = if (a, b) == (x, y) { 1000.0 } else if a == x || b == y { 2.0 } else { 1.0 }; s[k] += v[b * w + a] as f32 * f; n[k] += f; } } for k in 0..3 { let z = ((s[k] / n[k].max(1.0) - low[k]) * gain[k] / (top - low[k]).max(1.0)).clamp(0.0, 1.0); row[x * 3 + k] = (z.powf(1.0 / 2.2) * 255.0) as u8; } });
    Some((w, h, out))
}
#[cfg(test)] mod tests { #[test] fn bare_files() { let n = 15_335_424; let d: Vec<u8> = (0..n).map(|i| if (i / 4608) % 2 == 0 && i % 2 == 1 { 200 } else { 60 }).collect(); let (w, h, v) = super::bare(&d).unwrap(); assert_eq!((w, h, v.len()), (4608, 3328, n * 3)); assert!(super::bare(&d[1..]).is_none()); } }
