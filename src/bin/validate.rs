//! Append-only prediction ledger. Run from the repository root.
//! An independent verification pass cannot rewrite issued records.
use atmosfera::{data::*, model::*, score::*};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs, io::Write, path::Path, process::Command, time::SystemTime};
type Error = Box<dyn std::error::Error>;
const ROOT: &str = "web/ledger";
fn now() -> i64 {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64
}
fn fetch(url: &str) -> Result<String, Error> {
    let r = Command::new("curl")
        .args([
            "--fail",
            "--silent",
            "--show-error",
            "--max-time",
            "45",
            "--retry",
            "2",
            "--retry-delay",
            "12",
            "--retry-max-time",
            "90",
            "--user-agent",
            "atmosfera-rs/0.1 (github.com/yonidavidson/atmosfera-rs)",
            url,
        ])
        .output()?;
    if !r.status.success() {
        return Err(String::from_utf8_lossy(&r.stderr).into_owned().into());
    }
    Ok(String::from_utf8(r.stdout)?)
}
fn append(file: &str, value: &impl Serialize) -> Result<(), Error> {
    let data = serde_json::to_vec(value)?;
    let mut f = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(file)?;
    f.write_all(&data)?;
    f.sync_all()?;
    Ok(())
}
#[derive(Serialize, Deserialize)]
struct Issue {
    version: String,
    revision: String,
    issued: i64,
    cut: i64,
    site: Site,
    history: Vec<Obs>,
    source: String,
    run: Run,
    professional_url: String,
    professional: Vec<Obs>,
}
// IEM accepts repeated station parameters. Fetch once per phase so the public
// archive sees two requests per issue cycle, even if station coverage is sparse.
struct Reports {
    cut: i64,
    source: String,
    csv: String,
}
impl Reports {
    fn download(days: i64) -> Result<Self, Error> {
        let cut = now();
        let ids = NETWORK.map(|s| s.0).join("&station=");
        let source = iem(&ids, cut - days * 86400, cut);
        let csv = fetch(&source)?;
        Ok(Self { cut, source, csv })
    }
    fn station(&self, id: &str) -> Vec<Obs> {
        metar(id, &self.csv)
            .into_iter()
            .filter(|o| o.at <= self.cut)
            .collect()
    }
}
fn issue(site: &Site, norm: &Normals, reports: &Reports) -> Result<(), Error> {
    let cut = reports.cut;
    let slot = cut / 21600 * 21600;
    let file = format!("{ROOT}/issued/{slot}-{}.json", site.0);
    if Path::new(&file).exists() {
        return Ok(());
    }
    let history = reports.station(&site.0);
    let run = forecast(&history, &[], cut, 72, Params::default(), norm, &site.0)?;
    let professional_url = grid_url(site.1, site.2, 0, true);
    let professional = fetch(&professional_url)
        .map(|s| grid(&s))
        .unwrap_or_default()
        .into_iter()
        .filter(|g| g.at > cut)
        .collect();
    let issued = now();
    println!("{} {} at {}", site.0, run.initial.t, stamp(issued));
    append(
        &file,
        &Issue {
            site: site.clone(),
            version: env!("CARGO_PKG_VERSION").into(),
            revision: std::env::var("GITHUB_SHA").unwrap_or_else(|_| "local".into()),
            issued,
            cut,
            source: reports.source.clone(),
            history,
            run,
            professional_url,
            professional,
        },
    )
}
fn files(dir: &str) -> Result<Vec<String>, Error> {
    let mut files = vec![];
    for f in fs::read_dir(format!("{ROOT}/{dir}"))? {
        let p = f?.path();
        if p.extension().is_some_and(|s| s == "json") {
            files.push(p.to_str().unwrap().to_string())
        }
    }
    files.sort();
    Ok(files)
}
#[derive(Serialize, Deserialize)]
struct Receipt {
    received: i64,
    source: String,
    observations: Vec<Obs>,
}
// Record the first clock reading after git push has succeeded. Only observations
// whose entire matching window follows this barrier can count toward public scores.
fn seal() -> Result<(), Error> {
    let committed = now();
    for path in files("issued")? {
        let seal = path.replace("/issued/", "/published/");
        if !Path::new(&seal).exists() {
            append(&seal, &committed)?;
        }
    }
    Ok(())
}
fn verify() -> Result<(), Error> {
    let mut observed: BTreeMap<(String, i64), Obs> = BTreeMap::new();
    let mut index = files("observed")?;
    for path in &index {
        let r: Receipt = serde_json::from_slice(&fs::read(path)?)?;
        let id = path
            .split('-')
            .next_back()
            .unwrap()
            .trim_end_matches(".json");
        for o in r.observations {
            observed.entry((id.into(), o.at)).or_insert(o);
        }
    }
    let reports = Reports::download(5)?;
    let cut = reports.cut;
    let mut ok = 0;
    for (id, _, _, _) in NETWORK {
        let readings = reports.station(id);
        if readings.is_empty() {
            eprintln!("{id} returned no readings");
            continue;
        }
        ok += 1;
        let observations: Vec<_> = readings
            .into_iter()
            .filter(|o| !observed.contains_key(&(id.to_string(), o.at)))
            .collect();
        if observations.is_empty() {
            continue;
        }
        for o in &observations {
            observed.insert((id.to_string(), o.at), *o);
        }
        let file = format!("{ROOT}/observed/{cut}-{id}.json");
        append(
            &file,
            &Receipt {
                received: now(),
                source: reports.source.clone(),
                observations,
            },
        )?;
        index.push(file);
    }
    if ok == 0 {
        return Err("All station requests failed".into());
    }
    let issued = files("issued")?;
    let mut rows = vec![];
    for (id, city, _, _) in NETWORK {
        let obs: Vec<_> = observed
            .iter()
            .filter(|((k, _), _)| k == id)
            .map(|(_, o)| *o)
            .collect();
        let mut scores: [Score; 6] = Default::default();
        for path in issued
            .iter()
            .filter(|p| p.ends_with(&format!("-{id}.json")))
        {
            let seal = path.replace("/issued/", "/published/");
            if !Path::new(&seal).exists() {
                continue;
            }
            let published: i64 = serde_json::from_slice(&fs::read(seal)?)?;
            let r: Issue = serde_json::from_slice(&fs::read(path)?)?;
            for f in r.run.points.iter().skip(1) {
                // The entire matching window must start after the original submission.
                if f.at - 1800 <= r.issued.max(published) {
                    continue;
                }
                if let Some(o) = nearest(&obs, f.at) {
                    for (s, h) in scores.iter_mut().zip([1, 6, 12, 24, 48, 72]) {
                        if f.at - r.run.initial.at <= h * 3600 {
                            s.add(f, o, nearest(&r.professional, f.at).map(|g| g.t))
                        }
                    }
                }
            }
        }
        for (s, h) in scores.into_iter().zip([1, 6, 12, 24, 48, 72]) {
            rows.push((city, h, s))
        }
    }
    index.extend(issued);
    index.extend(files("published")?);
    let urls: Vec<_> = index.iter().map(|s| s.trim_start_matches("web/")).collect();
    fs::write("web/data/index.json", serde_json::to_vec(&urls)?)?;
    fs::write("web/data/live.json", serde_json::to_vec(&rows)?)?;
    Ok(())
}
fn main() -> Result<(), Error> {
    for d in ["issued", "published", "observed"] {
        fs::create_dir_all(format!("{ROOT}/{d}"))?
    }
    match std::env::args().nth(1).as_deref() {
        Some("issue") => {
            let norm = serde_json::from_slice(&fs::read("web/data/normal.json")?)?;
            let sites = stations(&fs::read_to_string("web/data/stations.json")?);
            let reports = Reports::download(8)?;
            let mut ok = 0;
            for (id, _, _, _) in NETWORK {
                let site = sites.iter().find(|s| s.0 == id).unwrap();
                match issue(site, &norm, &reports) {
                    Ok(()) => ok += 1,
                    Err(e) => eprintln!("{id} skipped: {e}"),
                }
            }
            if ok == 0 {
                return Err("No successful station issues".into());
            }
            Ok(())
        }
        Some("verify") => verify(),
        Some("seal") => seal(),
        _ => Err("Usage: validate issue | seal | verify".into()),
    }
}

#[test]
fn batch_respects_the_station_and_the_cutoff() {
    let reports = Reports {
        cut: parse_time("2024-07-08 13:00").unwrap(),
        source: String::new(),
        csv: "station,valid,tmpf,dwpf,relh,drct,sknt,p01i,alti,mslp,feel\n\
              JFK,2024-07-08 12:51,86,M,M,M,M,M,M,M,M\n\
              WSSS,2024-07-08 13:00,77,M,M,M,M,M,M,M,M\n\
              WSSS,2024-07-08 14:00,95,M,M,M,M,M,M,M,M\n"
            .into(),
    };
    assert_eq!(reports.station("WSSS").len(), 1);
    assert_eq!(reports.station("WSSS")[0].t, 25.0);
    assert!(reports.station("LLHA").is_empty());
}
