//! A damped local anomaly model, with a short-lived horizontal transport term.
use crate::data::*;
use serde::{Deserialize, Serialize};
#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq)]
pub struct Params {
    pub temp: f64,
    pub pressure: f64,
    pub humidity: f64,
    pub angle: f64,
    pub memory: f64,
    pub transport: f64,
}
impl Default for Params {
    fn default() -> Self {
        Self {
            temp: 0.1,
            pressure: 0.5,
            humidity: 1.,
            angle: 1.,
            memory: 15.,
            transport: 0.35,
        }
    }
}
#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq)]
pub struct Neighbor {
    pub east: f64,
    pub north: f64,
    pub obs: Obs,
}
impl Neighbor {
    pub fn new(a: &Site, b: &Site, obs: Obs) -> Self {
        Self {
            east: 111.2 * ((b.2 - a.2 + 540.).rem_euclid(360.) - 180.) * a.1.to_radians().cos(),
            north: 111.2 * (b.1 - a.1),
            obs,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Point {
    pub at: i64,
    pub t: f64,
    pub members: Vec<f64>,
    pub lo: f64,
    pub hi: f64,
    pub sigma: f64,
    pub p: Option<f64>,
    pub rh: Option<f64>,
    pub wind: Option<f64>,
    pub dir: Option<f64>,
    pub rain: Option<f64>,
    pub persistence: f64,
    pub daily: Option<f64>,
    pub climate: Option<f64>,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Run {
    pub initial: Obs,
    pub params: Params,
    pub gradient: [f64; 2],
    pub points: Vec<Point>,
}
pub fn humidity(t: f64, td: f64) -> f64 {
    let sat = |x: f64| 17.625 * x / (243.04 + x);
    (100. * (sat(td) - sat(t)).exp()).clamp(0., 100.)
}
fn avg(it: impl Iterator<Item = f64>) -> Option<f64> {
    let (s, n) = it.fold((0., 0), |(s, n), x| (s + x, n + 1));
    (n > 0).then(|| s / n as f64)
}
fn uv(o: &Obs) -> Option<(f64, f64)> {
    let a = o.dir?.to_radians();
    Some((-o.wind? * a.sin(), -o.wind? * a.cos()))
}
// Penalized local plane, in degrees Celsius per km.
fn gradient(obs: Obs, near: &[Neighbor]) -> [f64; 2] {
    let (mut xx, mut xy, mut yy, mut xt, mut yt) = (400., 0., 400., 0., 0.);
    for n in near
        .iter()
        .filter(|n| n.obs.at <= obs.at && obs.at - n.obs.at <= 3600)
    {
        let (x, y) = (n.east, n.north);
        let r = x.hypot(y);
        if !(2.0..=120.).contains(&r) {
            continue;
        }
        let delta = (n.obs.t - obs.t).clamp(-6., 6.);
        let w = 1. / (1. + (r / 50.).powi(2));
        xx += w * x * x;
        xy += w * x * y;
        yy += w * y * y;
        xt += w * x * delta;
        yt += w * y * delta;
    }
    let det = xx * yy - xy * xy;
    [(yy * xt - xy * yt) / det, (xx * yt - xy * xt) / det]
}
fn temperature_profile(hist: &[Obs], t0: i64, mean: f64) -> [f64; 24] {
    let mut profile = [mean; 24];
    for (i, v) in profile.iter_mut().enumerate() {
        let mut total = 0.;
        let mut weight = 0.;
        for o in hist.iter().filter(|o| o.at < t0) {
            let d = ((o.at - t0).div_euclid(3600) - i as i64).rem_euclid(24);
            let w = match d.min(24 - d) {
                0 => 1.,
                1 => 0.45,
                _ => 0.,
            };
            total += o.t * w;
            weight += w;
        }
        if weight > 0. {
            *v = total / weight
        }
    }
    profile
}

/// Additive explanation of the unperturbed temperature, in degrees Celsius.
/// The remainder groups the short-term trend, transport and moisture/pressure
/// corrections. Derive it from the stored output without reissuing a forecast.
#[derive(Debug, Clone, Copy)]
pub struct TemperatureBreakdown {
    pub daily: f64,
    pub retained: f64,
    pub adjustments: f64,
    pub samples: usize,
}
pub fn explain_temperature(
    history: &[Obs],
    run: &Run,
    lead: usize,
) -> Option<TemperatureBreakdown> {
    let point = run.points.get(lead)?;
    let t0 = run.initial.at;
    let hist: Vec<_> = history
        .iter()
        .copied()
        .filter(|o| o.at <= t0 && o.at > t0 - 168 * 3600)
        .collect();
    let cycle = temperature_profile(&hist, t0, avg(hist.iter().map(|o| o.t))?);
    let daily = cycle[lead % 24];
    let retained = (run.initial.t - cycle[0]) * (-(lead as f64) / run.params.memory).exp();
    Some(TemperatureBreakdown {
        daily,
        retained,
        adjustments: point.t - (daily + retained),
        samples: hist.len(),
    })
}

/// Only samples through the specified cutoff enter the fit. References and
/// targets are attached downstream. No random number generator is involved.
pub fn forecast(
    history: &[Obs],
    neighbors: &[Neighbor],
    cut: i64,
    horizon: usize,
    cfg: Params,
    clim: &Normals,
    id: &str,
) -> Result<Run, &'static str> {
    forecast_size::<17>(history, neighbors, cut, horizon, cfg, clim, id)
}
/// Use smaller subsets for timing experiments. The first trajectory is always the control.
pub fn forecast_size<const N: usize>(
    history: &[Obs],
    neighbors: &[Neighbor],
    cut: i64,
    horizon: usize,
    cfg: Params,
    clim: &Normals,
    id: &str,
) -> Result<Run, &'static str> {
    if !(1..=17).contains(&N) {
        return Err("Invalid ensemble size");
    }
    if horizon == 0
        || horizon > 72
        || !(2.0..=72.).contains(&cfg.memory)
        || !(0.0..=1.).contains(&cfg.transport)
        || [cfg.temp, cfg.pressure, cfg.humidity, cfg.angle]
            .iter()
            .any(|x| !(0.0..=10.).contains(x))
    {
        return Err("Invalid run settings");
    }
    let initial = *history
        .iter()
        .filter(|o| o.at <= cut)
        .max_by_key(|o| o.at)
        .ok_or("No report before cutoff")?;
    let t0 = initial.at;
    if cut - t0 > 10800 {
        return Err("Latest report is over three hours old");
    }
    let hist: Vec<_> = history
        .iter()
        .copied()
        .filter(|o| o.at <= t0 && o.at > t0 - 168 * 3600)
        .collect();
    if hist.len() < 24 || hist.iter().any(|o| !o.t.is_finite()) {
        return Err("Need at least 24 valid reports in the preceding week");
    }
    let mean = avg(hist.iter().map(|o| o.t)).unwrap();
    let profile = temperature_profile(&hist, t0, mean);
    let tendency = nearest(&hist, t0 - 10800);
    let slope = tendency
        .map(|o| ((initial.t - o.t - profile[0] + profile[21]) / 3.).clamp(-1.25, 1.25))
        .unwrap_or_default();
    let dp = initial
        .p
        .zip(tendency.and_then(|o| o.p))
        .map(|(a, b)| ((a - b) / 3.).clamp(-2., 2.))
        .unwrap_or(0.);
    let mp = avg(hist.iter().filter_map(|o| o.p));
    let dew = avg(hist.iter().filter_map(|o| o.td));
    let mean_wind = avg(hist.iter().filter_map(|o| uv(o).map(|x| x.0)))
        .zip(avg(hist.iter().filter_map(|o| uv(o).map(|x| x.1))));
    let prior = avg(hist
        .iter()
        .filter_map(|o| o.mm.map(|mm| if mm >= 0.1 { 1. } else { 0. })));
    let g = gradient(initial, neighbors);
    let mut points = Vec::with_capacity(horizon + 1);
    for h in 0..=horizon {
        let x = h as f64;
        let decay = (-x / cfg.memory).exp();
        let short = (-x / 3.).exp();
        let at = t0 + h as i64 * 3600;
        let mut members = vec![];
        for m in 0..N {
            let sign = |bit: usize| {
                if m == 0 {
                    0.
                } else if (m - 1) & bit == 0 {
                    -1.
                } else {
                    1.
                }
            };
            let a = (initial.dir.unwrap_or(0.) + sign(8) * cfg.angle).to_radians();
            let adv = if initial.dir.is_some() {
                (3.6 * initial.wind.unwrap_or_default() * (a.sin() * g[0] + a.cos() * g[1]))
                    .clamp(-1., 1.)
            } else {
                0.
            };
            // Small state-dependent damping. Moist air reduces the daily excursion.
            let humid = initial
                .rh
                .map(|v| ((v + sign(4) * cfg.humidity).clamp(0., 100.) - 65.) / 100.)
                .unwrap_or(0.);
            let pressure = initial
                .p
                .zip(mp)
                .map(|(p, mean)| ((p + sign(2) * cfg.pressure - mean) / 20.).clamp(-1., 1.))
                .unwrap_or(0.);
            let excursion = profile[h % 24] - profile[0];
            let t = profile[h % 24]
                + (initial.t + cfg.temp * sign(1) - profile[0]) * decay
                + x * short * (0.55 * slope + cfg.transport * adv)
                + excursion * decay * (0.08 * pressure - 0.15 * humid);
            members.push(t)
        }
        let t = members[0];
        let lo = members.iter().copied().fold(f64::INFINITY, f64::min);
        let hi = members.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let mu = avg(members.iter().copied()).unwrap();
        let sigma = avg(members.iter().map(|m| (m - mu).powi(2)))
            .unwrap()
            .sqrt();
        let p = initial
            .p
            .zip(mp)
            .map(|(v, mean)| mean + (v - mean) * (-x / 30.).exp() + dp * x * (-x / 6.).exp());
        let rh = initial
            .td
            .zip(dew)
            .map(|(d, b)| humidity(t, b + (d - b) * decay));
        let rain = prior.zip(rh).map(|(p, r)| {
            let hazard = 1. / (1. + (-((r - 95.) / 6. - dp * short)).exp());
            (p + (hazard - p) * decay).clamp(0., 1.)
        });
        let w = uv(&initial)
            .zip(mean_wind)
            .map(|((u, v), (a, b))| (a + (u - a) * decay, b + (v - b) * decay));
        let wind = w.map(|(u, v)| u.hypot(v));
        let dir = w
            .filter(|(u, v)| u.hypot(*v) > 0.5)
            .map(|(u, v)| (-u).atan2(-v).to_degrees().rem_euclid(360.));
        let daily = nearest(&hist, t0 - ((24 - h % 24) % 24) as i64 * 3600).map(|o| o.t);
        points.push(Point {
            at,
            t,
            members,
            lo,
            hi,
            sigma,
            p,
            rh,
            rain,
            wind,
            dir,
            persistence: initial.t,
            daily,
            climate: normal(clim, id, at),
        });
    }
    Ok(Run {
        initial,
        params: cfg,
        gradient: g,
        points,
    })
}
