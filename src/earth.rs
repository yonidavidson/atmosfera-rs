//! Interactive orthographic Earth. The illumination, NASA texture and wind
//! ribbons are illustrative. Only the location pin uses a selected coordinate.
//! The projection is cached, with a coarse pass while rotating and incremental
//! detail passes after the camera settles. No WebGL or Worker is required.

use std::f32::consts::{PI, TAU};

const RADIUS: f32 = 0.449;
const WIDTH: usize = 2048;
const HEIGHT: usize = WIDTH / 2;

#[derive(Clone, Copy)]
struct View {
    lat: f32,
    lon: f32,
    zoom: f32,
}

impl View {
    // Orthographic ray-sphere intersection. x points east, y points north.
    fn sphere(self, x: f32, y: f32, z: f32, sin: f32, cos: f32) -> (f32, f32) {
        let lat = (sin * z + cos * y).clamp(-1., 1.).asin();
        let lon = self.lon + x.atan2(cos * z - sin * y);
        (lat, (lon + PI).rem_euclid(TAU) - PI)
    }
    fn pick(self, x: f32, y: f32) -> Option<(f64, f64)> {
        let r = RADIUS * self.zoom;
        let x = (x - 0.5) / r;
        let y = (0.5 - y) / r;
        let z2 = 1. - x * x - y * y;
        if z2 < 0. {
            return None;
        }
        let (s, c) = self.lat.sin_cos();
        let (lat, lon) = self.sphere(x, y, z2.sqrt(), s, c);
        Some((lat.to_degrees() as f64, lon.to_degrees() as f64))
    }
    fn raster(self, texture: &[u8], n: usize, offset: usize, buf: &mut [u8]) {
        let (s, c) = self.lat.sin_cos();
        let r = n as f32 * RADIUS * self.zoom;
        let half = n as f32 / 2.;
        for (i, pix) in buf.chunks_exact_mut(4).enumerate() {
            let i = i + offset * n;
            let x = ((i % n) as f32 + 0.5 - half) / r;
            let y = (half - 0.5 - (i / n) as f32) / r;
            let z2 = 1. - x * x - y * y;
            let edge = (-0.68 * x + 0.73 * y).max(-1.);
            if z2 <= 0. {
                let distance = (1. - z2).sqrt() - 1.;
                if distance > 0.11 {
                    pix.fill(0);
                    continue;
                }
                let gain = (0.59 + 0.61 * edge).clamp(0., 1.);
                let flare = 1. / (1. + (distance * 145.).powi(2));
                let sky = (0.57 * flare + 0.57 * (1. - distance * 9.).max(0.).powi(4)) * gain;
                pix[0] = (19. + 153. * flare) as u8;
                pix[1] = (106. + 115. * flare) as u8;
                pix[2] = 255;
                pix[3] = (sky * 255.) as u8;
                continue;
            }
            let z = z2.sqrt();
            let (lat, lon) = self.sphere(x, y, z, s, c);
            let light = (0.985 * edge + 0.175 * z).clamp(-1., 1.);
            let twilight = light + 0.20;
            let sun = ((twilight * twilight + 0.144 * 0.144).sqrt() + twilight).sqrt() * 0.674;
            let day = (light * 2.8 + 0.52).clamp(0., 1.);
            let texel = sample(texture, lon, lat);
            let water = ((texel[2] - texel[0] - 51.) * 0.035).clamp(0., 1.);
            let specular = ((-0.245 * x + 0.333 * y + 0.9104 * z).clamp(0., 1.)).powi(48) * water;
            let limb = (1. - z).powi(3);
            let haze = limb * (0.1 + 0.9 * sun);
            let rim = limb.powi(3) * (0.10 + 0.9 * sun);
            let night = (1. - day) * (255. - texel[3]) * 2.1;
            let radiance = 0.019 + 0.955 * sun;
            for k in 0..3 {
                let diffuse = radiance * texel[k] * [0.93, 0.99, 1.05][k]
                    + [1., 6., 12.][k]
                    + [52., 98., 126.][k] * specular;
                let color = diffuse + night * [1.0, 0.65, 0.30][k];
                let air = color * (1. - 0.57 * haze) + [27., 154., 251.][k] * haze;
                pix[k] = (air * (1. - rim) + [198., 241., 255.][k] * rim) as u8;
            }
            pix[3] = 255;
        }
    }
}

// Bilinear filtering, east-west wrap and latitude clamping at the poles.
fn sample(texture: &[u8], lon: f32, lat: f32) -> [f32; 4] {
    let u = (lon + PI) * (WIDTH as f32 / TAU) + WIDTH as f32 - 0.5;
    let v = (0.5 * PI - lat) * (HEIGHT as f32 / PI) - 0.5;
    let v = v.clamp(0., (HEIGHT - 1) as f32);
    let x = u as usize;
    let y = v as usize;
    let tx = u - x as f32;
    let ty = v - y as f32;
    let start = 4 * WIDTH * y;
    let end = 4 * WIDTH * (y + 1).min(HEIGHT - 1);
    let a = 4 * (x % WIDTH);
    let b = 4 * ((x + 1) % WIDTH);
    std::array::from_fn(|k| {
        let ab = texture[start + a + k] as f32 * (1. - tx) + texture[start + b + k] as f32 * tx;
        let cd = texture[end + a + k] as f32 * (1. - tx) + texture[end + b + k] as f32 * tx;
        ab * (1. - ty) + cd * ty
    })
}

// A ribbon is drawn as successive samples along a fixed streamline on the sphere.
// The decorative field has broad zonal bands and several idealized vortices.
type Vector = [f32; 3];
fn point(lat: f32, lon: f32) -> Vector {
    let (sin, cos) = lat.sin_cos();
    let (x, z) = lon.sin_cos();
    [x * cos, sin, z * cos]
}

struct Camera {
    sin: f32,
    cos: f32,
    meridian: f32,
    east: f32,
    radius: f32,
    half: f32,
}

impl Camera {
    fn new(view: View, n: f32) -> Self {
        let (sin, cos) = view.lat.sin_cos();
        let (meridian, east) = view.lon.sin_cos();
        Self {
            sin,
            cos,
            meridian,
            east,
            radius: n * RADIUS * view.zoom,
            half: n * 0.5,
        }
    }

    fn project(&self, [x, y, z]: Vector) -> Option<(f64, f64)> {
        let front = z * self.east + x * self.meridian;
        if y * self.sin + front * self.cos < 0.004 {
            return None;
        }
        let dx = (x * self.east - z * self.meridian) * self.radius;
        let dy = (y * self.cos - front * self.sin) * self.radius;
        Some(((self.half + dx) as f64, (self.half - dy) as f64))
    }
}

const STEPS: usize = 48;
struct Ribbon {
    points: [Vector; STEPS],
    phase: f32,
    speed: f32,
}
fn ribbons(count: usize) -> Vec<Ribbon> {
    let mut seed = 3219u32;
    let mut random = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) as f32 / 16777216.
    };
    (0..count)
        .map(|_| {
            let mut lat = (random() * 1.94 - 0.97).asin();
            let mut lon = TAU * random() - PI;
            let points = std::array::from_fn(|_| {
                let position = point(lat, lon);
                let mut u = -0.58 * (lat * 4.6).cos() + 0.13;
                let mut v = 0.44 * (lon * 5. + lat * 9.).sin();
                for (north, east) in [
                    (25.0f32, -43.0f32),
                    (53., -21.),
                    (16., -67.),
                    (-22., -17.),
                    (31., 11.),
                    (47., -157.),
                    (-20., 91.),
                    (22., 132.),
                ] {
                    let dx = ((lon - east.to_radians() + PI).rem_euclid(TAU) - PI) * lat.cos();
                    let dy = lat - north.to_radians();
                    let d2 = dx * dx + dy * dy;
                    let spin = north.signum() * 0.44 / (0.008 + d2) / (1. + 14. * d2);
                    u -= dy * spin;
                    v += dx * spin;
                }
                lon += u * 0.013 / lat.cos().max(0.23);
                lat = (lat + v * 0.013).clamp(-1.48, 1.48);
                position
            });
            Ribbon {
                points,
                phase: random(),
                speed: 0.18 + random() * 0.12,
            }
        })
        .collect()
}

#[cfg(target_arch = "wasm32")]
pub(crate) use client::{select, start, wake};
#[cfg(target_arch = "wasm32")]
mod client {
    use super::*;
    use std::cell::RefCell;
    use wasm_bindgen::{closure::Closure, Clamped, JsCast};
    use web_sys::{
        CanvasRenderingContext2d as Context, Document, Event, EventTarget,
        HtmlCanvasElement as Canvas, HtmlImageElement, ImageData, KeyboardEvent, PointerEvent,
    };
    fn draw_wind(context: &Context, cam: &Camera, tracks: &[Ribbon], time: f32, scale: f64) {
        context.set_line_cap("round");
        context.set_stroke_style_str("#b9f7ff");
        // Batch by intensity to keep one canvas stroke per segment group.
        for (segment, opacity) in [0.14, 0.26, 0.44].into_iter().enumerate() {
            context.begin_path();
            context.set_global_alpha(opacity);
            context.set_line_width(scale * (0.65 + segment as f64 * 0.11));
            for track in tracks {
                let head = (time * track.speed + track.phase).fract() * (STEPS + 12) as f32;
                let mut pen = false;
                for k in 0..=3 {
                    let index = head - 9. + (segment * 3 + k) as f32;
                    if index < 0. || index >= (STEPS - 1) as f32 {
                        continue;
                    }
                    let i = index as usize;
                    let a = track.points[i];
                    let b = track.points[i + 1];
                    let p = std::array::from_fn(|j| a[j] + (b[j] - a[j]) * index.fract());
                    if let Some((x, y)) = cam.project(p) {
                        if pen {
                            context.line_to(x, y);
                        } else {
                            context.move_to(x, y);
                        }
                        pen = true;
                    } else {
                        pen = false;
                    }
                }
            }
            context.stroke();
        }
        context.set_global_alpha(1.);
    }

    fn marker(context: &Context, cam: &Camera, selected: Vector, time: f32, scale: f64) {
        let Some((x, y)) = cam.project(selected) else {
            return;
        };
        let ring = |size: f64| {
            context.begin_path();
            let _ = context.arc(x, y, size * scale, 0., std::f64::consts::TAU);
        };
        let pulse = (time as f64 * 0.37).fract();
        context.set_stroke_style_str("#ffb466");
        context.set_line_width(1.7 * scale);
        context.set_global_alpha(0.85 * (1. - pulse));
        ring(9. + pulse * 19.);
        context.stroke();
        context.set_global_alpha(1.);
        context.set_fill_style_str("rgba(11,21,37,0.6)");
        ring(8.);
        context.fill();
        context.stroke();
        context.set_fill_style_str("#fff1ce");
        ring(4.);
        context.fill();
    }

    fn context(canvas: &Canvas) -> Option<Context> {
        canvas.get_context("2d").ok()??.dyn_into().ok()
    }

    fn canvas(document: &Document) -> Option<Canvas> {
        document.create_element("canvas").ok()?.dyn_into().ok()
    }

    fn texture(document: &Document, image: &HtmlImageElement) -> Option<Vec<u8>> {
        let scratch = canvas(document)?;
        scratch.set_width(WIDTH as u32);
        scratch.set_height(HEIGHT as u32);
        let c = context(&scratch)?;
        c.draw_image_with_html_image_element(image, 0., 0.).ok()?;
        let data = c.get_image_data(0., 0., WIDTH as f64, HEIGHT as f64).ok()?;
        Some(data.data().0)
    }

    #[derive(Clone, Copy)]
    struct Finger {
        id: i32,
        x: f32,
        y: f32,
    }
    struct Planet {
        canvas: Canvas,
        output: Context,
        cache: Canvas,
        map: Vec<u8>,
        pixels: Vec<u8>,
        wind: Vec<Ribbon>,
        view: View,
        pin: Option<Vector>,
        fingers: Vec<Finger>,
        anchor: (f32, f32),
        moved: bool,
        queued: bool,
        dirty: bool,
        paused: bool,
        refined: usize,
        time: f32,
        last: f64,
        limit: usize,
        coarse: usize,
        scale: f64,
        budget: usize,
    }

    impl Planet {
        fn refresh_cache(&self, n: usize) -> Option<()> {
            let image = ImageData::new_with_u8_clamped_array_and_sh(
                Clamped(&self.pixels[..n * n * 4]),
                n as u32,
                n as u32,
            )
            .ok()?;
            if self.cache.width() != n as u32 {
                self.cache.set_width(n as u32);
                self.cache.set_height(n as u32);
            }
            context(&self.cache)?.put_image_data(&image, 0., 0.).ok()
        }

        fn draw(&mut self, now: f64) -> bool {
            self.queued = false;
            let Some(window) = web_sys::window() else {
                return false;
            };
            if self.map.is_empty() || self.canvas.owner_document().is_none_or(|d| d.hidden()) {
                return false;
            }
            let rect = self.canvas.get_bounding_client_rect();
            let h = window
                .inner_height()
                .ok()
                .and_then(|v| v.as_f64())
                .unwrap_or(1200.);
            if rect.width() < 2. || rect.bottom() < 0. || rect.top() > h {
                return false;
            }
            let n = (rect.width() * window.device_pixel_ratio().clamp(1.25, 2.))
                .round()
                .min(self.limit as f64) as usize;
            if self.canvas.width() != n as u32 || self.canvas.height() != n as u32 {
                self.canvas.set_width(n as u32);
                self.canvas.set_height(n as u32);
                self.pixels.resize(n * n * 4, 0);
                self.dirty = true;
            }
            self.scale = (n as f64 / rect.width()).clamp(0.65, 2.);
            let clock = window.performance();
            let start = clock.as_ref().map_or(0., |p| p.now());
            let elapsed = || clock.as_ref().map_or(0., |p| p.now() - start);

            // Move at lower resolution. When the pointer stops, refine the cached
            // projection in strips and swap it into view only once complete.
            let mut redraw = self.dirty;
            if self.dirty {
                let preview = n.min(self.coarse);
                self.view.raster(
                    &self.map,
                    preview,
                    0,
                    &mut self.pixels[..4 * preview * preview],
                );
                self.refresh_cache(preview);
                self.dirty = false;
                self.refined = if preview < n { 0 } else { n };
                if elapsed() > 19. {
                    self.coarse = (preview * 3 / 4).max(144);
                }
            } else if self.refined < n {
                while self.refined < n && elapsed() < 5. {
                    let end = (self.refined + 12).min(n);
                    self.view.raster(
                        &self.map,
                        n,
                        self.refined,
                        &mut self.pixels[4 * n * self.refined..4 * n * end],
                    );
                    self.refined = end;
                }
                if self.refined == n {
                    self.refresh_cache(n);
                    redraw = true;
                }
            }

            let interval = if self.budget < 330 { 49. } else { 32. };
            if redraw || now - self.last >= interval {
                if !self.paused {
                    self.time += ((now - self.last).clamp(0., 80.) * 0.001) as f32;
                }
                self.last = now;
                crate::ui::count_frame(now);
                let size = n as f64;
                self.output.clear_rect(0., 0., size, size);
                let _ = self
                    .output
                    .draw_image_with_html_canvas_element_and_dw_and_dh(
                        &self.cache,
                        0.,
                        0.,
                        size,
                        size,
                    );
                let cam = Camera::new(self.view, n as f32);
                let t = elapsed();
                draw_wind(
                    &self.output,
                    &cam,
                    &self.wind[..self.budget],
                    self.time,
                    self.scale,
                );
                if let Some(pin) = self.pin {
                    marker(&self.output, &cam, pin, self.time, self.scale);
                }
                if elapsed() - t > 10. {
                    self.budget = (self.budget * 3 / 4).max(64);
                }
            }
            self.refined < n || !self.paused
        }

        fn zoom(&mut self, factor: f32) {
            self.view.zoom = (self.view.zoom * factor).clamp(0.74, 3.2);
            self.dirty = true;
        }

        fn rotate(&mut self, east: f32, north: f32) {
            self.view.lat = (self.view.lat + north).clamp(-PI * 0.5, PI * 0.5);
            self.view.lon = (self.view.lon + east + PI).rem_euclid(TAU) - PI;
            self.dirty = true;
        }

        fn down(&mut self, p: Finger) {
            if self.fingers.len() >= 2 || self.fingers.iter().any(|f| f.id == p.id) {
                return;
            }
            self.moved = !self.fingers.is_empty();
            self.anchor = (p.x, p.y);
            let _ = self.canvas.set_pointer_capture(p.id);
            self.fingers.push(p);
            let _ = self.canvas.style().set_property("cursor", "grabbing");
        }

        fn drag(&mut self, p: Finger) {
            let Some(index) = self.fingers.iter().position(|f| f.id == p.id) else {
                return;
            };
            let old = self.fingers[index];
            let dx = p.x - old.x;
            let dy = p.y - old.y;
            self.fingers[index] = p;
            if self.fingers.len() == 2 {
                let other = self.fingers[1 - index];
                let distance = |f: Finger| (f.x - other.x).hypot(f.y - other.y).max(6.);
                self.zoom(distance(p) / distance(old));
            }
            self.moved |= (p.x - self.anchor.0).hypot(p.y - self.anchor.1) > 5.;
            if self.moved {
                let r = RADIUS * self.view.zoom * self.canvas.client_width().max(2) as f32;
                let n = self.fingers.len() as f32;
                self.rotate(-dx / (r * n * self.view.lat.cos().max(0.4)), dy / (r * n));
            }
        }

        fn up(&mut self, p: Finger, cancel: bool) -> Option<(f64, f64)> {
            let index = self.fingers.iter().position(|f| f.id == p.id)?;
            self.fingers.remove(index);
            if !self.fingers.is_empty() {
                return None;
            }
            let _ = self.canvas.style().set_property("cursor", "grab");
            if cancel || self.moved || (p.x - self.anchor.0).hypot(p.y - self.anchor.1) > 5. {
                return None;
            }
            let bounds = self.canvas.get_bounding_client_rect();
            let x = (p.x - bounds.left() as f32) / bounds.width() as f32;
            let y = (p.y - bounds.top() as f32) / bounds.height() as f32;
            self.view.pick(x, y)
        }

        fn label(&self) {
            if let Some(button) = self
                .canvas
                .owner_document()
                .and_then(|d| d.get_element_by_id("motion"))
            {
                button.set_text_content(Some(if self.paused { "Play" } else { "Pause" }));
                let _ = button.set_attribute(
                    "aria-label",
                    if self.paused {
                        "Play globe animation"
                    } else {
                        "Pause globe animation"
                    },
                );
            }
        }
    }

    thread_local! {
        static GLOBE:RefCell<Option<Planet>>=const {RefCell::new(None)};
        static FRAME:Closure<dyn FnMut(f64)>=Closure::new(|now:f64|{
            let more=GLOBE.with_borrow_mut(|state|state.as_mut().is_some_and(|planet|planet.draw(now)));
            if more {wake();}
        });
    }

    // Browser listeners schedule at most one frame, including while dragging.
    pub(crate) fn wake() {
        let request = GLOBE.with_borrow_mut(|state| {
            state
                .as_mut()
                .is_some_and(|p| !std::mem::replace(&mut p.queued, true))
        });
        if request {
            if let Some(w) = web_sys::window() {
                FRAME.with(|f| {
                    let _ = w.request_animation_frame(f.as_ref().unchecked_ref());
                });
            }
        }
    }

    fn change(f: impl FnOnce(&mut Planet)) {
        GLOBE.with_borrow_mut(|state| {
            if let Some(p) = state {
                f(p);
            }
        });
        wake();
    }

    fn on(target: &EventTarget, kind: &str, listener: impl FnMut(Event) + 'static) {
        let f = Closure::wrap(Box::new(listener) as Box<dyn FnMut(Event)>);
        if target
            .add_event_listener_with_callback(kind, f.as_ref().unchecked_ref())
            .is_ok()
        {
            // These handlers have the same lifetime as the single-page application.
            f.forget();
        }
    }

    fn receive_pointer(e: Event) {
        let Ok(event) = e.dyn_into::<PointerEvent>() else {
            return;
        };
        if event.type_() == "pointermove" && event.buttons() == 0 {
            return;
        }
        let finger = Finger {
            id: event.pointer_id(),
            x: event.client_x() as f32,
            y: event.client_y() as f32,
        };
        let mut hit = None;
        change(|planet| match event.type_().as_str() {
            "pointerdown" if event.button() == 0 => planet.down(finger),
            "pointermove" => planet.drag(finger),
            "pointerup" => hit = planet.up(finger, false),
            _ => {
                planet.up(finger, true);
            }
        });
        if let Some((lat, lon)) = hit {
            crate::ui::locate(lat, lon);
        }
    }

    fn keyboard(e: Event) {
        let Ok(event) = e.dyn_into::<KeyboardEvent>() else {
            return;
        };
        let mut hit = None;
        change(|p| {
            let step = 0.13 / p.view.zoom;
            match event.key().as_str() {
                "ArrowUp" => p.rotate(0., step),
                "ArrowDown" => p.rotate(0., -step),
                "ArrowLeft" => p.rotate(-step, 0.),
                "ArrowRight" => p.rotate(step, 0.),
                "Enter" => hit = p.view.pick(0.5, 0.5),
                "+" | "=" => p.zoom(1.27),
                "-" => p.zoom(1. / 1.27),
                "Home" => {
                    p.view = initial();
                    p.dirty = true;
                }
                _ => return,
            }
            event.prevent_default();
        });
        if let Some((lat, lon)) = hit {
            crate::ui::locate(lat, lon);
        }
    }

    fn initial() -> View {
        View {
            lat: 32_f32.to_radians(),
            lon: -30_f32.to_radians(),
            zoom: 1.,
        }
    }

    fn setup() -> Option<()> {
        let window = web_sys::window()?;
        let document = window.document()?;
        let element: Canvas = document.get_element_by_id("planet")?.dyn_into().ok()?;
        let paused = window
            .match_media("(prefers-reduced-motion: reduce)")
            .ok()
            .flatten()
            .is_some_and(|q| q.matches());
        let light = window.navigator().hardware_concurrency() <= 4. || element.client_width() < 440;
        let budget = if light { 300 } else { 760 };
        let planet = Planet {
            output: context(&element)?,
            canvas: element.clone(),
            cache: canvas(&document)?,
            map: vec![],
            pixels: vec![],
            wind: ribbons(budget),
            view: initial(),
            pin: None,
            fingers: vec![],
            anchor: (0., 0.),
            moved: false,
            queued: false,
            dirty: true,
            paused,
            refined: 0,
            time: 0.,
            last: 0.,
            limit: if light { 650 } else { 1000 },
            coarse: if light { 224 } else { 332 },
            scale: 1.,
            budget,
        };
        planet.label();
        GLOBE.set(Some(planet));
        let _ = element.set_attribute("tabindex", "0");
        let _ = element.style().set_property("touch-action", "none");
        let _ = element.style().set_property("cursor", "grab");
        for kind in [
            "pointerdown",
            "pointermove",
            "pointerup",
            "pointercancel",
            "lostpointercapture",
        ] {
            on(&element, kind, receive_pointer);
        }
        on(&element, "keydown", keyboard);
        on(&window, "resize", |_| wake());
        on(&window, "scroll", |_| wake());
        on(&document, "visibilitychange", |_| wake());
        for (id, factor) in [("zin", 1.27), ("zout", 1. / 1.27)] {
            if let Some(button) = document.get_element_by_id(id) {
                on(&button, "click", move |_| change(|p| p.zoom(factor)));
            }
        }
        if let Some(button) = document.get_element_by_id("motion") {
            on(&button, "click", |_| {
                change(|p| {
                    p.paused = !p.paused;
                    p.label();
                })
            });
        }
        let image = HtmlImageElement::new().ok()?;
        let loaded = Closure::once_into_js(move |event: Event| {
            let Some(image) = event
                .target()
                .and_then(|t| t.dyn_into::<HtmlImageElement>().ok())
            else {
                return;
            };
            if let Some(texels) = texture(&document, &image) {
                change(move |p| p.map = texels);
            }
        });
        image.set_onload(Some(loaded.unchecked_ref()));
        image.set_src("earth.webp");
        Some(())
    }

    /// Bind once, after the page has created its globe controls.
    pub fn start() {
        if GLOBE.with_borrow(|s| s.is_none()) {
            setup();
        }
    }

    /// Center a selected point. The marker and picking use inverse projections.
    pub fn select(lat: f64, lon: f64) {
        if !lat.is_finite() || !lon.is_finite() {
            return;
        }
        change(|p| {
            p.view.lat = lat.clamp(-90., 90.).to_radians() as f32;
            p.view.lon = ((lon + 180.).rem_euclid(360.) - 180.).to_radians() as f32;
            p.pin = Some(point(p.view.lat, p.view.lon));
            p.dirty = true;
        });
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn controls_and_pin_share_projection() {
        let mut tested = 0;
        for (camera_lat, camera_lon, zoom) in [
            (32.0f32, -30.0f32, 1.),
            (-30., 179., 1.7),
            (89., -179., 0.75),
            (-75., 17., 3.2),
        ] {
            let view = View {
                lat: camera_lat.to_radians(),
                lon: camera_lon.to_radians(),
                zoom,
            };
            let camera = Camera::new(view, 1.);
            for lat in (-84..85).step_by(2) {
                for lon in (-180..180).step_by(3) {
                    let p = point((lat as f32).to_radians(), (lon as f32).to_radians());
                    if let Some((x, y)) = camera.project(p) {
                        if !(0.0..=1.0).contains(&x) || !(0.0..=1.0).contains(&y) {
                            continue;
                        }
                        let (a, b) = view.pick(x as f32, y as f32).unwrap();
                        let q = point((a as f32).to_radians(), (b as f32).to_radians());
                        let dist = (p[0] - q[0]).hypot(p[1] - q[1]).hypot(p[2] - q[2]);
                        assert!(
                            dist < 0.00006,
                            "{lat},{lon} at {x},{y} → {a},{b} distance {dist}"
                        );
                        tested += 1;
                    }
                }
            }
        }
        println!("Round-tripped {tested} visible coordinates");
        assert!(tested > 10_000);
    }
    #[test]
    fn outside_is_ignored() {
        let view = View {
            lat: 0.,
            lon: 0.,
            zoom: 1.,
        };
        assert_eq!(view.pick(0., 0.), None);
        assert_eq!(view.pick(0.5, 0.5), Some((0., 0.)));
    }
    #[test]
    fn raster_and_refinement_identical() {
        let tex: Vec<u8> = (0..WIDTH * HEIGHT * 4).map(|i| i as u8).collect();
        for lat in [-90_f32, 0., 90.] {
            let view = View {
                lat: lat.to_radians(),
                lon: PI,
                zoom: 1.,
            };
            let n = 157;
            let mut a = vec![0; 4 * n * n];
            let mut b = vec![0; 4 * n * n];
            view.raster(&tex, n, 0, &mut a);
            for (i, strip) in b.chunks_mut(4 * n * 12).enumerate() {
                view.raster(&tex, n, i * 12, strip);
            }
            assert!(a == b);
        }
    }
    #[test]
    fn trails_are_finite() {
        for path in ribbons(760) {
            assert!((0.0..=1.0).contains(&path.phase) && path.speed > 0.);
            for p in path.points {
                assert!((1.0 - p[0].hypot(p[1]).hypot(p[2])).abs() < 1e-5);
            }
        }
    }
}
