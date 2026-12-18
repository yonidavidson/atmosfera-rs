use atmosfera::{data::*, experiment::Experiment, model::*, score::*, transport::*};
use std::fs;
fn sample(id: &str) -> Vec<Obs> {
    metar(
        id,
        &fs::read_to_string(format!("web/data/{id}.csv")).unwrap(),
    )
}
fn demo() -> (Vec<Obs>, Vec<Neighbor>) {
    let sites = stations(&fs::read_to_string("web/data/stations.json").unwrap());
    let station = |id: &str| sites.iter().find(|s| s.0 == id).unwrap();
    (
        sample("JFK"),
        ["EWR", "LGA"]
            .into_iter()
            .map(|id| {
                Neighbor::new(
                    station("JFK"),
                    station(id),
                    sample(id).into_iter().rfind(|o| o.at <= DEMO).unwrap(),
                )
            })
            .collect(),
    )
}
fn run(input: &[Obs], near: &[Neighbor]) -> Run {
    forecast(
        input,
        near,
        DEMO,
        72,
        Params::default(),
        &Normals::new(),
        "JFK",
    )
    .unwrap()
}
#[test]
fn causality() {
    let (mut v, mut n) = demo();
    let base = run(&v, &n);
    for o in v.iter_mut().filter(|o| o.at > DEMO) {
        o.t = 4000.;
        o.dir = Some(-10.);
        o.rh = None
    }
    n.push(Neighbor {
        east: 10.,
        north: 10.,
        obs: Obs {
            at: DEMO + 1,
            t: -120.,
            ..Default::default()
        },
    });
    assert_eq!(base, run(&v, &n));
    v.retain(|o| o.at <= DEMO);
    assert_eq!(base, run(&v, &n));
}
#[test]
fn film_regression() {
    let (v, n) = demo();
    let r = run(&v, &n);
    let s = Score::compute(&r, &v, &[], 24);
    assert_eq!(s.temp.n, 24);
    assert_eq!(s.envelope.mae(), Some(0.));
    assert!((s.temp.mae().unwrap() - 1.2994635776367383).abs() < 1e-9);
    assert!((s.reference[0].base.mae().unwrap() - 4.300925925925925).abs() < 1e-9);
    assert!(s.reference[1].skill().unwrap() < 0.);
    assert_eq!(s.reference[3].skill(), None);
    for line in include_str!("../film/reveal.csv").lines().skip(1) {
        let xs: Vec<f64> = line.split(',').map(|x| x.parse().unwrap()).collect();
        let f = &r.points[xs[0] as usize];
        assert!(
            (f.t - xs[1]).abs() < 1e-10
                && (f.hi - xs[4]).abs() < 1e-10
                && (f.lo - xs[3]).abs() < 1e-10
        );
        assert_eq!(nearest(&v, f.at).unwrap().t, xs[2]);
    }
}
#[test]
fn all_sites_and_settings() {
    let norm = serde_json::from_slice(&fs::read("web/data/normal.json").unwrap()).unwrap();
    for (id, _, _, _) in NETWORK {
        let v = sample(id);
        for day in -3..=3 {
            if id == "LLHA" && day == -2 {
                assert_eq!(
                    forecast(
                        &v,
                        &[],
                        DEMO + day * 86400,
                        72,
                        Params::default(),
                        &norm,
                        id
                    )
                    .unwrap_err(),
                    "Latest report is over three hours old"
                );
                continue;
            }
            for memory in [2., 15., 48.] {
                let r = forecast(
                    &v,
                    &[],
                    DEMO + day * 86400,
                    72,
                    Params {
                        memory,
                        ..Default::default()
                    },
                    &norm,
                    id,
                )
                .unwrap();
                assert!((r.points[0].t - r.initial.t).abs() < 1e-10);
                for p in r.points {
                    assert!(p.t.is_finite() && p.lo <= p.t && p.t <= p.hi && p.sigma.is_finite());
                    assert!(p.rain.is_none_or(|n| (0.0..=1.).contains(&n)));
                    assert!(p.rh.is_none_or(|v| (0.0..=100.).contains(&v)));
                    assert_eq!(p.members.len(), 17)
                }
            }
        }
    }
}
#[test]
fn zero_perturbation() {
    let (v, n) = demo();
    let r = forecast(
        &v,
        &n,
        DEMO,
        72,
        Params {
            temp: 0.,
            pressure: 0.,
            humidity: 0.,
            angle: 0.,
            ..Default::default()
        },
        &Normals::new(),
        "JFK",
    )
    .unwrap();
    assert!(r.points.iter().all(|p| p.lo == p.hi && p.sigma < 1e-12));
}
#[test]
fn rejects_stale_or_invalid() {
    let (v, _) = demo();
    for (cut, h) in [(DEMO, 0), (DEMO, 73), (DEMO + 864000, 1), (0, 1)] {
        assert!(forecast(&v, &[], cut, h, Params::default(), &Normals::new(), "JFK").is_err())
    }
}
#[test]
fn missing_is_not_zero() {
    let raw="station,valid,tmpf,dwpf,relh,drct,sknt,p01i,alti,mslp,feel\nA,2024-01-01 00:00,32,M,M,M,M,T,M,M,M\nA,2024-01-01 01:00,M,M,M,M,M,M,M,M,M";
    let v = metar("A", raw);
    assert_eq!(v.len(), 1);
    assert_eq!(v[0].t, 0.);
    assert!(v[0].mm.is_none() && v[0].p.is_none());
    assert_eq!(metar("B", raw).len(), 0);
    assert_eq!(
        grid(r#"{"hourly":{"time":[1,2],"temperature_2m":[3,null]}}"#).len(),
        1
    );
    assert!(nearest(&v, v[0].at + 1801).is_none());
}
#[test]
fn physical_conventions() {
    assert_eq!(circular(359., 1.), 2.);
    assert_eq!(circular(10., 190.), 180.);
    assert!((km(0., 179., 0., -179.) - 222.39).abs() < 0.1);
    assert!((humidity(20., 10.) - 52.54).abs() < 0.2);
    assert_eq!(humidity(10., 18.), 100.);
}
#[test]
fn metrics() {
    let mut l = Loss::default();
    assert_eq!(l.mae(), None);
    l.add(-3.);
    l.add(4.);
    assert_eq!(l.mae(), Some(3.5));
    assert_eq!(l.bias(), Some(0.5));
    assert_eq!(l.rmse(), Some(12.5f64.sqrt()));
    let mut s = Score::default();
    let (v, n) = demo();
    let mut p = run(&v, &n).points[1].clone();
    p.rain = Some(0.25);
    p.dir = Some(359.);
    s.add(
        &p,
        Obs {
            mm: Some(1.),
            dir: Some(1.),
            wind: Some(2.),
            ..Default::default()
        },
        None,
    );
    assert_eq!(s.brier(), Some(0.5625));
    assert_eq!(s.angle.mae(), Some(2.));
}
#[test]
fn live_entries_remain_frozen() {
    let (v, n) = demo();
    let r = run(&v, &n);
    let mut e = Experiment {
        horizon: 72,
        neighbor_ids: vec![],
        site: Site("JFK".into(), 0., 0., None, "".into()),
        name: String::new(),
        lat: 0.,
        lon: 0.,
        history: vec![],
        neighbors: n,
        cut: DEMO,
        issued: r.initial.at + 3600,
        replay: false,
        modeled: false,
        professional: vec![],
        observed: vec![],
        run: r,
    };
    assert_eq!(e.targets(1).count(), 0);
    assert_eq!(e.targets(24).count(), 23);
    assert_eq!(e.targets(24).next().unwrap().at, e.run.points[2].at);
    let until = e.run.points[2].at;
    e.extend(&v, until);
    assert_eq!(e.observed.len(), 1);
    let original = e.observed[0];
    e.extend(
        &[Obs {
            t: 888.,
            ..original
        }],
        until,
    );
    assert_eq!(e.observed[0], original);
    let restored: Experiment = serde_json::from_str(&serde_json::to_string(&e).unwrap()).unwrap();
    assert_eq!(e.run, restored.run);
    assert_eq!(e.csv().lines().count(), 74);
}
#[test]
fn monotone_transport_and_direction() {
    let mut grid = [Obs {
        t: 1.,
        wind: Some(15.),
        dir: Some(270.),
        ..Default::default()
    }; 25];
    assert_eq!(advect(&grid, 80., 180).unwrap(), vec![1.; 25]);
    grid[11].t = 30.;
    let r = advect(&grid, 40., 10).unwrap();
    assert!(r[12] > 1. && r[10] == 1.);
    for lat in [-85., 0., 60., 85.] {
        assert!(advect(&grid, lat, 180)
            .unwrap()
            .iter()
            .all(|v| (1.0..=30.).contains(v)))
    }
    assert!(advect(&grid, 89., 20).is_none());
}
#[test]
fn lorenz_converges_short_term() {
    assert_eq!(lorenz_step([0.; 3], 0.01), [0.; 3]);
    let integrate = |n| {
        let mut p = [1., 1., 1.];
        for _ in 0..n {
            p = lorenz_step(p, 1. / n as f64)
        }
        p
    };
    let a = integrate(200);
    let b = integrate(400);
    for i in 0..3 {
        assert!((a[i] - b[i]).abs() < 1e-4)
    }
}

#[test]
fn actual_weather_not_temperature_drives_particles() {
    assert_eq!(weather_code("-TSRA BR"), Some(Weather::Rain));
    assert_eq!(weather_code("FZDZ"), Some(Weather::Rain));
    assert_eq!(weather_code("-RASN"), Some(Weather::Mixed));
    assert_eq!(weather_code("VCSH VCSN RERA M"), None);
    assert_eq!(weather_code("BR"), Some(Weather::Fog));
    let mut london = sample("EGLL");
    let before = london.clone();
    annotate_weather("EGLL", &mut london, include_str!("../web/data/weather.csv"));
    let at = parse_time("2024-07-07 12:50").unwrap();
    assert_eq!(nearest(&london, at).unwrap().weather, Some(Weather::Rain));
    assert_eq!(nearest(&london, at + 3600).unwrap().weather, None);
    assert_eq!(run(&before, &[]).points, run(&london, &[]).points);
    let snow = sample("BIRK-winter");
    assert!(snow.is_empty()); // The file name cannot be used as a station ID.
    let winter = metar("BIRK", include_str!("../web/data/BIRK-winter.csv"));
    let snow_at = parse_time("2024-01-18 12:00").unwrap();
    let r = forecast(
        &winter,
        &[],
        snow_at,
        72,
        Params::default(),
        &Normals::new(),
        "BIRK",
    )
    .unwrap();
    assert_eq!(r.initial.weather, Some(Weather::Snow));
    let later = nearest(&winter, snow_at + 3600).unwrap();
    assert_eq!(later.t, r.initial.t);
    assert_eq!(later.weather, None);
    let data =
        grid(r#"{"hourly":{"time":[1,2,3],"temperature_2m":[-8,-2,10],"weather_code":[0,73,61]}}"#);
    assert_eq!(data[0].weather, None);
    assert_eq!(data[1].weather, Some(Weather::Snow));
    assert_eq!(data[2].weather, Some(Weather::Rain));
}

#[test]
fn position_is_validated_and_rounded_before_use() {
    assert_eq!(device_point(32.4712, -34.9772), Some((32.47, -34.98)));
    assert_eq!(device_point(0., 0.), Some((0., 0.)));
    assert_eq!(device_point(-90., 180.), Some((-90., 180.)));
    assert_eq!(device_point(f64::NAN, 0.), None);
    assert_eq!(device_point(89., 180.1), None);
    assert_eq!(device_point(-91., 0.), None);
}

#[test]
fn explanation_reproduces_frozen_forecast_without_future_readings() {
    let (mut history, neighbors) = demo();
    let r = run(&history, &neighbors);
    for lead in [1, 6, 12, 24, 48, 72] {
        let b = explain_temperature(&history, &r, lead).unwrap();
        assert!((b.daily + b.retained + b.adjustments - r.points[lead].t).abs() < 1e-12);
        assert_eq!(
            b.samples,
            history
                .iter()
                .filter(|o| o.at <= r.initial.at && o.at > r.initial.at - 168 * 3600)
                .count()
        );
        if lead % 24 == 0 {
            assert!(
                (b.retained - (r.initial.t - b.daily) * (-(lead as f64) / r.params.memory).exp())
                    .abs()
                    < 1e-10
            );
        }
    }
    let b = explain_temperature(&history, &r, 24).unwrap();
    for o in history.iter_mut().filter(|o| o.at > r.initial.at) {
        o.t = 1000.;
    }
    assert_eq!(
        b.daily,
        explain_temperature(&history, &r, 24).unwrap().daily
    );
    assert!(explain_temperature(&history, &r, 73).is_none());
}
#[test]
fn pooled_scores_count_hours_not_station_means() {
    let mut a = Pair::default();
    a.model.add(-5.);
    a.base.add(2.);
    let mut b = Pair::default();
    for _ in 0..3 {
        b.model.add(1.);
        b.base.add(-4.);
    }
    let mut invalid = a;
    invalid.model.add(99.);
    let pool = Pair::pool([a, b, invalid].into_iter());
    assert_eq!(pool.model.mae(), Some(2.));
    assert_eq!(pool.base.mae(), Some(3.5));
    assert_eq!(pool.model.n, 4);
    assert_eq!(Pair::pool(std::iter::empty()).base.mae(), None);
}
