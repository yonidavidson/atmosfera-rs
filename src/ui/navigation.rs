//! Compact layouts present one task at a time. Keep the same DOM and
//! experiment when rotating the device, switching panes or pressing Back.
use super::*;

/// Keep an unfinished or failed load from exposing stale controls.
pub(super) fn ready(loaded: bool) {
    let _ = el("lab").toggle_attribute_with_force("data-ready", loaded);
    for id in ["surface", "save", "runTabs"] {
        hide(id, !loaded);
    }
}

pub(super) fn compact() -> bool {
    // Match the single wide-layout breakpoint in style.css.
    !win()
        .match_media("(min-width: 960px)")
        .ok()
        .flatten()
        .is_some_and(|q| q.matches())
}

pub(super) fn search_mode(searching: bool) {
    let _ = el("app").toggle_attribute_with_force("data-searching", searching);
    if searching {
        set("saves", "");
        hide("archive", true);
        let _ = el("more").set_attribute("aria-expanded", "false");
        win().scroll_to_with_x_and_y(0., 0.);
    } else {
        let _ = input("town").blur();
        earth::wake();
    }
}

pub(super) fn bind() {
    on(&el("town"), "focus", |_| {
        clear_query();
        search_mode(true);
    });
    click("brand", || {
        if el("app").has_attribute("data-searching") {
            cancel_search();
        }
    });
    click("orb", || {
        if compact() && el("app").get_attribute("data-screen").as_deref() == Some("home") {
            let _ = win().location().set_hash("globe");
        }
    });
    on(&win(), "resize", |_| sync_globe());
    click("cancelSearch", cancel_search);
    for bar in ["runTabs", "startTabs"] {
        on(&el(bar), "click", |e| {
            // Retapping a tab returns to its beginning, even with an unchanged hash.
            if e.target()
                .and_then(|t| t.dyn_into::<Element>().ok())
                .and_then(|t| t.closest("[aria-current=page]").ok().flatten())
                .is_some()
            {
                e.prevent_default();
                win().scroll_to_with_x_and_y(0., 0.);
            }
        });
    }
}

pub(super) fn cancel_search() {
    input("town").set_value("");
    clear_query();
    search_mode(false);
}

fn sync_globe() {
    // The cropped preview is decorative. The Globe tab provides the
    // equivalent keyboard control and opens the full interactive canvas.
    let preview = compact() && el("app").get_attribute("data-screen").as_deref() == Some("home");
    let _ = el("planet").toggle_attribute_with_force("inert", preview);
}

pub(super) fn update(hash: &str) {
    let open = app(|a| a.open);
    let (screen, pane, selected) = match hash {
        "results" => ("results", "", "goAccuracy"),
        "film" | "about" => ("film", "", "goFilm"),
        "globe" => ("globe", "", "goGlobe"),
        "plot" if open => ("run", "hourly", "goHourly"),
        "tune" if open => ("run", "butterfly", "goButterfly"),
        "info" if open => ("run", "details", "goDetails"),
        _ if open => ("run", "forecast", "goForecast"),
        _ => ("home", "", "goStart"),
    };
    let root = el("app");
    let _ = root.set_attribute("data-screen", screen);
    let _ = root.set_attribute("data-pane", pane);
    sync_globe();
    let back = format!("#{}", location::route());
    let _ = el("goForecast").set_attribute("href", &back);
    let _ = el("goStart").set_attribute("href", if open { &back } else { "#home" });
    set("firstLabel", if open { "Forecast" } else { "Start" });
    for id in [
        "goStart",
        "goGlobe",
        "goAccuracy",
        "goFilm",
        "goForecast",
        "goHourly",
        "goButterfly",
        "goDetails",
    ] {
        if id == selected {
            let _ = el(id).set_attribute("aria-current", "page");
        } else {
            let _ = el(id).remove_attribute("aria-current");
        }
    }
    search_mode(false);
    if screen != "film" {
        let _ = el("movie")
            .unchecked_into::<web_sys::HtmlVideoElement>()
            .pause();
    }
    if compact() {
        win().scroll_to_with_x_and_y(0., 0.);
        if pane != "hourly" {
            stop();
        }
        if pane == "butterfly" {
            let _ = el("sensitivity").set_attribute("open", "");
        } else {
            stop_field();
            app(|a| a.evolve = false);
            set("evolve", "Play paths");
        }
        if open && pane == "hourly" {
            draw();
        }
    }
    earth::wake();
}
