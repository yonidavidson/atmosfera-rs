//! Build month × UTC hour retrospective station climatologies.
use atmosfera::data::*;
use std::fs;
fn main() {
    let mut normals = Normals::default();
    for (id, _, _, _) in NETWORK {
        let mut sums = [(0., 0usize); 288];
        let raw = fs::read_to_string(format!("target/history/{id}.csv")).unwrap();
        for line in raw.lines().skip(1) {
            let v: Vec<_> = line.split(',').collect();
            if v.len() != 3 || v[0] != id {
                continue;
            }
            if let (Some(s), Ok(f)) = (parse_time(v[1]), v[2].parse::<f64>()) {
                let d = dt(s);
                assert!((2019..2024).contains(&d.year()));
                if !(-130.0..145.).contains(&f) {
                    continue;
                }
                let b = &mut sums[(d.month() as usize - 1) * 24 + d.hour() as usize];
                b.0 += (f - 32.) / 1.8;
                b.1 += 1;
            }
        }
        let v: Vec<_> = sums
            .iter()
            .map(|(t, n)| (*n >= 30).then(|| (100. * t / (*n as f64)).round() / 100.))
            .collect();
        println!("{id} {} supported bins", v.iter().flatten().count());
        normals.insert(id.into(), v);
    }
    fs::write(
        "web/data/normal.json",
        serde_json::to_vec(&normals).unwrap(),
    )
    .unwrap();
}
