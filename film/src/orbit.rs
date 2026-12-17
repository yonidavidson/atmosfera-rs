//! Orthographic Earth with a separately drifting cloud shell, soft terminator,
//! ocean glint and stylized blue limb. This pass is illustrative.
use crate::canvas::*;
use std::{f64::consts::PI, fs};

pub struct World {
    day: Vec<u8>,
    clouds: Vec<u8>,
    lights: Vec<u8>,
    space: Vec<u8>,
}
struct Camera {
    x: f64,
    y: f64,
    r: f64,
    lon: f64,
    lat: f64,
    sz: f64,
    tilt: f64,
}
impl Camera {
    fn project(&self, lon: f64, lat: f64, alt: f64) -> (f64, f64, f64) {
        let (s, c) = self.lat.to_radians().sin_cos();
        let (sd, cd) = (lon - self.lon).to_radians().sin_cos();
        let (sl, cl) = lat.to_radians().sin_cos();
        let x = sd * cl;
        let y = cd * cl * s - sl * c;
        let z = cd * cl * c + sl * s;
        let (st, ct) = self.tilt.sin_cos();
        (
            self.x + (x * ct - y * st) * self.r * alt,
            self.y + (x * st + y * ct) * self.r * alt,
            z,
        )
    }
}
fn camera(t: f64) -> Camera {
    if t < 14. {
        let q = smooth(t, -3., 10.);
        Camera {
            x: lerp(1135., 1480., q) - 1.5 * t,
            y: lerp(2270., 534., q),
            r: lerp(2070., 490., q) - 3. * t,
            lon: -51. + t * 2.8,
            lat: 22.,
            sz: -0.52 + q * 0.7,
            tilt: -0.18 - q * 0.15,
        }
    } else if t < 39. {
        let q = smooth(t, 28., 39.);
        Camera {
            x: lerp(1420., 1290., q),
            y: lerp(560., 503., q),
            r: 610. + (t - 14.) * 3. + 600. * q,
            lon: -17. - (t - 14.) * 1.6 - 17. * q,
            lat: lerp(27., 40., q),
            sz: 0.52 - 0.37 * q,
            tilt: -0.16 * (1. - q),
        }
    } else {
        let q = smooth(t, 127., 154.);
        Camera {
            x: lerp(1600., 1510., q),
            y: lerp(900., 525., q),
            r: lerp(920., 429., q),
            lon: 4. + (t - 128.) * 2.4,
            lat: 24.,
            sz: 0.18 - 0.43 * q,
            tilt: -0.23,
        }
    }
}
impl World {
    pub fn new() -> Self {
        let mut space = vec![0u8; W * H * 4];
        for (i, p) in space.chunks_exact_mut(4).enumerate() {
            let x = (i % W) as f64;
            let y = (i / W) as f64;
            let nebula = 1. / (1. + ((x - 1440.) / 620.).powi(2) + ((y - 430.) / 544.).powi(2));
            let noise = rand(i) * 1.4;
            p[0] = (13. + 25. * nebula + noise) as u8;
            p[1] = (6. + 13. * nebula + noise) as u8;
            p[2] = (3. + 2. * nebula + noise) as u8;
            p[3] = 255;
        }
        {
            let c = Canvas::new(&mut space);
            for i in 0..2250 {
                let x = rand(i * 5) * W as f64;
                let y = rand(i * 5 + 1) * H as f64;
                let b = rand(i * 5 + 2).powi(5);
                c.dot(x, y, 0.48 + 0.87 * b, 0xeaf5ff, 0.25 + 0.55 * b);
                if b > 0.81 {
                    c.glow(x, y, b * 6., 0x7bbfff, 0.2 * b)
                }
            }
        }
        Self {
            day: fs::read("work/day.bin").unwrap(),
            clouds: fs::read("work/cloud.bin").unwrap(),
            lights: fs::read("work/lights.bin").unwrap(),
            space,
        }
    }
    pub fn backdrop(&self) -> Vec<u8> {
        self.space.clone()
    }
    pub fn planet(&self, buf: &mut [u8], t: f64) {
        let cam = camera(t);
        let (s, c) = (cam.lat as f32).to_radians().sin_cos();
        let (st, ct) = (cam.tilt as f32).sin_cos();
        let r = cam.r as f32;
        let light_z = cam.sz as f32;
        let light_y = -0.53_f32;
        let light_x = -(1. - light_y * light_y - light_z * light_z).sqrt();
        let u0 = (180. + cam.lon as f32) / 360. * 4096.;
        let drift = t as f32 * 0.7;
        let shift = drift as i32;
        let mix = drift.fract();
        let dark = 1. - 0.33 * fade(t, 13.5, 33.) as f32;
        let fadeleft = 0.7 + 0.29 * smooth(t, 29., 33.) as f32;
        let mut stars = [0u8; 4];
        for (y, row) in buf.chunks_exact_mut(W * 4).enumerate() {
            let dy = (y as f32 - cam.y as f32) / r;
            let span = (1.5 - dy * dy).max(0.).sqrt() * r;
            let start = (cam.x as f32 - span).max(0.) as usize;
            let end = ((cam.x as f32 + span) as usize).min(W);
            if start >= end {
                continue;
            }
            for (i, p) in row[4 * start..4 * end].chunks_exact_mut(4).enumerate() {
                let dx = ((i + start) as f32 - cam.x as f32) / r;
                let d2 = dx * dx + dy * dy;
                let d = d2.sqrt();
                let xy_light = dx * light_x + dy * light_y;
                let limb = (xy_light * 0.82 + 0.23).clamp(0.018, 1.);
                let left = 1. - fadeleft * ((969. - (i + start) as f32) / 660.).clamp(0., 1.);
                let gains = left * dark;
                if d > 1. {
                    let h = (d - 1.) * r.min(700.);
                    let outer = limb
                        * ((-h * 0.18).exp() * 1.55
                            + 0.31 * (-h * 0.038).exp()
                            + 0.084 * (-h * 0.014).exp());
                    stars.copy_from_slice(p);
                    for j in 0..3 {
                        p[j] = (stars[j] as f32 + outer * [255., 149., 64.][j] * gains) as u8;
                    }
                    continue;
                }
                let z = (1. - d2).max(0.).sqrt();
                let x = dx * ct + dy * st;
                let y = dy * ct - dx * st;
                let u = u0 + x.atan2(z * c + y * s) * 651.8986;
                let v = 1024. - (z * s - y * c).clamp(-1., 1.).asin() * 651.8986;
                let ux = u.floor() as i32;
                let vy = v.min(2046.) as usize;
                let a = u - u.floor();
                let b = v - v.floor();
                let index = vy * 4096;
                let pixel = |off: i32| index + ((ux + off) & 4095) as usize;
                let sample = |map: &[u8], off: i32, n: usize, channel: usize| {
                    let p = pixel(off) * n + channel;
                    let q = pixel(off + 1) * n + channel;
                    let row = |k: usize| map[p + k] as f32 * (1. - a) + map[q + k] as f32 * a;
                    row(0) * (1. - b) + row(4096 * n) * b
                };
                let light = xy_light + light_z * z;
                let day = (light * 1.3 + 0.09).clamp(0., 1.).sqrt();
                let amber = (1. - light.abs() * 6.).max(0.);
                let glint =
                    (dx * light_x + dy * light_y + z * (light_z + 1.)) / (2. + 2. * light_z).sqrt();
                let specular = glint.max(0.).powi(100);
                let city =
                    (sample(&self.lights, 0, 1, 0) * 0.012).sqrt() * (-light * 8.).clamp(0., 1.);
                let cloud = (((1. - mix) * sample(&self.clouds, shift, 1, 0)
                    + mix * sample(&self.clouds, shift + 1, 1, 0))
                    / 255.)
                    .powf(1.2)
                    .min(1.);
                let shadow = 1.
                    - 0.42
                        * ((1. - mix) * sample(&self.clouds, shift - 3, 1, 0)
                            + mix * sample(&self.clouds, shift - 2, 1, 0))
                        / 255.;
                let red = sample(&self.day, 0, 3, 0);
                let green = sample(&self.day, 0, 3, 1);
                let blue = sample(&self.day, 0, 3, 2);
                let water = ((blue - red) * 0.05).clamp(0., 1.);
                let velum = (1. - z).powi(4);
                let fog = (1. - z).powi(9) * limb;
                let scene = [blue * 0.89 + 36., green * 0.79 + 9., red * 0.64 + 4.];
                let sparkle = day * specular * water;
                let plume = velum * day + fog;
                for j in 0..3 {
                    let land = (scene[j] * shadow + sparkle * 125.) * (1. - cloud);
                    let air = cloud * [248., 247., 237.][j] * (1. - amber * 0.13);
                    let color = (land + air) * (0.018 + day * 0.92)
                        + city * [70., 172., 239.][j]
                        + [21., 9., 4.][j]
                        + [115., 66., 17.][j] * plume
                        + [200., 190., 166.][j] * fog
                        + amber * day * [0., 21., 42.][j];
                    p[j] = (color * gains + [13., 6., 3.][j] * (1. - gains)) as u8;
                }
            }
        }
    }
}
fn grid(c: &Canvas, cam: &Camera, t: f64) {
    let a = fade(t, 19., 32.);
    if a <= 0. {
        return;
    }
    for l in -18..18 {
        let k = l as f64 * 10.;
        for i in 0..2 {
            if i == 1 && k.abs() > 90. {
                continue;
            }
            let mut p = Vec::new();
            for j in -90..=90 {
                let jj = j as f64;
                let (lon, lat) = if i == 0 {
                    (k, jj)
                } else {
                    (cam.lon + jj * 2., k)
                };
                let (x, y, z) = cam.project(lon, lat, 1.012);
                if z <= 0. {
                    c.path(&p, 1.2, CYAN, 0.28 * a);
                    p.clear()
                } else {
                    p.push((x, y))
                }
            }
            c.path(&p, 1.2, CYAN, 0.28 * a);
        }
    }
}
fn flow(c: &Canvas, cam: &Camera, t: f64) {
    let a = fade(t, 14., 31.);
    if a <= 0. {
        return;
    }
    for i in 0..620 {
        let seed = rand(3 * i + 1);
        let lat0 = rand(3 * i + 2) * 132. - 66.;
        let lon0 = rand(3 * i + 3) * 360. - 180.;
        let age = (t * 0.62 + seed).fract();
        let mut p = Vec::with_capacity(9);
        for j in 0..9 {
            let s = t + j as f64 * 0.125;
            let lon = lon0 + s * (7. * ((lat0 - 43.) * PI / 46.).cos() + 2.);
            let lat = lat0 + 6. * (lon * 0.067 + lat0 * 0.032 - s * 0.07).sin();
            let (x, y, z) = cam.project(lon, lat, 1.01);
            if z > 0.05 && x > 755. {
                p.push((x, y))
            }
        }
        let intensity = a
            * (age * PI).sin()
            * (if t < 20. {
                1.
            } else {
                1. - 0.65 * smooth(t, 20., 22.)
            });
        c.path(&p, 2., WHITE, 0.56 * intensity);
        if let Some(&(x, y)) = p.last() {
            c.dot(x, y, 2.9, CYAN, 0.89 * intensity)
        }
    }
}
pub fn annotate(c: &Canvas, t: f64) {
    let cam = camera(t);
    if t < 14. {
        let a = fade(t, 5.6, 13.8);
        c.label(133., 344., a, "A WEATHER LABORATORY IN YOUR BROWSER");
        c.text(
            123.,
            486. + (1. - a) * 42.,
            HEAD,
            112.,
            WHITE,
            a,
            0.,
            "ATMOSFERA",
        );
        c.text(759., 486. + (1. - a) * 42., HEAD, 112., CYAN, a, 0., "-RS");
        let b = fade(t, 7.4, 13.8);
        c.text(133., 605., SANS, 54., WHITE, b, 0., "Predict the weather.");
        c.text(
            133.,
            678.,
            SANS,
            54.,
            GOLD,
            fade(t, 9., 13.8),
            0.,
            "Watch reality disagree.",
        );
    } else if t < 32. {
        flow(c, &cam, t);
        grid(c, &cam, t);
        let a = fade(t, 14., 20.5);
        c.label(117., 387., a, "01    /    THE ATLANTIC");
        c.title(110., 501., a, "Air in motion");
        c.text(
            117.,
            583.,
            SANS,
            39.,
            DIM,
            a,
            0.,
            "Wind carries heat and moisture.",
        );
        let a = fade(t, 20.5, 32.);
        c.label(117., 387., a, "02    /    NUMERICAL WEATHER PREDICTION");
        c.title(110., 501., a, "Cell by cell");
        c.text(
            117.,
            588.,
            SANS,
            40.,
            DIM,
            a,
            0.,
            "Temperature, pressure, wind.",
        );
        for i in 0..36 {
            let x = 122. + i as f64 * 14.;
            let v = (i as f64 * 0.2 - t * 2.2).cos();
            c.line(
                x,
                679.,
                x,
                679. - (v + 1.) * 15. - 6.,
                3.,
                CYAN,
                a * (0.4 + 0.3 * v),
            );
        }
        c.text(
            117.,
            941.,
            MONO,
            25.,
            DIM,
            fade(t, 14., 32.),
            0.,
            "ILLUSTRATIVE FLOW AND GRID   /   NASA EARTH MOSAIC",
        );
    } else if t < 39. {
        let a = fade(t, 32., 39.);
        let (x, y, _) = cam.project(-73.7781, 40.6413, 1.);
        c.glow(x, y, 75., GOLD, a);
        c.dot(x, y, 10., GOLD, a);
        let pulse = t.fract();
        c.ring(x, y, pulse * 92., 3., GOLD, a * (1. - pulse));
        c.path(
            &[
                (x - 13., y),
                (x - 98., y),
                (x - 214., y - 97.),
                (785., y - 97.),
            ],
            2.,
            GOLD,
            a,
        );
        c.label(117., 379., a, "03    /    NEW YORK CITY");
        c.title(110., 500., a, "Kennedy Airport");
        c.text(117., 592., MONO, 36., GOLD, a, 0., "40.64° N     73.78° W");
        c.text(117., 674., SANS, 37., WHITE, a, 0., "8 July 2024");
    } else {
        let a = fade(t, 128., 139.);
        c.label(117., 371., a, "06    /    THE NEXT EXPERIMENT");
        c.title(110., 491., a, "One place.");
        c.title(110., 585., a, "One day.");
        c.text(
            117.,
            700.,
            MONO,
            35.,
            CYAN,
            fade(t, 134., 139.),
            0.,
            "RUST   +   WEBASSEMBLY",
        );
        let b = fade(t, 139., 149.8);
        c.label(117., 365., b, "ATMOSFERA-RS");
        c.text(110., 486., HEAD, 69., WHITE, b, 0., "Predict the weather.");
        c.text(
            110.,
            585.,
            HEAD,
            69.,
            GOLD,
            fade(t, 141., 149.8),
            0.,
            "Watch reality disagree.",
        );
        c.text(
            117.,
            720.,
            SANS,
            35.,
            DIM,
            b,
            0.,
            "An AI-assisted experiment by Yoni Davidson",
        );
        c.text(
            117.,
            813.,
            MONO,
            24.,
            DIM,
            b,
            0.,
            "EARTH   NASA    ·    STATIONS   IOWA MESONET",
        );
        c.text(
            117.,
            853.,
            MONO,
            24.,
            DIM,
            b,
            0.,
            "VOICE   PIPER / LJ SPEECH    ·    SCORE   RUST",
        );
    }
}
