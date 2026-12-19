//! One entry point for city, globe and archive selections.
use super::*;

pub(super) const SNOW_DAY: &str = "2024-01-18";

const DEMOS: [(&str, usize, &str); 4] = [
    ("rain", 3, "2024-07-07"),
    ("snow", 4, SNOW_DAY),
    ("heat", 7, "2024-07-08"),
    ("jfk", 0, "2024-07-08"),
];
pub(super) fn route() -> &'static str {
    if !app(|a| a.mode) {
        for (name, station, date) in DEMOS {
            if idx("preset") == station && select("date").value() == date {
                return name;
            }
        }
    }
    "lab"
}

fn locating(busy: bool) {
    let button = el("locate");
    let _ = button.toggle_attribute_with_force("disabled", busy);
    set(
        "locateText",
        if busy {
            "Finding your location…"
        } else {
            "Use my location"
        },
    );
}

// Request once on a user gesture. A subsequent search, globe tap or replay
// invalidates the ticket even if the browser permission dialog is still open.
fn locate_once() {
    clear_query();
    let Ok(geo) = win().navigator().geolocation() else {
        set(
            "hint",
            "Location is unavailable here. Search for a city or tap the globe.",
        );
        return;
    };
    if !win().is_secure_context() || geo.is_null() || geo.is_undefined() {
        set(
            "hint",
            "Location requires a secure browser. Search for a city or tap the globe.",
        );
        return;
    }
    let ticket = app(|a| a.search);
    locating(true);
    set(
        "hint",
        "Allow location access for this forecast, or type a city instead.",
    );
    let options = web_sys::PositionOptions::new();
    options.set_enable_high_accuracy(false);
    options.set_maximum_age(60_000);
    options.set_timeout(12_000);
    let request = js_sys::Promise::new(&mut |success, error| {
        if let Err(e) = geo.get_current_position_with_error_callback_and_options(
            &success,
            Some(&error),
            &options,
        ) {
            let _ = error.call1(&JsValue::UNDEFINED, &e);
        }
    });
    spawn_local(async move {
        let result = JsFuture::from(request).await;
        if app(|a| a.search != ticket || a.open) {
            return;
        }
        locating(false);
        match result {
            Ok(value) => {
                let coords = value.unchecked_into::<web_sys::Position>().coords();
                if let Some((lat, lon)) = device_point(coords.latitude(), coords.longitude()) {
                    pick(format!("My location · {lat:.2}°, {lon:.2}°"), lat, lon);
                } else {
                    set(
                        "hint",
                        "Couldn’t read your position. Try again or search for a city.",
                    );
                }
            }
            Err(err) => {
                let code = js_sys::Reflect::get(&err, &"code".into())
                    .ok()
                    .and_then(|v| v.as_f64());
                set("hint",match code {
                    Some(1.) => "Location is blocked. Allow it in your site settings or search for a city.",
                    Some(3.) => "Location timed out. Try again or enter a city.",
                    _ => "Couldn’t get your location. Check location services or enter a city."
                });
            }
        }
    });
}
pub(super) fn clear_query() {
    locating(false);
    app(|a| {
        a.search += 1;
        a.results.clear();
        a.pin = None
    });
    html("places", "");
    hide("pin", true);
    set("hint", "");
}
pub(super) fn show_picker() {
    picker_at("home");
}
fn picker_at(target: &str) {
    stop();
    stop_field();
    let resume = app(|a| {
        a.generation += 1;
        a.evolve = false;
        a.open = false;
        a.active.is_some()
    });
    set("evolve", "Play paths");
    clear_query();
    input("town").set_value("");
    hide("archive", true);
    let _ = el("more").set_attribute("aria-expanded", "false");
    hide("chooser", false);
    hide("lab", true);
    hide("resume", !resume);
    hide("load", records().is_empty());
    set("saves", "");
    hide("weather", true);
    navigation::update(target);
    if !win().location().hash().unwrap_or_default().is_empty() {
        let _ = win().location().set_hash(target);
    }
    win().scroll_to_with_x_and_y(0., 0.);
}
pub(super) fn show_lab() {
    clear_query();
    let _ = input("town").blur();
    app(|a| a.open = true);
    hide("chooser", true);
    hide("lab", false);
    hide("recovery", true);
    controls();
    navigation::update(route());
    let _ = win().location().set_hash(route());
    win().scroll_to_with_x_and_y(0., 0.);
}
fn launch(name: String, lat: f64, lon: f64, live: bool) {
    app(|a| {
        a.city = (name, lat, lon);
        a.mode = live;
        a.modeled = false;
        a.latest = None;
    });
    earth::select(lat, lon);
    select("view").set_selected_index(0);
    sliders(Params::default());
    for key in [
        "why",
        "inputs",
        "analysis",
        "sensitivity",
        "ideal",
        "regional",
    ] {
        let _ = el(key).remove_attribute("open");
    }
    show_lab();
    load_case();
}
pub(super) fn pick(name: String, lat: f64, lon: f64) {
    launch(name, lat, lon, true);
}
fn open_replay(station: usize, date: &str) {
    let (_, name, lat, lon) = NETWORK[station];
    select("preset").set_selected_index(station as i32);
    select("date").set_value(date);
    launch(name.into(), lat, lon, false);
}
pub(super) fn point(lat: f64, lon: f64) {
    clear_query();
    input("town").set_value("");
    app(|a| a.pin = Some((lat, lon)));
    earth::select(lat, lon);
    set("coordinates", &format!("{lat:.3}°, {lon:.3}°"));
    set(
        "hint",
        "Globe selection · Check the coordinates before loading.",
    );
    hide("pin", false);
    let rect = el("pin").get_bounding_client_rect();
    let inset = el("startTabs").get_bounding_client_rect().height();
    if rect.top() < 0.
        || rect.bottom() + inset > doc().document_element().unwrap().client_height() as f64
    {
        el("pin").scroll_into_view_with_bool(rect.top() < 0.);
    }
}
pub(super) fn bind() {
    navigation::bind();
    click("locate", locate_once);
    html(
        "date",
        &(5..=11)
            .map(|d| format!(r#"<option value="2024-07-{d:02}">July {d}</option>"#))
            .collect::<String>(),
    );
    select("date").set_selected_index(3);
    let option = doc().create_element("option").unwrap();
    option.set_text_content(Some("January 18"));
    let _ = option.set_attribute("value", SNOW_DAY);
    let _ = option.set_attribute("hidden", "");
    let _ = el("date").append_child(&option);
    click("more", || {
        clear_query();
        let open = el("archive").has_attribute("hidden");
        if select("date").value() == SNOW_DAY {
            select("date").set_selected_index(3)
        }
        hide("archive", !open);
        let _ = el("more").set_attribute("aria-expanded", if open { "true" } else { "false" });
        set("saves", "");
        if open {
            el("archive").scroll_into_view_with_bool(false);
        }
    });
    click("replay", || {
        open_replay(idx("preset"), &select("date").value())
    });
    for (key, index, day) in DEMOS.into_iter().take(3) {
        click(&format!("try-{key}"), move || open_replay(index, day));
    }
    click("confirmPin", || {
        if let Some((y, x)) = app(|a| a.pin) {
            pick(format!("{y:.3}°, {x:.3}°"), y, x)
        }
    });
    click("change", show_picker);
    click("resume", || {
        show_lab();
        details();
        draw()
    });
    click("retry", load_case);
    click("fresh", load_case);
    for (id, modeled) in [("station", false), ("grid", true)] {
        click(id, move || {
            if app(|a| a.modeled != modeled) {
                app(|a| a.modeled = modeled);
                load_case()
            }
        })
    }
    click("homeLink", show_picker);
    click("networkLink", || {
        let _ = el("network").set_attribute("open", "");
    });
    on(&win(), "hashchange", |_| {
        let hash = win().location().hash().unwrap_or_default();
        let target = hash.trim_start_matches('#');
        if matches!(target, "" | "home" | "globe") {
            picker_at(if target == "globe" { "globe" } else { "home" });
            return;
        }
        if target == "results" {
            let _ = el("network").set_attribute("open", "");
        }
        if matches!(target, "film" | "results" | "about") {
            clear_query();
        }
        if let Some((_, index, day)) = DEMOS.into_iter().find(|d| d.0 == target) {
            if target != route() || !app(|a| a.open || a.active.is_some()) {
                open_replay(index, day);
                return;
            }
        }
        if (matches!(target, "lab" | "plot" | "tune" | "info") || target == route())
            && app(|a| !a.open && a.active.is_some())
        {
            app(|a| a.open = true);
            hide("chooser", true);
            hide("lab", false);
            controls();
            details();
            draw();
        }
        navigation::update(target);
    });
    on(&el("town"), "input", |_| {
        clear_query();
        let q = input("town").value();
        if q.trim().chars().count() < 2 || q.contains(',') {
            return;
        }
        let ticket = app(|a| a.search);
        let c = Closure::once_into_js(move || {
            if app(|a| a.search) == ticket {
                search();
            }
        });
        let _ = win().set_timeout_with_callback_and_timeout_and_arguments_0(c.unchecked_ref(), 360);
    });
    on(&el("search"), "submit", |e| {
        e.prevent_default();
        clear_query();
        search();
    });
    on(&el("places"), "click", |e| {
        if let Some(i) = clicked(&e) {
            if let Some((n, y, x)) = app(|a| a.results.get(i).cloned()) {
                pick(n, y, x)
            }
        }
    });
    on(&el("town"), "keydown", |e| {
        let key = js_sys::Reflect::get(&e, &"key".into())
            .ok()
            .and_then(|k| k.as_string());
        if key.as_deref() == Some("Escape") {
            navigation::cancel_search()
        }
        if key.as_deref() == Some("ArrowDown") {
            if let Some(item) = el("places").first_element_child() {
                e.prevent_default();
                let _ = item.unchecked_into::<web_sys::HtmlElement>().focus();
            }
        }
    });
}
pub(super) fn initial() {
    hide("load", records().is_empty());
    let hash = win().location().hash().unwrap_or_default();
    navigation::update(hash.trim_start_matches('#'));
    if hash == "#results" {
        let _ = el("network").set_attribute("open", "");
    }
    if let Some((_, index, day)) = DEMOS
        .into_iter()
        .find(|d| d.0 == hash.trim_start_matches('#'))
    {
        open_replay(index, day)
    } else if hash.is_empty() || hash == "#lab" {
        if let Some(i) = tracked_position() {
            restore(i)
        }
    }
}
