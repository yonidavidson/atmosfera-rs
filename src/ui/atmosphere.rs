//! The frame reflects the report in the summary, separate from simulated values.
use super::*;
const PREF: &str = "atmosfera.edges";
fn paused() {
    let _ = el("weather")
        .class_list()
        .toggle_with_force("paused", doc().hidden());
}
pub(super) fn bind() {
    let off = win()
        .local_storage()
        .ok()
        .flatten()
        .and_then(|s| s.get_item(PREF).ok().flatten())
        .as_deref()
        == Some("off");
    toggle(!off);
    click("effects", || {
        let on = el("effects").get_attribute("aria-pressed").as_deref() != Some("true");
        toggle(on);
        if let Ok(Some(s)) = win().local_storage() {
            let _ = s.set_item(PREF, if on { "on" } else { "off" });
        }
    });
    on(&doc(), "visibilitychange", |_| paused());
    paused();
}
fn toggle(on: bool) {
    pressed("effects", on);
    set(
        "effects",
        if on {
            "Atmosphere on"
        } else {
            "Atmosphere off"
        },
    );
    let _ = el("weather").class_list().toggle_with_force("off", !on);
}
pub(super) fn paint(o: Obs) {
    let tone = if o.t <= 0. {
        "frost"
    } else if o.t < 14. {
        "cold"
    } else if o.t < 23. {
        "mild"
    } else if o.t < 30. {
        "warm"
    } else {
        "heat"
    };
    let kind = match o.weather {
        Some(Weather::Rain) => "rain",
        Some(Weather::Snow) => "snow",
        Some(Weather::Mixed) => "mixed",
        Some(Weather::Fog) => "mist",
        _ => "none",
    };
    let frame = el("weather");
    let _ = frame.set_attribute("data-tone", tone);
    hide("weather", false);
    if frame.get_attribute("data-kind").as_deref() == Some(kind) {
        return;
    }
    let _ = frame.set_attribute("data-kind", kind);
    let mut particles = String::new();
    if matches!(kind, "rain" | "snow" | "mixed") {
        let mut seed = 71437_u32;
        let mut random = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 8) as f64 / 16777216.
        };
        let n = if win().navigator().hardware_concurrency() < 5.
            || doc().document_element().unwrap().client_width() < 740
        {
            34
        } else {
            66
        };
        for i in 0..n {
            let snow = kind == "snow" || (kind == "mixed" && i % 4 < 2);
            let side = if i % 2 == 0 { "left" } else { "right" };
            let class = if snow { "flake" } else { "streak" };
            let size = if snow {
                2. + random() * 4.
            } else {
                16. + random() * 29.
            };
            let speed = if snow {
                6. + random() * 7.
            } else {
                0.85 + random() * 0.75
            };
            let offset = random().powf(1.65) * 100.;
            particles += &format!(
                r#"<i class="{class}" style="{side}:calc(var(--edge) * {offset:.3} / 100);height:{size:.2}px;opacity:{:.2};animation-duration:{speed:.2}s;animation-delay:-{:.2}s;top:{:.1}%"></i>"#,
                0.38 + random() * 0.58,
                random() * speed,
                random() * 100.
            );
        }
    }
    html("drops", &particles)
}
