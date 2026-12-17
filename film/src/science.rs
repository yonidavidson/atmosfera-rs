//! Exact trace geometry from the public station replay. The only continuous
//! interpolations in the charts are the connectors and camera motion.
use crate::canvas::*;

type State = [f64; 3];
/// Move only the leading edge of the connector between two samples.
/// Dots and numeric readouts always correspond to complete hourly records.
fn trim_path(path: &mut [(f64, f64)], head: f64) {
    if path.len() < 2 || head.fract() == 0. {
        return;
    }
    let j = path.len() - 1;
    let (x, y) = path[j - 1];
    path[j] = (
        lerp(x, path[j].0, head.fract()),
        lerp(y, path[j].1, head.fract()),
    );
}
fn lorenz([x, y, z]: State) -> State {
    [10. * (y - x), x * (28. - z) - y, x * y - 8. * z / 3.]
}
fn add(x: State, y: State, w: f64) -> State {
    std::array::from_fn(|i| x[i] + w * y[i])
}
const STEP: f64 = 0.005;
fn integrate(mut u: State, dt: f64, count: usize) -> Vec<State> {
    let mut states = Vec::with_capacity(count + 1);
    states.push(u);
    for _ in 0..count {
        let a = lorenz(u);
        let b = lorenz(add(u, a, dt / 2.));
        let c = lorenz(add(u, b, dt / 2.));
        let d = lorenz(add(u, c, dt));
        u = std::array::from_fn(|i| u[i] + dt * (a[i] + 2. * b[i] + 2. * c[i] + d[i]) / 6.);
        states.push(u);
    }
    states
}
struct Record {
    prediction: f64,
    measured: f64,
    low: f64,
    high: f64,
}
pub struct Run {
    history: Vec<f64>,
    samples: Vec<Record>,
    orbits: [Vec<State>; 2],
}
impl Run {
    pub fn load() -> Self {
        let history: Vec<_> = include_str!("../before.csv")
            .lines()
            .skip(1)
            .enumerate()
            .map(|(i, line)| {
                let (lead, value) = line.split_once(',').unwrap();
                assert_eq!(lead.parse::<i32>().unwrap(), i as i32 - 48);
                value.parse::<f64>().unwrap()
            })
            .collect();
        let samples: Vec<_> = include_str!("../reveal.csv")
            .lines()
            .skip(1)
            .take(25)
            .enumerate()
            .map(|(i, line)| {
                let col: Vec<f64> = line.split(',').map(|v| v.parse().unwrap()).collect();
                assert_eq!(col[0], i as f64);
                assert!(col[3] <= col[1] && col[1] <= col[4]);
                Record {
                    prediction: col[1],
                    measured: col[2],
                    low: col[3],
                    high: col[4],
                }
            })
            .collect();
        assert_eq!(history.len(), 49);
        assert_eq!(samples.len(), 25);
        assert_eq!(history[48], samples[0].prediction);
        Self {
            history,
            samples,
            orbits: [1., 1.0001].map(|x| integrate([x, 1., 1.], STEP, 9000)),
        }
    }
    pub fn plot(&self, c: &Canvas, t: f64) {
        c.rect(0., 0., W as f64, H as f64, INK, 0.75);
        if t < 65. {
            self.history(c, t)
        } else if t < 84. {
            self.chaos(c, t)
        } else if t < 102. {
            self.ensemble(c, t)
        } else if t < 118.5 {
            self.reveal(c, t)
        } else {
            self.scores(c, t)
        }
    }
    fn history(&self, c: &Canvas, t: f64) {
        let a = fade(t, 39., 65.);
        c.label(
            118.,
            122.,
            a,
            "KJFK    /    AIR TEMPERATURE    /    8 JUL 2024",
        );
        c.title(111., 237., fade(t, 39., 49.), "The last 48 hours");
        c.title(111., 237., fade(t, 49., 55.7), "The same hour each day");
        c.title(111., 237., fade(t, 55.7, 65.), "A forecast for tomorrow");
        let x = |h: f64| 190. + (h + 48.) * 21.6;
        let y = |temp: f64| 770. - (temp - 20.) * 35.;
        for temp in [20, 23, 26, 29, 32] {
            let y = y(temp as f64);
            c.line(x(-48.), y, x(24.), y, 1.3, DIM, a * 0.23);
            c.text(153., y + 8., MONO, 28., DIM, a, 1., &format!("{temp}°"));
        }
        for hour in [-48, -36, -24, -12, 0, 12, 24] {
            let xx = x(hour as f64);
            let lab = if hour == 0 {
                "12:51 UTC".to_string()
            } else {
                format!("{hour:+} h")
            };
            c.text(
                xx,
                834.,
                MONO,
                28.,
                if hour == 0 { WHITE } else { DIM },
                a,
                0.5,
                &lab,
            );
            c.line(xx, 326., xx, 782., 1., DIM, a * 0.22);
        }
        let mut path = vec![];
        let sweep = 48. * ramp(t, 39.2, 44.);
        for (n, &temp) in self.history[..=sweep.ceil() as usize].iter().enumerate() {
            let b = smooth(t, 39.2 + n as f64 * 0.1, 39.5 + n as f64 * 0.1) * a;
            let point = (x(n as f64 - 48.), y(temp));
            path.push(point);
            c.dot(point.0, point.1, 5.6, GOLD, b);
        }
        trim_path(&mut path, sweep);
        c.path(&path, 3.8, GOLD, a * 0.91);
        if let Some(&(xx, yy)) = path.last() {
            c.glow(xx, yy, 44., GOLD, a);
            c.dot(xx, yy, 9., GOLD, a);
            c.line(xx, 315., xx, 785., 2., WHITE, 0.66 * a);
            if t > 44. {
                c.text(
                    1759.,
                    219.,
                    MONO,
                    50.,
                    GOLD,
                    fade(t, 44., 49.),
                    1.,
                    &format!("{:.1} °C", self.history[48]),
                );
                c.text(
                    x(12.),
                    557.,
                    MONO,
                    29.,
                    DIM,
                    fade(t, 43.5, 56.5),
                    0.5,
                    "WITHHELD",
                );
            }
        }
        for i in 0..3 {
            let n = i * 24;
            let highlight = fade(t, 49.6 + i as f64 * 1.28, 55.7);
            let p = (x(n as f64 - 48.), y(self.history[n]));
            c.line(p.0, 325., p.0, 780., 3., GOLD, 0.7 * highlight);
            c.glow(p.0, p.1, 62., GOLD, 0.75 * highlight);
            c.ring(p.0, p.1, 21. + (t * 4.).sin() * 3., 3., WHITE, highlight);
            let (dx, dy) = match i {
                0 => (55., -17.),
                1 => (-17., -96.),
                _ => (29., -30.),
            };
            c.text(
                p.0 + dx,
                p.1 + dy,
                MONO,
                31.,
                WHITE,
                highlight,
                if i == 1 { 1. } else { 0. },
                &format!("{:.1} °C", self.history[n]),
            );
        }
        let mut prediction = vec![];
        let sweep = 24. * ramp(t, 56., 62.48);
        for (h, row) in self.samples[..=sweep.ceil() as usize].iter().enumerate() {
            if t > 56. {
                prediction.push((x(h as f64), y(row.prediction)))
            }
        }
        trim_path(&mut prediction, sweep);
        c.path(&prediction, 5., CYAN, a);
        if let Some(&(xx, yy)) = prediction.last() {
            c.glow(xx, yy, 44., CYAN, a);
            c.dot(xx, yy, 8., CYAN, a);
        }
        c.text(
            118.,
            911.,
            SANS,
            31.,
            DIM,
            fade(t, 39., 49.),
            0.,
            "Station reports from the Iowa Environmental Mesonet",
        );
        c.text(
            118.,
            911.,
            SANS,
            31.,
            DIM,
            fade(t, 49., 55.7),
            0.,
            "The model learns an hourly pattern from up to seven days of station reports.",
        );
        c.text(
            118.,
            911.,
            SANS,
            31.,
            DIM,
            fade(t, 55.7, 65.),
            0.,
            "Wind transport uses neighboring reports from LaGuardia and Newark.",
        );
        c.text(
            1759.,
            219.,
            MONO,
            39.,
            CYAN,
            fade(t, 56., 65.),
            1.,
            "24 H  /  CONTROL",
        );
    }
    fn chaos(&self, c: &Canvas, t: f64) {
        let a = fade(t, 65., 84.);
        c.label(116., 149., a, "04    /    THE BUTTERFLY EFFECT");
        c.title(110., 273., a, "Two paths");
        c.text(117., 357., SANS, 40., DIM, a, 0., "One tiny difference.");
        let elapsed = 42. * ramp(t, 65.4, 83.9);
        let n = (elapsed * 200.) as usize;
        let angle = -0.56 + 0.79 * ramp(t, 65., 84.);
        let project = |[x, y, z]: State| {
            let (s, co) = angle.sin_cos();
            (
                1292. + (co * x - s * y) * 21.5,
                987. - z * 18.2 + (s * x + co * y) * 1.75,
            )
        };
        for r in [1., 2., 3., 4.] {
            c.ring(1292., 508., 121. * r, 1., DIM, 0.13 * a);
        }
        c.line(765., 508., 1819., 508., 1., DIM, 0.14 * a);
        c.line(1292., 44., 1292., 968., 1., DIM, 0.14 * a);
        for (j, path) in self.orbits.iter().enumerate() {
            let color = if j == 0 { CYAN } else { GOLD };
            let pts: Vec<_> = path[..=n].iter().copied().map(project).collect();
            let p = pts[n];
            if j == 0 {
                c.path(&pts, 2., color, a * 0.41)
            } else {
                c.path(&pts, 1.25, color, a * 0.41)
            }
            for k in 0..18 {
                let end = n.saturating_sub(k * 10);
                if end == 0 {
                    break;
                }
                let alpha = (1. - k as f64 / 18.).powi(2) * a;
                c.path(&pts[end.saturating_sub(10)..=end], 5., color, alpha);
                c.path(&pts[end.saturating_sub(10)..=end], 18., color, 0.14 * alpha);
            }
            c.glow(p.0, p.1, 50., color, a);
            c.dot(p.0, p.1, 10., color, a);
            c.dot(p.0, p.1, 4., WHITE, a);
            let y = 497. + j as f64 * 69.;
            c.dot(128., y - 12., 9., color, a);
            c.text(
                163.,
                y,
                MONO,
                36.,
                color,
                a,
                0.,
                &format!("x(0)  =  {:.4}", path[0][0]),
            );
        }
        let diff = add(self.orbits[0][n], self.orbits[1][n], -1.);
        let dist = diff.iter().map(|x| x * x).sum::<f64>().sqrt();
        c.text(117., 720., MONO, 29., DIM, a, 0., "STATE SEPARATION");
        c.text(114., 800., MONO, 55., WHITE, a, 0., &format!("{dist:.5}"));
        c.text(
            117.,
            920.,
            MONO,
            26.,
            DIM,
            a,
            0.,
            "LORENZ 1963   /   DIMENSIONLESS",
        );
        c.text(
            117.,
            963.,
            SANS,
            28.,
            DIM,
            a,
            0.,
            "An idealized model of convection",
        );
    }
    fn ensemble(&self, c: &Canvas, t: f64) {
        let a = fade(t, 84., 102.);
        c.label(117., 126., a, "05    /    KJFK    /    INITIAL CONDITIONS");
        c.title(111., 235., a, "Seventeen forecasts");
        let x = |h: f64| 310. + h * 58.;
        let y = |d: f64| 557. - d * 1900.;
        let b = fade(t, 88., 102.);
        for d in [-0.10, -0.05, 0., 0.05, 0.10] {
            c.text(
                277.,
                y(d) + 10.,
                MONO,
                30.,
                DIM,
                b,
                1.,
                &format!("{d:+.2} °C"),
            );
            c.line(x(0.), y(d), x(24.), y(d), 1.2, DIM, 0.27 * b);
        }
        for h in [0., 6., 12., 18., 24.] {
            c.text(x(h), 816., MONO, 29., DIM, b, 0.5, &format!("{h:.0} h"));
            c.line(x(h), 345., x(h), 773., 1., DIM, 0.21 * b);
        }
        let head = 24. * smooth(t, 88.7, 95.8);
        let n = head.floor() as usize;
        let mut lower = vec![];
        let mut upper = vec![];
        for (h, row) in self.samples[..=head.ceil() as usize].iter().enumerate() {
            lower.push((x(h as f64), y(row.low - row.prediction)));
            upper.push((x(h as f64), y(row.high - row.prediction)));
        }
        trim_path(&mut lower, head);
        trim_path(&mut upper, head);
        let end = lower.last().unwrap();
        c.line(end.0, upper.last().unwrap().1, end.0, end.1, 4., GOLD, b);
        c.path(&lower, 3.6, CYAN, b);
        c.path(&upper, 3.6, CYAN, b);
        lower.extend(upper.iter().copied().rev());
        c.path(&lower, 0., CYAN, b * 0.28);
        c.line(x(0.), y(0.), x(24.), y(0.), 3., WHITE, b);
        c.text(
            117.,
            905.,
            SANS,
            34.,
            DIM,
            b,
            0.,
            "Minimum and maximum temperature relative to the control run",
        );
        let row = &self.samples[n];
        c.text(
            1760.,
            188.,
            MONO,
            28.,
            DIM,
            b,
            1.,
            &format!("RANGE  /  +{n} H"),
        );
        c.text(
            1760.,
            248.,
            MONO,
            48.,
            GOLD,
            b,
            1.,
            &format!("{:.3} °C", row.high - row.low),
        );
        for (i, (title, val)) in [
            ("Temperature", "±0.1 °C"),
            ("Pressure", "±0.5 hPa"),
            ("Humidity", "±1 pp"),
            ("Wind direction", "±1°"),
        ]
        .iter()
        .enumerate()
        {
            let p = fade(t, 84. + i as f64 * 0.42, 88.4);
            let xx = 307. + i as f64 * 424.;
            c.text(xx, 476., SANS, 37., DIM, p, 0.5, title);
            c.text(xx, 582. + 30. * (1. - p), HEAD, 73., CYAN, p, 0.5, val);
            c.line(xx - 86., 652., xx + 86., 652., 2., CYAN, p * 0.5);
        }
        c.text(
            960.,
            814.,
            MONO,
            31.,
            WHITE,
            fade(t, 85.4, 88.4),
            0.5,
            "1 CONTROL    +    16 COMBINATIONS",
        );
    }
    fn reveal(&self, c: &Canvas, t: f64) {
        let a = fade(t, 102., 118.5);
        c.label(
            117.,
            110.,
            a,
            "KJFK    /    24-HOUR REPLAY    /    8–9 JUL 2024",
        );
        c.title(110., 223., a, "What happened?");
        let x = |h: f64| 185. + h * 64.;
        let y = |v: f64| 784. - (v - 20.) * 37.;
        for v in [20, 23, 26, 29, 32] {
            c.line(x(0.), y(v as f64), x(24.), y(v as f64), 1.3, DIM, a * 0.26);
            c.text(
                156.,
                y(v as f64) + 10.,
                MONO,
                30.,
                DIM,
                a,
                1.,
                &format!("{v}°"),
            );
        }
        for h in [0., 4., 8., 12., 16., 20., 24.] {
            c.line(x(h), 318., x(h), 784., 1., DIM, a * 0.18);
            c.text(x(h), 838., MONO, 29., DIM, a, 0.5, &format!("+{h:.0} h"));
        }
        let n = if t < 107.8 {
            1
        } else if t < 110.8 {
            1 + (10. * smooth(t, 108., 110.8)).round() as usize
        } else if t < 112.4 {
            11
        } else {
            11 + (13. * smooth(t, 112.4, 115.)).round() as usize
        };
        let trail: Vec<_> = self
            .samples
            .iter()
            .enumerate()
            .map(|(i, r)| (x(i as f64), y(r.prediction)))
            .collect();
        c.path(&trail, 18., CYAN, 0.075 * a);
        c.path(&trail, 5.5, CYAN, a);
        c.text(1270., 166., MONO, 32., CYAN, a, 0., "FORECAST");
        c.text(1270., 226., MONO, 32., GOLD, a, 0., "MEASURED");
        let b = fade(t, 103.5, 118.5);
        for (h, row) in self.samples[..=n].iter().enumerate() {
            let xx = x(h as f64);
            let yy = y(row.measured);
            c.line(
                xx,
                y(row.prediction),
                xx,
                yy,
                3.,
                if n == h { WHITE } else { GOLD },
                if n == h { b } else { 0.41 * b },
            );
            c.dot(xx, yy, 10., INK, b);
            c.dot(xx, yy, 7.6, GOLD, b);
            if h == n {
                c.dot(xx, y(row.prediction), 9., CYAN, b);
                c.glow(xx, yy, 52., GOLD, b);
                c.ring(xx, yy, 17. + 3. * (6. * t).sin(), 2., GOLD, b);
                c.text(
                    1740.,
                    166.,
                    MONO,
                    39.,
                    CYAN,
                    b,
                    1.,
                    &format!("{:.1} °C", row.prediction),
                );
                c.text(
                    1740.,
                    226.,
                    MONO,
                    39.,
                    GOLD,
                    b,
                    1.,
                    &format!("{:.1} °C", row.measured),
                );
                c.text(
                    117.,
                    927.,
                    MONO,
                    33.,
                    WHITE,
                    fade(t, 104., 115.),
                    0.,
                    &format!(
                        "+{h} H    /    FORECAST MINUS MEASURED   {:+.2} °C",
                        row.prediction - row.measured
                    ),
                );
            }
        }
        c.text(
            117.,
            927.,
            MONO,
            33.,
            GOLD,
            fade(t, 115., 118.5),
            0.,
            "0 OF 24 READINGS INSIDE THE ENSEMBLE RANGE",
        );
    }
    fn scores(&self, c: &Canvas, t: f64) {
        let a = fade(t, 118.5, 128.);
        c.label(117., 130., a, "KJFK    /    MEAN ABSOLUTE ERROR");
        c.title(110., 249., a, "Did we beat a simple guess?");
        for (i, (lab, col)) in [
            ("ATMOSFERA-RS", CYAN),
            ("No change since the first reading", GOLD),
        ]
        .iter()
        .enumerate()
        {
            let mae = self.samples[1..]
                .iter()
                .map(|r| {
                    let f = if i == 0 {
                        r.prediction
                    } else {
                        self.samples[0].measured
                    };
                    (f - r.measured).abs()
                })
                .sum::<f64>()
                / 24.;
            let b = smooth(t, 118.7 + i as f64 * 3.5, 120.6 + i as f64 * 3.5);
            let y = 458. + i as f64 * 214.;
            c.text(117., y - 55., SANS, 42., WHITE, a, 0., lab);
            c.rect(119., y, 1620., 42., DIM, 0.07 * a);
            c.rect(119., y, mae * 316. * b, 42., *col, a);
            c.text(
                119. + mae * 316. * b + 34.,
                y + 40.,
                MONO,
                54.,
                *col,
                a * b,
                0.,
                &format!("{mae:.2} °C"),
            );
        }
        c.text(
            117.,
            868.,
            SANS,
            34.,
            DIM,
            a,
            0.,
            "24 hourly pairs from one replay. Smaller errors are better.",
        );
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn replay_matches_script() {
        let r = Run::load();
        assert!((r.samples[1].prediction - r.samples[1].measured + 0.47).abs() < 0.005);
        assert!(r.samples[1..]
            .iter()
            .all(|s| s.measured < s.low || s.measured > s.high));
        assert!((r.samples[11].prediction - r.samples[11].measured - 3.08).abs() < 0.005);
        assert!((r.samples[24].high - r.samples[24].low - 0.04).abs() < 0.005);
        let mae = |f: fn(&Record) -> f64| {
            r.samples[1..]
                .iter()
                .map(|s| (f(s) - s.measured).abs())
                .sum::<f64>()
                / 24.
        };
        assert!((mae(|s| s.prediction) - 1.30).abs() < 0.005);
        assert!((mae(|_| 29.444444444444443) - 4.30).abs() < 0.005);
    }
    #[test]
    fn lorenz_stationary_origin() {
        assert!(integrate([0.; 3], STEP, 9000).iter().all(|&s| s == [0.; 3]));
    }
    #[test]
    fn lorenz_step_halving() {
        // Verify fourth-order convergence in a short window. After the
        // trajectories diverge, pointwise long-time agreement is inappropriate.
        let end = |n| integrate([1.; 3], 0.1 / n as f64, n)[n];
        let distance = |a, b| add(a, b, -1.).iter().map(|x| x * x).sum::<f64>().sqrt();
        let [a, b, c] = [20, 40, 80].map(end);
        let ratio = distance(a, b) / distance(b, c);
        assert!((14.0..19.0).contains(&ratio), "halving ratio {ratio}");
        assert!(distance(a, c) < 0.00001);
    }
}
