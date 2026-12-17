//! A small Cairo drawing surface. Keep the backing buffer alive until Cairo
//! releases it, and access the buffer directly only before creating the context.
use std::ffi::{c_char, c_void, CString};
pub const W: usize = 1920;
pub const H: usize = 1080;
pub const INK: u32 = 0x040a16;
pub const CYAN: u32 = 0x66ebeb;
pub const GOLD: u32 = 0xffb477;
pub const WHITE: u32 = 0xf4f9ff;
pub const DIM: u32 = 0xb2c6d7;
pub const MONO: &str = "DM Mono";
pub const SANS: &str = "Inter";
pub const HEAD: &str = "Space Grotesk";
type Ptr = *mut c_void;
#[link(name = "libcairo.so.2", kind = "dylib", modifiers = "+verbatim")]
extern "C" {
    fn cairo_image_surface_create_for_data(
        data: *mut u8,
        format: i32,
        width: i32,
        height: i32,
        stride: i32,
    ) -> Ptr;
    fn cairo_create(s: Ptr) -> Ptr;
    fn cairo_destroy(c: Ptr);
    fn cairo_surface_destroy(s: Ptr);
    fn cairo_set_source_rgba(c: Ptr, r: f64, g: f64, b: f64, a: f64);
    fn cairo_set_line_width(c: Ptr, w: f64);
    fn cairo_set_line_cap(c: Ptr, cap: i32);
    fn cairo_set_line_join(c: Ptr, join: i32);
    fn cairo_move_to(c: Ptr, x: f64, y: f64);
    fn cairo_line_to(c: Ptr, x: f64, y: f64);
    fn cairo_arc(c: Ptr, x: f64, y: f64, r: f64, a: f64, b: f64);
    fn cairo_stroke(c: Ptr);
    fn cairo_fill(c: Ptr);
    fn cairo_rectangle(c: Ptr, x: f64, y: f64, w: f64, h: f64);
    fn cairo_select_font_face(c: Ptr, font: *const c_char, slant: i32, weight: i32);
    fn cairo_set_font_size(c: Ptr, size: f64);
    fn cairo_show_text(c: Ptr, text: *const c_char);
    fn cairo_text_extents(c: Ptr, text: *const c_char, result: *mut [f64; 6]);
    fn cairo_new_path(c: Ptr);
}
pub struct Canvas<'a> {
    c: Ptr,
    s: Ptr,
    _buffer: &'a mut [u8],
}
pub fn ramp(t: f64, start: f64, end: f64) -> f64 {
    ((t - start) / (end - start)).clamp(0., 1.)
}
pub fn smooth(t: f64, start: f64, end: f64) -> f64 {
    let p = ramp(t, start, end);
    p * p * (3. - 2. * p)
}
pub fn fade(t: f64, start: f64, end: f64) -> f64 {
    smooth(t, start, start + 0.8) * smooth(t, end, end - 0.8)
}
pub fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}
pub fn rand(i: usize) -> f64 {
    let mut x = (i as u32).wrapping_mul(0x9e3779b9);
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846ca68b);
    (x ^ (x >> 16)) as f64 / u32::MAX as f64
}
impl<'a> Canvas<'a> {
    pub fn new(buf: &'a mut [u8]) -> Self {
        assert_eq!(buf.len(), W * H * 4);
        unsafe {
            let s = cairo_image_surface_create_for_data(
                buf.as_mut_ptr(),
                1,
                W as i32,
                H as i32,
                (W * 4) as i32,
            );
            let c = cairo_create(s);
            cairo_set_line_cap(c, 1);
            cairo_set_line_join(c, 1);
            Self { c, s, _buffer: buf }
        }
    }
    fn ink(&self, color: u32, a: f64) {
        unsafe {
            cairo_set_source_rgba(
                self.c,
                (color >> 16) as f64 / 255.,
                ((color >> 8) & 255) as f64 / 255.,
                (color & 255) as f64 / 255.,
                a.clamp(0., 1.),
            )
        }
    }
    pub fn path(&self, p: &[(f64, f64)], w: f64, color: u32, a: f64) {
        if a <= 0. || p.len() < 2 {
            return;
        }
        self.ink(color, a);
        unsafe {
            cairo_move_to(self.c, p[0].0, p[0].1);
            for &(x, y) in &p[1..] {
                cairo_line_to(self.c, x, y);
            }
            if w == 0. {
                cairo_fill(self.c)
            } else {
                cairo_set_line_width(self.c, w);
                cairo_stroke(self.c)
            }
        }
    }
    #[expect(
        clippy::too_many_arguments,
        reason = "Explicit coordinates and stroke style keep each drawing primitive self contained"
    )]
    pub fn line(&self, x: f64, y: f64, x2: f64, y2: f64, w: f64, color: u32, a: f64) {
        self.path(&[(x, y), (x2, y2)], w, color, a)
    }
    pub fn rect(&self, x: f64, y: f64, w: f64, h: f64, color: u32, a: f64) {
        if a <= 0. {
            return;
        }
        self.ink(color, a);
        unsafe {
            cairo_rectangle(self.c, x, y, w, h);
            cairo_fill(self.c)
        }
    }
    pub fn dot(&self, x: f64, y: f64, r: f64, color: u32, a: f64) {
        if a <= 0. || r <= 0. {
            return;
        }
        self.ink(color, a);
        unsafe {
            cairo_arc(self.c, x, y, r, 0., std::f64::consts::TAU);
            cairo_fill(self.c)
        }
    }
    pub fn ring(&self, x: f64, y: f64, r: f64, w: f64, color: u32, a: f64) {
        if a <= 0. || r <= 0. {
            return;
        }
        self.ink(color, a);
        unsafe {
            cairo_arc(self.c, x, y, r, 0., std::f64::consts::TAU);
            cairo_set_line_width(self.c, w);
            cairo_stroke(self.c)
        }
    }
    pub fn glow(&self, x: f64, y: f64, r: f64, color: u32, a: f64) {
        for i in 1..=7 {
            self.dot(x, y, r * i as f64 / 7., color, a * (8 - i) as f64 * 0.033)
        }
    }
    #[expect(
        clippy::too_many_arguments,
        reason = "All caption properties are independent, immediate drawing parameters"
    )]
    pub fn text(
        &self,
        x: f64,
        y: f64,
        face: &str,
        size: f64,
        color: u32,
        a: f64,
        align: f64,
        text: &str,
    ) {
        if a <= 0. {
            return;
        }
        self.ink(color, a);
        let face_c = CString::new(face).unwrap();
        let st = CString::new(text).unwrap();
        unsafe {
            cairo_select_font_face(self.c, face_c.as_ptr(), 0, if face == HEAD { 1 } else { 0 });
            cairo_set_font_size(self.c, size);
            let mut ext = [0.; 6];
            cairo_text_extents(self.c, st.as_ptr(), &mut ext);
            cairo_move_to(self.c, x - ext[4] * align, y);
            cairo_show_text(self.c, st.as_ptr());
            cairo_new_path(self.c);
        }
    }
    pub fn label(&self, x: f64, y: f64, a: f64, text: &str) {
        self.text(x, y, MONO, 29., CYAN, a, 0., text)
    }
    pub fn title(&self, x: f64, y: f64, a: f64, text: &str) {
        self.text(x, y + 24. * (1. - a), HEAD, 78., WHITE, a, 0., text)
    }
}
impl Drop for Canvas<'_> {
    fn drop(&mut self) {
        unsafe {
            cairo_destroy(self.c);
            cairo_surface_destroy(self.s)
        }
    }
}
