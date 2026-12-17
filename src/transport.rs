//! A separate frozen-wind demonstration, deliberately isolated from station verification.
//! Rows run north to south. The outside ring is held fixed at the initial values.
use crate::data::Obs;
pub fn advect(grid: &[Obs], lat: f64, minutes: usize) -> Option<Vec<f64>> {
    if grid.len() != 25 || minutes > 180 || lat.abs() > 85.0 {
        return None;
    }
    let mut t: Vec<_> = grid.iter().map(|o| o.t).collect();
    let mut winds = vec![];
    let dy = 22240.;
    let dx = dy * lat.to_radians().cos();
    let k = 500.;
    let mut max_rate: f64 = 0.;
    for o in grid {
        let speed = o.wind?;
        let a = if speed == 0. { 0. } else { o.dir?.to_radians() };
        let (east, south) = (-speed * a.sin(), speed * a.cos());
        let w = [
            (-east).max(0.) / dx + k / (dx * dx),
            east.max(0.) / dx + k / (dx * dx),
            (-south).max(0.) / dy + k / (dy * dy),
            south.max(0.) / dy + k / (dy * dy),
        ];
        max_rate = max_rate.max(w.iter().sum());
        winds.push(w);
    }
    if !max_rate.is_finite() || max_rate > 1. {
        return None;
    }
    let span = minutes as f64 * 60.;
    let n = ((span / 120.).max(span * max_rate / 0.8).ceil() as usize).max(1);
    let dt = span / n as f64;
    let mut next = t.clone();
    for _ in 0..n {
        for y in 1..4 {
            for x in 1..4 {
                let i = y * 5 + x;
                let q = [i + 1, i - 1, i + 5, i - 5];
                next[i] = t[i]
                    + dt * q
                        .iter()
                        .zip(winds[i])
                        .map(|(j, w)| w * (t[*j] - t[i]))
                        .sum::<f64>();
            }
        }
        std::mem::swap(&mut next, &mut t);
    }
    Some(t)
}
/// Classic dimensionless Lorenz 1963 system. Fixed-step RK4.
pub fn lorenz_step(state: [f64; 3], h: f64) -> [f64; 3] {
    let rhs = |[x, y, z]: [f64; 3]| [10. * (y - x), x * (28. - z) - y, x * y - 8. * z / 3.];
    let advance = |d: [f64; 3], f: f64| std::array::from_fn(|i| state[i] + h * f * d[i]);
    let a = rhs(state);
    let b = rhs(advance(a, 0.5));
    let c = rhs(advance(b, 0.5));
    let d = rhs(advance(c, 1.));
    std::array::from_fn(|i| state[i] + h * (a[i] + 2. * b[i] + 2. * c[i] + d[i]) / 6.)
}
