use atmosfera::model::Neighbor;
use atmosfera::{data::*, experiment::*};
fn main() {
    let site = |id: &str| {
        stations(&std::fs::read_to_string("web/data/stations.json").unwrap())
            .into_iter()
            .find(|s| s.0 == id)
            .unwrap()
    };
    let sample = |id: &str| {
        metar(
            id,
            &std::fs::read_to_string(format!("web/data/{id}.csv")).unwrap(),
        )
        .into_iter()
        .filter(|o| o.at <= DEMO)
        .collect::<Vec<_>>()
    };
    let near: Vec<_> = ["EWR", "LGA"]
        .iter()
        .map(|id| Neighbor::new(&site("JFK"), &site(id), *sample(id).last().unwrap()))
        .collect();
    let data = sample("JFK");
    for n in [1, 5, 17] {
        let fun = match n {
            1 => time_loop::<1>,
            5 => time_loop::<5>,
            _ => time_loop::<17>,
        };
        let mut v = vec![];
        std::hint::black_box(fun(&data, &near, DEMO, 100));
        for _ in 0..7 {
            let start = std::time::Instant::now();
            std::hint::black_box(fun(&data, &near, DEMO, 1000));
            v.push(start.elapsed().as_secs_f64());
        }
        v.sort_by(f64::total_cmp);
        println!(
            "{n}: {:.5} ms/run, {:.0} member-hours/s",
            v[3],
            72000. * n as f64 / v[3]
        );
    }
    if let Ok(raw) = std::fs::read_to_string("/proc/self/status") {
        println!(
            "{}",
            raw.lines()
                .find(|s| s.starts_with("VmHWM"))
                .unwrap_or_default()
        )
    }
}
