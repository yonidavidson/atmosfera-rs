use super::*;
const CYAN: &str = "#86e5ff";
const GOLD: &str = "#ffc18c";
const LILAC: &str = "#c8b4ff";
const MUTE: &str = "#9cabc2";
fn num(x: Option<f64>, n: usize, u: &str) -> String {
    x.map(|v| format!("{v:.n$}{u}"))
        .unwrap_or_else(|| "—".into())
}
fn val(x: Option<f64>) -> String {
    num(x, 2, "")
}
fn pct(x: Option<f64>) -> String {
    num(x.map(|v| v * 100.), 1, "%")
}
fn bit(k: &str, v: &str) -> String {
    format!(r#"<div class="stat">{k}<b>{v}</b></div>"#)
}
fn fmt(o: Option<f64>, u: &str) -> String {
    num(o, 1, u)
}
pub(super) fn heading(name: &str) {
    // Only the place name before the separator can contain an admin region.
    // A comma in the subtitle belongs to the device coordinate pair.
    let (city, region) = if let Some((place, suffix)) = name.split_once(" · ") {
        if let Some((city, _)) = place.split_once(", ") {
            (city, &name[city.len() + 2..])
        } else {
            (place, suffix)
        }
    } else {
        (name, "")
    };
    set("place", city);
    set("region", region);
}
pub(super) fn details() {
    app(|a| {
        let Some(e) = &a.active else { return };
        let initial = e.run.initial;
        let o = if e.replay {
            initial
        } else {
            a.latest
                .or_else(|| e.observed.last().copied())
                .unwrap_or(initial)
        };
        let site = &e.site;
        let distance = km(site.1, site.2, e.lat, e.lon);
        let origin = if e.modeled {
            "Open-Meteo grid".to_owned()
        } else if site.4.to_lowercase() == e.name.to_lowercase() {
            site.0.clone()
        } else {
            format!("{} · {}", site.4, site.0)
        };
        heading(&e.name);
        html(
            "status",
            &format!(
                "{} · {distance:.1} km away <time>{} UTC</time>",
                escaped(&origin),
                stamp(o.at)
            ),
        );
        set(
            "when",
            if e.replay {
                "At the start"
            } else if now() - o.at > 10800 {
                "Last available"
            } else if e.modeled {
                "Local estimate"
            } else {
                "Latest report"
            },
        );
        set("current", &format!("{:.1}°C", o.t));
        let weather = match o.weather {
            Some(Weather::Rain) => "Rain or drizzle",
            Some(Weather::Snow) => "Snow",
            Some(Weather::Mixed) => "Rain and snow",
            Some(Weather::Fog) => "Mist or fog",
            None => "",
        };
        set("phenomenon", weather);
        atmosphere::paint(o);
        let mut mini = String::new();
        for (label, value) in [
            ("Feels like", fmt(o.feels, "°C")),
            ("Humidity", num(o.rh, 0, "%")),
            ("Wind", fmt(o.wind, " m/s")),
        ] {
            if value != "—" {
                mini += &bit(label, &value)
            }
        }
        html("snapshot", &mini);
        let points = &e.run.points[1..=a.h];
        let end = &points[a.h - 1];
        let high = points.iter().map(|p| p.t).fold(f64::NEG_INFINITY, f64::max);
        let low = points.iter().map(|p| p.t).fold(f64::INFINITY, f64::min);
        let change = end.t - initial.t;
        let delta = if change.abs() < 0.05 {
            "No change".to_string()
        } else {
            format!("{change:+.1}°C")
        };
        let values = if let Some(actual) = matches(e, a.h) {
            bit(
                if e.modeled {
                    "Grid estimate"
                } else {
                    "Measured"
                },
                &format!("{:.1}°C", actual.t),
            ) + &bit(
                "Error at end",
                &format!("{:.1}°C", (end.t - actual.t).abs()),
            )
        } else if a.h > 1 {
            bit("Forecast low", &format!("{low:.1}°C"))
                + &bit("Forecast high", &format!("{high:.1}°C"))
        } else {
            bit("Change", &delta)
        };
        html("outlook",&format!("<div class=endpoint><span>Forecast · +{} h</span><strong>{:.1}°C</strong><small>{} UTC</small></div><div class=range>{values}</div>",a.h,end.t,&stamp(end.at)[5..]));
        let s = Score::compute(&e.run, &e.observed, &e.professional, a.h);
        let is_saved = is_tracked(e);
        set(
            "save",
            if e.replay {
                "Save replay"
            } else if is_saved {
                "Stop tracking"
            } else {
                "Save & track"
            },
        );
        guide::verdict(e, &s, a.h, is_saved);
        temperature_strip(e, a.h);
        guide::explain(e, a.h);
        let mut s = String::new();
        for (name, v) in [
            ("Dew point", fmt(o.td, "°C")),
            (
                if e.modeled {
                    "MSL pressure"
                } else {
                    "Altimeter"
                },
                fmt(o.p, " hPa"),
            ),
            ("Wind from", num(o.dir, 0, "°")),
            ("Precipitation", fmt(o.mm, " mm")),
        ] {
            s += &bit(name, &v)
        }
        if e.modeled {
            s += &bit("Cloud", &fmt(o.cloud, "%"));
            s += &bit("Solar", &fmt(o.sun, " W/m²"))
        }
        html("conditions", &s);
        let n = e
            .history
            .iter()
            .filter(|v| v.at > initial.at - 168 * 3600)
            .count();
        let source = if e.modeled {
            "Open-Meteo best match. Historical and current values are modeled. Subsequent values are model estimates too."
        } else {
            "Iowa Environmental Mesonet, regular airport reports. The archive receives limited quality control. Missing fields are blank. Apparent temperature is derived."
        };
        let near = if e.neighbors.is_empty() {
            "No neighboring temperature observations used. Transport and wind direction sensitivity are zero.".to_string()
        } else {
            format!(
                "Temperature gradient from {}.",
                e.neighbors
                    .iter()
                    .zip(&e.neighbor_ids)
                    .map(|(n, id)| format!(
                        "{id} ({:.1} km, {} UTC)",
                        n.east.hypot(n.north),
                        stamp(n.obs.at)
                    ))
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        };
        let baseline = if e.replay {
            "No retrospective professional forecast used.".into()
        } else {
            format!("Issued {} UTC. {} GFS comparison values retrieved via Open-Meteo. Tracked forecasts check for updates every 15 minutes while open. A lead is excluded if its matching window had started at issue.",stamp(e.issued),e.professional.len())
        };
        set("provenance",&format!("Forecast start {:.1}°C at {} UTC. Border color follows the displayed temperature. Rain and snow use weather codes from the displayed report or grid. {} ({:.4}°, {:.4}°), elevation {}. {source} {n} temperature reports in the trailing week. Cutoff {} UTC. {near} {baseline}",initial.t,stamp(initial.at),site.4,site.1,site.2,fmt(site.3," m"),stamp(e.cut)));
        let url = if e.replay {
            format!(
                "data/{}.csv",
                if stamp(e.cut).starts_with(SNOW_DAY) {
                    "BIRK-winter"
                } else {
                    &site.0
                }
            )
        } else if e.modeled {
            grid_url(e.lat, e.lon, 8, false)
        } else {
            station_url(&site.0, e.cut - 8 * 86400, e.cut)
        };
        html(
            "sourcefiles",
            &format!(
                r#"<a href="{}">Open source data</a><a href="method.html">How it works</a>"#,
                escaped(&url)
            ),
        );
        for h in LEADS {
            pressed(&format!("h{h}"), a.h == h)
        }
        input("time").set_max(&a.h.to_string());
    })
}
/// A small phone preview uses the same hourly samples as the full plot.
/// Put each available report on the chart separately, never across a gap.
fn temperature_strip(e: &Experiment, hours: usize) {
    let points = &e.run.points[..=hours];
    let reports: Vec<_> = (1..=hours)
        .filter_map(|i| matches(e, i).map(|o| (i, o.t)))
        .collect();
    let temperatures = points
        .iter()
        .map(|p| p.t)
        .chain(reports.iter().map(|p| p.1));
    let low = temperatures.clone().fold(f64::INFINITY, f64::min).floor() - 1.;
    let high = temperatures.fold(f64::NEG_INFINITY, f64::max).ceil() + 1.;
    let x = |i| 2. + 276. * i as f64 / hours as f64;
    let y = |t| 58. - 56. * (t - low) / (high - low);
    let label = if e.modeled { "Grid" } else { "Measured" };
    let mut content = format!(r#"<span class="key"><span style="--k:{CYAN}">Forecast</span>"#);
    if !reports.is_empty() {
        content += &format!(r#"<span style="--k:{GOLD}">{label}</span>"#);
    }
    content += &format!(
        r#"<b>+{hours} h →</b></span><span class="trace"><span><small>{high:.0}°</small><small>{low:.0}°</small></span>
        <svg aria-hidden="true" viewBox="0 0 280 60" preserveAspectRatio="none"><polyline stroke="{CYAN}" stroke-width="2" fill="none" stroke-linejoin="round" vector-effect="non-scaling-stroke" points=""#
    );
    for (i, p) in points.iter().enumerate() {
        content += &format!("{:.1},{:.1} ", x(i), y(p.t));
    }
    content += r#""/>"#;
    for (i, t) in reports {
        content += &format!(
            r#"<circle cx="{:.1}" cy="{:.1}" r="2" fill="{GOLD}"/>"#,
            x(i),
            y(t)
        );
    }
    content += "</svg></span>";
    html("trend", &content);
}

fn matches(e: &Experiment, h: usize) -> Option<Obs> {
    if h == 0 {
        Some(e.run.initial)
    } else {
        nearest(&e.observed, e.run.points[h].at)
    }
}
fn pair(e: &Experiment, h: usize, k: usize) -> (Option<f64>, Option<f64>) {
    let f = &e.run.points[h];
    let o = matches(e, h);
    match k {
        1 => (o.map(|v| f.t - v.t), Some(0.)),
        2 => (Some(f.hi - f.t), Some(f.lo - f.t)),
        3 => (f.rh, o.and_then(|v| v.rh)),
        4 => (f.p, o.and_then(|v| v.p)),
        5 => (f.wind, o.and_then(|v| v.wind)),
        6 => (
            f.rain.map(|v| 100. * v),
            o.and_then(|v| v.mm)
                .map(|v| if v >= 0.1 { 100. } else { 0. }),
        ),
        _ => (Some(f.t), o.map(|v| v.t)),
    }
}
pub(super) fn draw() {
    app(|a| {
        let Some(e) = a.active.as_ref() else { return };
        let k = idx("view");
        let h = a.h;
        let at = a.step;
        let f = &e.run.points[at];
        guide::hour(e, k, at, matches(e, at));
        let unit = ["°C", "°C", "°C", "%", " hPa", " m/s", "%"][k];
        set(
            "charttitle",
            if k == 2 {
                "Ensemble spread"
            } else if k == 1 {
                "Temperature error"
            } else if e.replay {
                "Forecast vs. actual"
            } else if e.modeled {
                "Forecast vs. grid"
            } else {
                "Forecast track"
            },
        );
        input("time").set_value(&at.to_string());
        set("step", &format!("+{at} h"));
        let label = if e.modeled {
            "Model estimate"
        } else if k == 6 {
            "Wet event"
        } else {
            "Measured"
        };
        let available = at == 0 || matches(e, at).is_some();
        let keys = match k {
            1 => vec![(CYAN, "Forecast minus reference"), (MUTE, "Zero error")],
            2 => vec![(CYAN, "Member minus control"), (MUTE, "Control")],
            0 => {
                let mut v = vec![(CYAN, "Lab"), (MUTE, "No change")];
                if e.observed.iter().any(|o| o.at <= e.run.points[h].at + 1800) {
                    v.push((GOLD, label))
                }
                if !e.professional.is_empty() {
                    v.push((LILAC, "GFS"))
                }
                v
            }
            _ => vec![(CYAN, "Forecast"), (GOLD, label)],
        };
        html(
            "key",
            &keys
                .iter()
                .map(|(c, n)| format!(r#"<span style="--k:{c}">{n}</span>"#))
                .collect::<String>(),
        );
        let width = el("graph").get_bounding_client_rect().width().max(230.);
        let height = if navigation::compact() {
            let available = doc().document_element().unwrap().client_height() as f64;
            (available * 0.32).clamp(165., 300.)
        } else {
            340.
        };
        let obs: Vec<_> = (0..=h).map(|i| pair(e, i, k)).collect();
        let points = &e.run.points[..=h];
        let mut values: Vec<_> = obs.iter().flat_map(|(a, b)| [*a, *b]).flatten().collect();
        if k == 0 {
            for p in points {
                values.extend([p.lo, p.hi]);
                values.extend(nearest(&e.professional, p.at).map(|x| x.t))
            }
        }
        let mut lo = values.iter().copied().fold(f64::INFINITY, f64::min);
        let mut hi = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        if values.is_empty() {
            lo = 0.;
            hi = 1.
        }
        let margin = ((hi - lo) * 0.12).max(if k == 2 { 0.005 } else { 0.5 });
        lo -= margin;
        hi += margin;
        if k == 6 {
            lo = 0.;
            hi = 100.
        }
        let x = |i: usize| 43. + i as f64 * (width - 58.) / h as f64;
        let y = |v: f64| height - 32. - (v - lo) / (hi - lo) * (height - 48.);
        let mut svg = format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width} {height}" font-family="DM,monospace" font-size="12" fill="#a7b8cd">"##
        );
        let decimals = if k == 2 {
            2
        } else if k == 4 || hi - lo > 10. {
            0
        } else {
            1
        };
        for j in 0..=4 {
            let v = lo + (hi - lo) * j as f64 / 4.;
            let yy = y(v);
            svg += &format!(
                r##"<path d="M43 {yy}H{width}" stroke="#243144"/><text x="38" y="{}" text-anchor="end">{v:.decimals$}</text>"##,
                yy + 4.
            );
        }
        let count = if h == 1 {
            1
        } else if h == 6 || h == 12 {
            3
        } else if width < 400. {
            4
        } else {
            6
        };
        for j in 0..=count {
            let i = h * j / count;
            svg += &format!(
                r#"<text x="{}" y="{}" text-anchor="middle">{i}h</text>"#,
                x(i),
                height - 6.
            );
        }
        let line = |v: Vec<Option<f64>>, color: &str, weight: f64, dash: &str, dots: bool| {
            let mut d = String::new();
            let mut circles = String::new();
            let mut cmd = "M";
            for (i, n) in v.iter().enumerate() {
                if let Some(v) = n {
                    let (px, py) = (x(i), y(*v));
                    d += &format!("{cmd}{px:.2} {py:.2} ");
                    cmd = "L";
                    if dots || i == at {
                        let r = if i == at { 4. } else { 2. };
                        circles +=
                            &format!(r#"<circle cx="{px}" cy="{py}" r="{r}" fill="{color}"/>"#)
                    }
                } else {
                    cmd = "M"
                }
            }
            format!(
                r#"<path d="{d}" stroke="{color}" stroke-width="{weight}" stroke-dasharray="{dash}" fill="none" stroke-linejoin="round"/>{circles}"#
            )
        };
        if k == 0 || k == 2 {
            let base = |p: &Point| if k == 2 { p.t } else { 0. };
            let mut poly = String::new();
            for (i, p) in points.iter().enumerate() {
                poly += &format!("{},{} ", x(i), y(p.hi - base(p)))
            }
            for (i, p) in points.iter().enumerate().rev() {
                poly += &format!("{},{} ", x(i), y(p.lo - base(p)))
            }
            svg += &format!(r#"<polygon points="{poly}" fill="{CYAN}" opacity=".16"/>"#);
            if k == 2 {
                for m in 1..17 {
                    svg += &line(
                        points.iter().map(|p| Some(p.members[m] - p.t)).collect(),
                        "rgba(134,229,255,.48)",
                        1.,
                        "none",
                        false,
                    )
                }
                svg += &line(vec![Some(0.); h + 1], MUTE, 1., "4 5", false)
            } else {
                svg += &line(vec![Some(e.run.initial.t); h + 1], MUTE, 1.2, "4 5", false);
                svg += &line(
                    points
                        .iter()
                        .map(|p| nearest(&e.professional, p.at).map(|o| o.t))
                        .collect(),
                    LILAC,
                    1.7,
                    "6 4",
                    false,
                )
            }
        }
        if k != 2 {
            svg += &line(obs.iter().map(|v| v.0).collect(), CYAN, 2.6, "none", k == 1);
            svg += &line(
                obs.iter().map(|v| v.1).collect(),
                if k == 1 { MUTE } else { GOLD },
                if k == 6 { 0. } else { 1.6 },
                "4 4",
                k != 1,
            );
        }
        svg += &format!(
            r##"<path d="M{} 8V{}" stroke="#e9f8ff" opacity=".65" stroke-dasharray="3 3"/></svg>"##,
            x(at),
            height - 29.
        );
        html("graph", &svg);
        let _ = el("graph").set_attribute(
            "aria-label",
            &format!(
                "{} for {} through {} hours. Use the time slider to inspect each hour.",
                select("view").value(),
                e.name,
                h
            ),
        );
        let (pred, actual) = obs[at];
        let d = if k == 2 { 3 } else { 2 };
        let mut read = bit("Valid · UTC", &stamp(f.at)[5..]);
        if k == 2 {
            read += &bit("Minimum Δ", &num(actual, d, unit));
            read += &bit("Maximum Δ", &num(pred, d, unit));
            read += &bit("Std. deviation", &num(Some(f.sigma), 3, unit))
        } else if k == 1 {
            read += &bit("Signed error", &num(pred, d, unit));
            read += &bit("Forecast", &num(Some(f.t), d, unit));
            read += &bit(label, &num(matches(e, at).map(|o| o.t), d, unit))
        } else {
            read += &bit("Forecast", &num(pred, d, unit));
            let awaiting = !available && !e.replay && f.at > now() && e.eligible(f);
            let reference = if awaiting {
                "Pending".into()
            } else {
                num(actual, d, unit)
            };
            read += &bit(label, &reference);
            read += &bit(
                "Difference",
                &num(
                    pred.zip(actual).map(|(v, o)| v - o),
                    d,
                    if k == 3 || k == 6 { " pp" } else { unit },
                ),
            )
        }
        html("readout", &read);
        let s = Score::compute(&e.run, &e.observed, &e.professional, at);
        let mut stats = String::new();
        if s.temp.n == 0 {
            set("numbers","No matched temperatures yet. Move the chart cursor to a later hour or check for new reports.");
            set("baselines", "");
        } else {
            for (key, n) in [
                ("Matched hours", s.temp.n.to_string()),
                ("MAE", num(s.temp.mae(), 2, "°C")),
                ("RMSE", num(s.temp.rmse(), 2, "°C")),
                ("Mean bias", num(s.temp.bias(), 2, "°C")),
                ("Inside band", pct(s.envelope.mae())),
                ("Wind angle MAE", fmt(s.angle.mae(), "°")),
                ("Rain Brier score", num(s.brier(), 3, "")),
                ("Mean spread", num(s.spread.mae(), 3, "°C")),
            ] {
                stats += &bit(key, &n)
            }
            html("numbers", &stats);
            let mut t=String::from("<table><thead><tr><th>Reference</th><th>Pairs</th><th>MAE °C</th><th>Skill</th></tr></thead><tbody>");
            for (name, v) in ["No change", "Previous day", "2019–23 mean", "GFS"]
                .iter()
                .zip(s.reference)
            {
                t += &format!(
                    "<tr><td>{name}</td><td>{}</td><td>{}</td><td>{}</td></tr>",
                    v.base.n,
                    val(v.base.mae()),
                    pct(v.skill())
                )
            }
            t += "</tbody></table>";
            html("baselines", &t);
        }
        set(
            "buttertext",
            &format!(
                "At +{at} h the 17 temperatures span {:.3}°C. Their starting range was {:.3}°C.",
                f.hi - f.lo,
                points[0].hi - points[0].lo
            ),
        )
    })
}
pub(super) fn board() {
    let mode = idx("which");
    let h = LEADS[idx("lead")];
    let b = idx("compare");
    let mut t=if mode==0{"<p>8 July 2024 · one historical start per station. Bars show mean absolute temperature error in °C. Shorter is better.</p>"}else{"<p>Prospective station trials only. Counts are forecast and observation pairs. Each forecast is frozen before comparison.</p>"}.to_owned();
    app(|a| {
        if !a.scores_ready[mode] {
            t += "<p>Loading scores…</p>";
            return;
        }
        let data: Vec<_> = a.scores[mode].iter().filter(|r| r.1 == h).collect();
        let max = data
            .iter()
            .flat_map(|r| {
                let p = r.2.reference[b];
                [p.base.mae(), p.model.mae()]
            })
            .flatten()
            .fold(0.01, f64::max);
        if data.iter().all(|r| r.2.reference[b].base.n == 0) {
            t += if mode == 0 && b == 3 {
                "<p>GFS was not archived before this replay. Select a different reference to see paired errors.</p>"
            } else {
                "<p>No matched forecasts have been published for this selection yet.</p>"
            };
            return;
        }
        t += r#"<table class="network"><thead><tr><th>Location</th><th>Model</th><th>Ref.</th><th class="extra">RMSE</th><th class="extra">Bias</th><th>Skill</th></tr></thead><tbody>"#;
        for (name, _, s) in data {
            let p = s.reference[b];
            let class = if p.skill().unwrap_or(0.) < 0. {
                "negative"
            } else {
                "blue"
            };
            t += &format!(
                "<tr><td class=city>{}<small>{} pairs</small></td>",
                escaped(name),
                p.base.n
            );
            for (v, c) in [(p.model, ""), (p.base, "ref")] {
                t += &format!(
                    r#"<td class="result" data-label="{}">{}<div class="bar {c}" style="width:{:.1}%"></div></td>"#,
                    if c.is_empty() {
                        "Model".to_owned()
                    } else {
                        escaped(&select("compare").value())
                    },
                    val(v.mae()),
                    v.mae().unwrap_or(0.) * 94. / max
                )
            }
            t += &format!(
                r#"<td class="extra" data-label="RMSE">{}</td><td class="extra" data-label="Bias">{}</td><td class="skill {class}" data-label="Skill">{}</td></tr>"#,
                val(p.model.rmse()),
                val(p.model.bias()),
                pct(p.skill())
            )
        }
        t += "</tbody></table>";
    });
    html("board", &t)
}
pub(super) fn field_draw(p: bool, replay: bool) {
    app(|a| {
        if a.nearby.len() != 25 {
            return;
        }
        let sample = |o: &Obs| if p { o.p } else { Some(o.t) };
        let mins = if p {
            0
        } else {
            input("advance").value_as_number() as usize
        };
        let overlay = crate::transport::advect(&a.nearby, a.active.as_ref().unwrap().site.1, mins);
        hide("fieldtools", p || overlay.is_none());
        set("minutes", &format!("{mins} min"));
        let mut s = String::from(
            r#"<svg viewBox="0 0 400 385" font-family="DM" font-size="16" text-anchor="middle" fill="white">"#,
        );
        let lo = a
            .nearby
            .iter()
            .filter_map(sample)
            .fold(f64::INFINITY, f64::min);
        let hi = a
            .nearby
            .iter()
            .filter_map(sample)
            .fold(f64::NEG_INFINITY, f64::max);
        for (i, o) in a.nearby.iter().enumerate() {
            let x = 40 + i % 5 * 80;
            let y = 38 + i / 5 * 77;
            if let Some(v) = if !p && mins > 0 {
                overlay.as_ref().map(|v| v[i])
            } else {
                sample(o)
            } {
                let hue = 215. - 195. * (v - lo) / (hi - lo).max(0.1);
                s += &format!(
                    r#"<g transform="translate({x},{y})"><rect x="-39" y="-37" width="78" height="74" rx="3" fill="hsl({hue},64%,29%)"/><text>{v:.1}</text>"#
                );
                if let Some(d) = o.dir.filter(|_| o.wind.unwrap_or_default() > 0.5) {
                    s += &format!(
                        r#"<path transform="translate(0 18)rotate({})" d="M0 10V-10m-5 5 5-5 5 5" stroke="white" fill="none" stroke-width="2"/>"#,
                        d + 180.
                    )
                }
                s += "</g>"
            }
        }
        s+=&format!("</svg><p>{} · {} UTC · {} · North up, 0.2° spacing. Colors range from {:.1} to {:.1}.</p>",if replay{"ERA5 reanalysis via Open-Meteo"}else{"Open-Meteo modeled grid"},stamp(a.nearby[0].at),if p{"MSL pressure (hPa)"}else{"Temperature (°C)"},lo,hi);
        if mins > 0 && overlay.is_some() {
            s=format!("<p class=blue>Simulated · +{mins} min from the initial grid. The outer ring stays fixed.</p>{s}")
        }
        html("field", &s)
    })
}
pub(super) fn benchmark() {
    let Some(e) = app(|a| a.active.clone()) else {
        set("timings", "Load the laboratory first.");
        return;
    };
    set("timings", "Measuring…");
    spawn_local(async move {
        let perf = win().performance().unwrap();
        let mut t = String::new();
        for n in [1, 5, 17] {
            let delay = js_sys::Promise::new(&mut |resolve, _| {
                let _ = win().set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, 30);
            });
            let _ = JsFuture::from(delay).await;
            let mut elapsed = 0.;
            let mut count = 0;
            while elapsed < 16. && count < 1000 {
                let start = perf.now();
                let fun = match n {
                    1 => time_loop::<1>,
                    5 => time_loop::<5>,
                    _ => time_loop::<17>,
                };
                std::hint::black_box(fun(&e.history, &e.neighbors, e.cut, 10));
                count += 10;
                elapsed += perf.now() - start;
            }
            if elapsed > 0. {
                t+=&format!("<p>{n} paths · {count} runs · {:.3} ms per 72 h forecast · {:.0} member-hours/s</p>",elapsed/count as f64,72000.*n as f64*count as f64/elapsed)
            }
        }
        app(|a| {
            t += &format!(
                "<p>Navigation to first chart update · {:.0} ms</p>",
                a.loaded
            );
            if a.frames > 1 {
                t += &format!(
                    "<p>Globe · {:.1} rendered frames/s over {} frames</p>",
                    1000. * (a.frames - 1) as f64 / (a.last - a.first),
                    a.frames
                )
            }
        });
        let mem: js_sys::WebAssembly::Memory = wasm_bindgen::memory().unchecked_into();
        let buf: js_sys::ArrayBuffer = mem.buffer().unchecked_into();
        t += &format!(
            "<p>Allocated WASM linear memory · {:.1} MiB</p>",
            buf.byte_length() as f64 / 1048576.
        );
        html("timings", &t)
    })
}
