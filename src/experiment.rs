//! Persisted, self-contained laboratory records shared by the browser and CLI.
use crate::{data::*, model::*};
use serde::{Deserialize, Serialize};
#[derive(Clone, Serialize, Deserialize)]
pub struct Experiment {
    pub site: Site,
    pub horizon: usize,
    pub neighbor_ids: Vec<String>,
    pub name: String,
    pub lat: f64,
    pub lon: f64,
    pub history: Vec<Obs>,
    pub neighbors: Vec<Neighbor>,
    pub cut: i64,
    pub issued: i64,
    pub replay: bool,
    pub modeled: bool,
    pub professional: Vec<Obs>,
    pub observed: Vec<Obs>,
    pub run: Run,
}
impl Experiment {
    pub fn extend(&mut self, data: &[Obs], through: i64) {
        for f in self.run.points.iter().skip(1) {
            if !self.replay && f.at - 1800 <= self.issued {
                continue;
            }
            if nearest(&self.observed, f.at).is_none() {
                if let Some(o) = nearest(data, f.at).filter(|o| o.at <= through && o.at > self.cut)
                {
                    self.observed.push(o)
                }
            }
        }
        self.observed.sort_by_key(|o| o.at)
    }
    pub fn csv(&self) -> String {
        let mut s=String::from("lead_h,valid_utc,forecast_c,report_utc,reference_c,minimum_c,maximum_c,spread_c,persistence_c,repeat_c,climate_c,gfs_c,pressure_hpa,rh_pct,speed_ms,wind_from_deg,wet_probability");
        for i in 0..17 {
            s += &format!(",trajectory_{i}_c")
        }
        s.push('\n');
        for (i, f) in self.run.points.iter().take(self.horizon + 1).enumerate() {
            let actual = if i == 0 {
                Some(self.run.initial)
            } else {
                nearest(&self.observed, f.at)
            };
            s += &format!(
                "{i},{},{},{}",
                stamp(f.at),
                f.t,
                actual.map(|o| stamp(o.at)).unwrap_or_default()
            );
            for v in [
                actual.map(|o| o.t),
                Some(f.lo),
                Some(f.hi),
                Some(f.sigma),
                Some(f.persistence),
                f.daily,
                f.climate,
                nearest(&self.professional, f.at).map(|o| o.t),
                f.p,
                f.rh,
                f.wind,
                f.dir,
                f.rain,
            ]
            .into_iter()
            .chain(f.members.iter().copied().map(Some))
            {
                s.push(',');
                if let Some(x) = v {
                    s += &x.to_string()
                }
            }
            s.push('\n');
        }
        s
    }
}
pub fn time_loop<const N: usize>(
    history: &[Obs],
    neighbors: &[Neighbor],
    cut: i64,
    n: usize,
) -> f64 {
    let norm = Normals::new();
    let mut sum = 0.;
    for _ in 0..n {
        let r = std::hint::black_box(forecast_size::<N>(
            std::hint::black_box(history),
            neighbors,
            cut,
            72,
            Params::default(),
            &norm,
            "",
        ))
        .unwrap();
        sum += r.points[72].hi;
    }
    sum
}
