use crate::{data::*, model::*};
use serde::{Deserialize, Serialize};
pub fn circular(a: f64, b: f64) -> f64 {
    ((a - b + 180.).rem_euclid(360.) - 180.).abs()
}
#[derive(Clone, Copy, Default, Serialize, Deserialize, Debug)]
pub struct Loss {
    pub n: usize,
    pub abs: f64,
    pub square: f64,
    pub signed: f64,
}
impl Loss {
    pub fn add(&mut self, e: f64) {
        self.n += 1;
        self.abs += e.abs();
        self.square += e * e;
        self.signed += e
    }
    pub fn mae(self) -> Option<f64> {
        (self.n > 0).then(|| self.abs / self.n as f64)
    }
    pub fn rmse(self) -> Option<f64> {
        (self.n > 0).then(|| (self.square / self.n as f64).sqrt())
    }
    pub fn bias(self) -> Option<f64> {
        (self.n > 0).then(|| self.signed / self.n as f64)
    }
}
#[derive(Clone, Copy, Default, Serialize, Deserialize, Debug)]
pub struct Pair {
    pub base: Loss,
    pub model: Loss,
}
impl Pair {
    /// Pool matched hours, never station averages. Reject mismatched counts.
    pub fn pool(pairs: impl Iterator<Item = Pair>) -> Self {
        let mut total = Self::default();
        for pair in pairs.filter(|p| p.base.n == p.model.n && p.base.n > 0) {
            for (out, part) in [(&mut total.base, pair.base), (&mut total.model, pair.model)] {
                out.n += part.n;
                out.abs += part.abs;
                out.signed += part.signed;
                out.square += part.square;
            }
        }
        total
    }
    pub fn skill(self) -> Option<f64> {
        let b = self.base.mae()?;
        if b <= 0. {
            None
        } else {
            Some(1. - self.model.mae()? / b)
        }
    }
}
#[derive(Clone, Default, Serialize, Deserialize, Debug)]
pub struct Score {
    pub temp: Loss,
    pub reference: [Pair; 4],
    pub envelope: Loss,
    pub spread: Loss,
    pub angle: Loss,
    pub rain: Loss,
}
impl Score {
    pub fn add(&mut self, f: &Point, o: Obs, pro: Option<f64>) {
        let e = f.t - o.t;
        self.temp.add(e);
        for (r, b) in self
            .reference
            .iter_mut()
            .zip([Some(f.persistence), f.daily, f.climate, pro])
        {
            if let Some(v) = b {
                r.model.add(e);
                r.base.add(v - o.t)
            }
        }
        self.envelope
            .add(if o.t >= f.lo && o.t <= f.hi { 1. } else { 0. });
        self.spread.add(f.sigma);
        if let (Some(a), Some(b)) = (f.dir, o.dir) {
            if o.wind.unwrap_or_default() > 0.5 {
                self.angle.add(circular(a, b))
            }
        }
        if let (Some(p), Some(mm)) = (f.rain, o.mm) {
            self.rain.add(p - if mm >= 0.1 { 1. } else { 0. })
        }
    }
    pub fn brier(&self) -> Option<f64> {
        self.rain.rmse().map(|e| e * e)
    }
    pub fn compute(run: &Run, obs: &[Obs], pro: &[Obs], through: usize) -> Self {
        let mut score = Self::default();
        for f in run.points.iter().skip(1).take(through) {
            if let Some(o) = nearest(obs, f.at) {
                score.add(f, o, nearest(pro, f.at).map(|r| r.t))
            }
        }
        score
    }
}
