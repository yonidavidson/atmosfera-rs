//! Plain-language explanations of an existing run. Never refit from later reports.
use super::*;

pub(super) fn progress(done: usize, state: &str) {
    hide("progress", false);
    for (i, key) in ["collect", "predict", "verify"].iter().enumerate() {
        let status = if i < done {
            "done"
        } else if i == done {
            state
        } else {
            "later"
        };
        el(key).set_class_name(status);
        let _ = el(key).set_attribute("aria-current", if i == done { "step" } else { "false" });
    }
}

fn signed(x: f64) -> String {
    if x.abs() < 0.005 {
        "0.00°C".into()
    } else {
        format!("{x:+.2}°C")
    }
}

pub(super) fn explain(e: &Experiment, h: usize) {
    let Some(parts) = explain_temperature(&e.history, &e.run, h) else {
        set("math", "The original input history is unavailable.");
        return;
    };
    let input = if e.modeled {
        "grid estimates"
    } else {
        "station readings"
    };
    let movement = if e.run.gradient != [0.; 2]
        && e.run.initial.dir.is_some()
        && e.run.initial.wind.is_some()
        && e.run.params.transport > 0.
    {
        "Wind and nearby temperatures help estimate whether warmer or cooler air is moving in."
    } else {
        "This run has no wind transport correction."
    };
    let p = &e.run.points[h];
    set(
        "howTitle",
        &format!(
            "Why {:.1}°C in {h} {}?",
            p.t,
            if h == 1 { "hour" } else { "hours" }
        ),
    );
    let tendency = if parts.retained.abs() < 0.005 {
        "The starting temperature makes little difference at this hour."
    } else if parts.retained > 0. {
        "Starting warmer than usual still raises this prediction."
    } else {
        "Starting cooler than usual still lowers this prediction."
    };
    set(
        "methodSummary",
        &format!(
            "The statistical model uses {} {input} from the past week to learn the daily cycle. It adjusts for how warm or cold the day started.",
            parts.samples
        ),
    );
    html("math",&format!(
        "<p><strong>Damped anomaly model.</strong> This statistical algorithm estimates the usual temperature for each hour. It carries forward part of the difference between the starting temperature and that pattern. The difference fades over time.</p>
         <div class=equation><span>Usual temperature at this hour</span><b>{:.2}°C</b>
         <span>Effect of the starting temperature</span><b>{}</b>
         <span>Trend, air movement, pressure &amp; humidity</span><b>{}</b>
         <strong>Forecast at +{h} h</strong><strong>{:.2}°C</strong></div>
         <p>{tendency} {movement} A sudden new front can take the model by surprise. Values are rounded.</p>
         <p>Your browser computed one main forecast and 16 variants with small changes to the starting conditions. They test sensitivity. Professional forecasts are kept separate for comparison.</p>",
        parts.daily,signed(parts.retained),signed(parts.adjustments),p.t
    ));
}

fn comparison(pair: Pair, name: &str) -> String {
    let (Some(lab), Some(base)) = (pair.model.mae(), pair.base.mae()) else {
        return String::new();
    };
    let d = (lab - base).abs();
    if d < 0.005 {
        format!("About the same error as {name}.")
    } else {
        let outcome = if lab < base {
            "did better than"
        } else {
            "did worse than"
        };
        format!("The lab {outcome} {name}, which missed by {base:.2}°C.")
    }
}

pub(super) fn verdict(e: &Experiment, s: &Score, h: usize, tracked: bool) {
    let observed = s.temp.n;
    let total = e.targets(h).count();
    let clock = now();
    let target = e
        .targets(h)
        .find(|p| p.at >= clock && nearest(&e.observed, p.at).is_none());
    let kind = if e.modeled {
        "grid estimates"
    } else {
        "station reports"
    };
    let tag = if e.replay {
        "Historical replay"
    } else if tracked {
        "Live · Tracking"
    } else {
        "Live · Forecast ready"
    };
    set("tag", tag);
    let finished = e.replay || total == observed || e.run.points[h].at + 1800 < clock;
    if total == 0 {
        progress(2, "waiting");
        html("verdict","<strong>Choose a longer forecast</strong><span>This report was already too old to test the selected hours fairly. Only hours with a full comparison window after the forecast was made can count.</span>");
        return;
    }
    progress(if finished && observed > 0 { 3 } else { 2 }, "waiting");
    let mut text = String::new();
    if let Some(miss) = s.temp.mae() {
        let count = if observed == 1 {
            "1 hour".into()
        } else {
            format!("{observed} hours")
        };
        let what = if e.modeled {
            "vs. grid estimates"
        } else {
            "vs. station reports"
        };
        text += &format!(
            "<strong>{miss:.2}°C average error</strong><span>{count} checked {what}. {}</span>",
            comparison(s.reference[0], "a constant forecast")
        );
        if s.reference[3].base.n > 0 {
            let p = s.reference[3];
            if p.base.n == observed {
                text += &format!("<span>{}</span>", comparison(p, "the GFS forecast"));
            } else if let (Some(a), Some(b)) = (p.model.mae(), p.base.mae()) {
                text+=&format!("<span>On {} hours with a professional forecast, the lab missed by {a:.2}°C and GFS by {b:.2}°C.</span>",p.base.n);
            }
        }
    } else if e.replay {
        text+="<strong>No later reports for these hours</strong><span>Choose a longer interval or another replay to see a score.</span>";
    } else {
        text += "<strong>Waiting for the first comparison</strong>";
    }
    if !e.replay {
        if let Some(f) = target {
            let d = js_sys::Date::new(&JsValue::from_f64(f.at as f64 * 1000.));
            let label = if e.modeled {
                "grid estimate"
            } else {
                "station report"
            };
            text+=&format!("<span>The lab predicts {:.1}°C at {:02}:{:02} your time. We’ll compare it with the matching {label} when it arrives.</span>",f.t,d.get_hours(),d.get_minutes());
        } else if observed < total {
            text += &format!("<span>Check for delayed {kind} or start a new forecast.</span>");
        }
        if observed < total && !finished {
            text += if tracked {
                "<span>Checking every 15 minutes while open. Reopen on this device to resume.</span>"
            } else {
                "<span>Save to check automatically while open and resume later.</span>"
            };
        }
    }
    if observed > 0 && observed < total {
        text+=&format!("<span>{observed} of {total} eligible hours have a match. Missing hours don’t count as zero.</span>");
    }
    html("verdict", &text)
}

pub(super) fn hour(e: &Experiment, k: usize, at: usize, report: Option<Obs>) {
    let f = &e.run.points[at];
    let help = match k {
        0 => "Drag the timeline or play through the forecast. Playback moves the cursor through hours already calculated.",
        1 => "Above zero means the forecast was too warm. Gaps mean there was no comparison.",
        2 => "Each line shows what changed when we nudged the starting conditions. A wider band means greater sensitivity.",
        6 => "The forecast is a probability. A wet hour scores 100%, a dry hour 0%. Missing rainfall stays blank.",
        _ => "Drag the timeline to inspect one hour. Gaps mean the source is missing that value."
    };
    set("guide", help);
    let line = if at == 0 {
        "Hour zero is the starting point. It never counts toward accuracy.".into()
    } else if k == 2 {
        format!(
            "At hour {at}, the warmest and coolest runs differ by {:.3}°C.",
            f.hi - f.lo
        )
    } else if !e.eligible(f) {
        "This hour was too close to the issue time for a fair test.".into()
    } else if let Some(o) = report {
        if k <= 1 {
            let d = f.t - o.t;
            if d.abs() < 0.005 {
                "The temperatures match to two decimal places.".into()
            } else {
                let side = if d > 0. { "warmer" } else { "cooler" };
                let source = if e.modeled {
                    "the grid estimate"
                } else {
                    "the station reading"
                };
                format!("The forecast was {:.2}°C {side} than {source}.", d.abs())
            }
        } else {
            String::new()
        }
    } else if !e.replay && f.at > now() {
        "This hour is still ahead. The score will use only available matches.".into()
    } else {
        "No matching value for this hour. It’s left out of the score.".into()
    };
    set("hourStory", &line);
}

/// Show each pair on its own common sample. GFS availability can differ.
pub(super) fn record() {
    app(|a| {
        let rows: Vec<_> = a.scores[1].iter().filter(|r| r.1 == 24).collect();
        let mut content = String::new();
        let cases = [(3, "GFS"), (0, "No change")].map(|(i, name)| {
            let pair = Pair::pool(rows.iter().map(|r| r.2.reference[i]));
            (i, name, pair)
        });
        let scale = cases
            .iter()
            .flat_map(|(_, _, p)| [p.model.mae(), p.base.mae()])
            .flatten()
            .fold(0.01, f64::max);
        for (i, name, pair) in cases {
            let (Some(model), Some(base)) = (pair.model.mae(), pair.base.mae()) else {
                continue;
            };
            let stations = rows.iter().filter(|r| r.2.reference[i].base.n > 0).count();
            let winner = if (model - base).abs() < 0.005 {
                "About even".to_owned()
            } else if model < base {
                "The lab was closer".to_owned()
            } else {
                format!("{name} was closer")
            };
            let mut bars = String::new();
            for (label, value) in [("Lab", model), (name, base)] {
                bars += &format!(
                    r#"<div><span>{label}</span><i aria-hidden="true" style="width:{:.2}%"></i><b>{value:.2}°C</b></div>"#,
                    100. * value / scale
                );
            }
            content+=&format!("<section><h3>Lab vs. {name}</h3><div class=bars>{bars}</div><strong>{winner}</strong><small>{} matched hours across {stations} stations</small></section>",pair.base.n);
        }
        if content.is_empty() {
            set("evidence","No paired results available yet. Open the station table and select a historical replay.");
            return;
        }
        html("evidence",&format!("<h3>Average temperature error · up to 24 hours</h3><p>Shorter bars mean smaller misses. Each comparison uses the same hours for both forecasts.</p><div class=pairs>{content}</div><p>GFS is a professional forecast. “No change” keeps the starting temperature constant. Each station contributes one result per matched hour. Nearby hours are related, so a few days cannot tell us how the model performs in every season.</p>"));
    })
}
