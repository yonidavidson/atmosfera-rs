use atmosfera::{data::*, model::*, score::*};
use std::fs;
fn main() {
    let sites = stations(&fs::read_to_string("web/data/stations.json").unwrap());
    let climatology = fs::read_to_string("web/data/normal.json")
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    let series = |id: &str| {
        metar(
            id,
            &fs::read_to_string(format!("web/data/{id}.csv")).unwrap(),
        )
    };
    let site = |id: &str| sites.iter().find(|s| s.0 == id).unwrap();
    let mut rows = Vec::new();
    for (id, city, _, _) in NETWORK {
        let reports = series(id);
        let neighbors = if id == "JFK" {
            ["EWR", "LGA"]
                .iter()
                .filter_map(|key| {
                    series(key)
                        .into_iter()
                        .filter(|o| o.at <= DEMO)
                        .next_back()
                        .map(|o| Neighbor::new(site(id), site(key), o))
                })
                .collect()
        } else {
            vec![]
        };
        let r = forecast(
            &reports,
            &neighbors,
            DEMO,
            72,
            Params::default(),
            &climatology,
            id,
        )
        .unwrap();
        for h in [1, 6, 12, 24, 48, 72] {
            let s = Score::compute(&r, &reports, &[], h);
            println!(
                "{id} {h}h n={} MAE {:?} persistence {:?} coverage {:?}",
                s.temp.n,
                s.temp.mae(),
                s.reference[0].base.mae(),
                s.envelope.mae()
            );
            rows.push((city, h, s))
        }
        if id == "JFK" {
            println!("{:?} {:?}", r.initial, r.gradient);
            println!(
                "24h {:?} {:?}",
                r.points[24],
                nearest(&reports, r.points[24].at)
            );
            let mut before = String::from("lead,observed\n");
            for h in -48..=0 {
                let o = nearest(&reports, r.initial.at + h * 3600).unwrap();
                before += &format!("{h},{}\n", o.t)
            }
            fs::write("target/before.csv", before).unwrap();
            let mut reveal = String::from("lead,forecast,observed,low,high\n");
            for (i, f) in r.points.iter().enumerate() {
                let t = nearest(&reports, f.at)
                    .map(|o| o.t.to_string())
                    .unwrap_or_default();
                reveal += &format!("{i},{},{t},{},{}\n", f.t, f.lo, f.hi);
            }
            fs::write("target/reveal.csv", reveal).unwrap();
        }
    }
    fs::write(
        "web/data/replay.json",
        serde_json::to_string(&rows).unwrap(),
    )
    .unwrap();
}
