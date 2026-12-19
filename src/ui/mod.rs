//! The WebAssembly client. DOM callbacks and network adapters live here.
//! No client-side scripting beyond wasm-bindgen's generated loader.
use crate::{data::*, earth, experiment::*, model::*, score::*};
use std::cell::RefCell;
use wasm_bindgen::{prelude::*, JsCast};
use wasm_bindgen_futures::{spawn_local, JsFuture};
use web_sys::{window, Element, Event, HtmlInputElement, HtmlSelectElement, Response};
mod atmosphere;
mod guide;
mod io;
mod location;
mod navigation;
use location::*;
mod render;
use io::*;
use render::*;
type Row = (String, usize, Score);
const LEADS: [usize; 6] = [1, 6, 12, 24, 48, 72];
#[derive(Default)]
struct App {
    sites: Vec<Site>,
    norm: Normals,
    mode: bool,
    modeled: bool,
    open: bool,
    pin: Option<(f64, f64)>,
    latest: Option<Obs>,
    city: (String, f64, f64),
    h: usize,
    step: usize,
    active: Option<Experiment>,
    playing: bool,
    generation: u32,
    search: u32,
    results: Vec<(String, f64, f64)>,
    scores: [Vec<Row>; 2],
    scores_ready: [bool; 2],
    ready: bool,
    nearby: Vec<Obs>,
    last_check: i64,
    frames: u32,
    first: f64,
    last: f64,
    loaded: f64,
    flow: bool,
    evolve: bool,
    paths: Vec<([f64; 3], [f64; 3])>,
}
thread_local! {static APP:RefCell<App>=RefCell::new(App{h:24,step:24,city:("New York".into(),40.7128,-74.006),..App::default()});}
fn app<T>(f: impl FnOnce(&mut App) -> T) -> T {
    APP.with(|a| f(&mut a.borrow_mut()))
}
fn win() -> web_sys::Window {
    window().unwrap()
}
fn doc() -> web_sys::Document {
    win().document().unwrap()
}
fn el(key: &str) -> Element {
    doc().get_element_by_id(key).unwrap()
}
fn input(key: &str) -> HtmlInputElement {
    el(key).unchecked_into()
}
fn select(key: &str) -> HtmlSelectElement {
    el(key).unchecked_into()
}
fn idx(key: &str) -> usize {
    select(key).selected_index().max(0) as usize
}
fn set(key: &str, msg: &str) {
    el(key).set_text_content(Some(msg))
}
fn html(key: &str, msg: &str) {
    el(key).set_inner_html(msg)
}
fn hide(key: &str, b: bool) {
    let _ = el(key).toggle_attribute_with_force("hidden", b);
}
fn now() -> i64 {
    (js_sys::Date::now() / 1000.) as i64
}
fn escaped(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}
fn pressed(key: &str, b: bool) {
    let _ = el(key).set_attribute("aria-pressed", if b { "true" } else { "false" });
}
fn on(target: &web_sys::EventTarget, name: &str, f: impl FnMut(Event) + 'static) {
    let c = Closure::wrap(Box::new(f) as Box<dyn FnMut(Event)>);
    target
        .add_event_listener_with_callback(name, c.as_ref().unchecked_ref())
        .unwrap();
    c.forget()
}
fn click(key: &str, mut f: impl FnMut() + 'static) {
    on(&el(key), "click", move |_| f())
}
fn change(key: &str, mut f: impl FnMut() + 'static) {
    on(&el(key), "change", move |_| f())
}
fn clicked(e: &Event) -> Option<usize> {
    e.target()?
        .dyn_into::<Element>()
        .ok()?
        .closest("[data-i]")
        .ok()??
        .get_attribute("data-i")?
        .parse()
        .ok()
}
fn timer(ms: i32, f: impl FnMut() + 'static) {
    let c = Closure::wrap(Box::new(f) as Box<dyn FnMut()>);
    win()
        .set_interval_with_callback_and_timeout_and_arguments_0(c.as_ref().unchecked_ref(), ms)
        .unwrap();
    c.forget()
}
fn params() -> Params {
    let val = |n| input(&format!("p{n}")).value_as_number();
    Params {
        temp: val(0),
        pressure: val(1),
        humidity: val(2),
        angle: val(3),
        memory: val(4),
        transport: val(5),
    }
}
fn sliders(cfg: Params) {
    let inputs = [
        ("Temperature", cfg.temp, 0., 1., 0.05),
        ("Pressure", cfg.pressure, 0., 2., 0.1),
        ("Relative humidity", cfg.humidity, 0., 5., 0.5),
        ("Wind direction", cfg.angle, 0., 10., 0.5),
        ("Anomaly memory", cfg.memory, 2., 48., 1.),
        ("Transport weight", cfg.transport, 0., 1., 0.05),
    ];
    let mut s = String::new();
    for (i, (name, v, min, max, step)) in inputs.iter().enumerate() {
        s += &format!(
            r#"<label for="p{i}">{name}<output id="out{i}"></output></label><input id="p{i}" type="range" min="{min}" max="{max}" step="{step}" value="{v}">"#
        )
    }
    html("params", &s);
    show_values()
}
fn show_values() {
    for (i, unit) in ["°C", "hPa", "pp", "°", "h", ""].iter().enumerate() {
        let v = input(&format!("p{i}")).value();
        let sign = if i < 4 { "±" } else { "" };
        set(&format!("out{i}"), &format!("{sign}{v} {unit}"))
    }
}
pub fn locate(lat: f64, lon: f64) {
    point(lat, lon)
}
fn controls() {
    let live = app(|a| a.mode);
    hide("check", !live);
    hide("fresh", !live);
    let modeled = app(|a| a.modeled);
    hide("provider", !live);
    pressed("station", !modeled);
    pressed("grid", modeled);
    set(
        "tag",
        if !live {
            "Historical replay"
        } else {
            "Live forecast"
        },
    );
}
fn stop() {
    app(|a| a.playing = false);
    set("play", "Play hours")
}
fn inspect(h: usize) {
    stop();
    app(|a| a.step = h.min(a.h));
    draw()
}
fn play() {
    if app(|a| a.playing) {
        stop();
        return;
    }
    app(|a| {
        if a.step >= a.h {
            a.step = 0
        }
        a.playing = true
    });
    set("play", "Pause");
    draw()
}
fn rerun(start: bool) {
    stop();
    let result = app(|a| {
        let Some(e) = a.active.as_mut() else {
            return Err("Choose a location first");
        };
        if !e.replay && now() - e.cut > 10800 {
            return Err("Reload live conditions to start a new forecast. Restored predictions remain available for checking.");
        }
        let r = forecast(
            &e.history,
            &e.neighbors,
            e.cut,
            72,
            params(),
            &a.norm,
            &e.site.0,
        )?;
        e.run = r;
        if !e.replay && start {
            a.generation += 1;
            e.issued = now();
            e.observed.clear();
        }
        a.step = if start { 0 } else { a.h };
        Ok(())
    });
    if let Err(m) = result {
        set("message", m);
        return;
    }
    details();
    draw();
    if start {
        if app(|a| a.mode) {
            set(
                "message",
                "New settings created a new forecast. Save it to track this version.",
            )
        }
        if navigation::compact() {
            let _ = win().location().set_hash("plot");
            navigation::update("plot");
        } else {
            el("plot").scroll_into_view();
        }
        play()
    }
}
#[wasm_bindgen(start)]
pub fn start() {
    std::panic::set_hook(Box::new(|p| {
        web_sys::console::error_1(&p.to_string().into())
    }));
    earth::start();
    demos();
    html(
        "preset",
        &NETWORK
            .iter()
            .map(|(id, name, _, _)| format!("<option>{name} · {id}</option>"))
            .collect::<String>(),
    );
    html(
        "horizons",
        &LEADS
            .iter()
            .enumerate()
            .map(|(i, h)| format!(r#"<button data-i="{i}" id="h{h}">{h}h</button>"#))
            .collect::<String>(),
    );
    html(
        "lead",
        &LEADS
            .iter()
            .map(|h| format!("<option>{h} h</option>"))
            .collect::<String>(),
    );
    select("lead").set_selected_index(3);
    select("which").set_selected_index(1);
    select("compare").set_selected_index(3);
    sliders(Params::default());
    on(&el("params"), "input", |_| show_values());
    on(&el("horizons"), "click", |e| {
        if let Some(i) = clicked(&e) {
            app(|a| {
                a.h = LEADS[i];
                if let Some(e) = &mut a.active {
                    e.horizon = a.h;
                    if is_tracked(e) {
                        update_matches(e);
                    }
                }
            });
            inspect(LEADS[i]);
            details()
        }
    });
    location::bind();
    atmosphere::bind();
    location::initial();
    on(&el("time"), "input", |_| {
        inspect(input("time").value_as_number() as usize)
    });
    for ev in ["pointerdown", "pointermove"] {
        on(&el("graph"), ev, move |e| {
            let p: web_sys::PointerEvent = e.unchecked_into();
            if ev == "pointermove" && p.buttons() == 0 {
                return;
            }
            // The SVG is regenerated on each frame. Keep the pointer on
            // its stable parent so a touch drag survives the redraw.
            if ev == "pointerdown" {
                let _ = el("graph").set_pointer_capture(p.pointer_id());
            }
            let r = el("graph").get_bounding_client_rect();
            let x = (p.client_x() as f64 - r.left() - 43.) / (r.width() - 58.);
            inspect(app(|a| (x.clamp(0., 1.) * a.h as f64).round() as usize))
        })
    }
    click("play", play);
    click("trend", || select("view").set_selected_index(0));

    click("apply", || {
        select("view").set_selected_index(2);
        rerun(true)
    });
    click("reset", || {
        sliders(Params::default());
        rerun(true)
    });
    change("view", draw);
    click("check", refresh);
    click("save", save);
    click("load", || {
        location::clear_query();
        hide("archive", true);
        let _ = el("more").set_attribute("aria-expanded", "false");
        if el("saves").child_element_count() > 0 {
            set("saves", "")
        } else {
            saved();
            el("saves").scroll_into_view();
        }
    });
    on(&el("saves"), "click", |e| {
        if let Some(i) = clicked(&e) {
            restore(i)
        }
    });
    for id in ["csv", "json"] {
        click(id, move || export(id))
    }
    for id in ["lead", "which", "compare"] {
        change(id, board)
    }
    for id in ["fieldT", "fieldP"] {
        click(id, move || field(id == "fieldP"))
    }
    click("bench", benchmark);
    let chapters = [
        (0, "Opening"),
        (14, "The atmosphere"),
        (32, "JFK"),
        (49, "The model"),
        (65, "Butterfly effect"),
        (84, "Ensembles"),
        (102, "Results"),
        (128, "Your turn"),
    ];
    html(
        "chapters",
        &chapters
            .iter()
            .map(|(s, t)| {
                format!(
                    r#"<button data-i="{s}">{}:{:02} · {t}</button>"#,
                    s / 60,
                    s % 60
                )
            })
            .collect::<String>(),
    );
    on(&el("chapters"), "click", |e| {
        if let Some(s) = clicked(&e) {
            let v: web_sys::HtmlVideoElement = el("movie").unchecked_into();
            v.set_current_time(s as f64);
            let _ = v.play();
        }
    });
    on(&win(), "resize", |_| {
        if app(|a| a.open) {
            draw()
        }
    });
    timer(280, || {
        if doc().hidden() {
            return;
        }
        if app(|a| a.playing) {
            if app(|a| {
                a.step = (a.step + 1).min(a.h);
                a.step == a.h
            }) {
                stop()
            }
            draw()
        }
    });
    timer(60000, || {
        if !doc().hidden()
            && app(|a| {
                a.open
                    && a.mode
                    && now() - a.last_check >= 900
                    && a.active.as_ref().is_some_and(is_tracked)
            })
        {
            refresh()
        }
    });
    spawn_local(async {
        let data = get("data/stations.json").await.unwrap_or_default();
        let sites = stations(&data);
        if sites.is_empty() {
            set(
                if app(|a| a.open) { "status" } else { "hint" },
                "Station catalog unavailable. Reload the page to retry.",
            );
            return;
        }
        let norm = get("data/normal.json")
            .await
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        app(|a| {
            a.sites = sites;
            a.norm = norm;
            a.ready = true
        });
        if app(|a| a.open && a.active.is_none()) {
            load_case()
        }
        for (i, k) in ["replay", "live"].iter().enumerate() {
            let rows = get(&format!("data/{k}.json"))
                .await
                .ok()
                .and_then(|s| serde_json::from_str(&s).ok())
                .unwrap_or_default();
            app(|a| {
                a.scores[i] = rows;
                a.scores_ready[i] = true;
            });
            if i == 1 {
                guide::record()
            }
            board()
        }
    })
}
fn stop_field() {
    app(|a| a.flow = false);
    set("movefield", "Animate")
}
fn demos() {
    let (mut l, mut r) = ([1., 1., 1.], [1.0001, 1., 1.]);
    app(|a| {
        for _ in 0..=8000 {
            a.paths.push((l, r));
            l = crate::transport::lorenz_step(l, 0.005);
            r = crate::transport::lorenz_step(r, 0.005)
        }
    });
    orbit();
    click("evolve", || {
        if input("moment").value() == "400" {
            input("moment").set_value("0")
        }
        let on = app(|a| {
            a.evolve = !a.evolve;
            a.evolve
        });
        set("evolve", if on { "Pause" } else { "Play paths" })
    });
    on(&el("moment"), "input", |_| {
        app(|a| a.evolve = false);
        set("evolve", "Play paths");
        orbit()
    });
    on(&el("advance"), "input", |_| {
        stop_field();
        field_draw(false, !app(|a| a.mode))
    });
    click("movefield", || {
        if input("advance").value() == "180" {
            input("advance").set_value("0")
        }
        let on = app(|a| {
            a.flow = !a.flow;
            a.flow
        });
        set("movefield", if on { "Pause" } else { "Animate" })
    });
    timer(95, || {
        if doc().hidden() {
            return;
        }
        if app(|a| a.flow) {
            let v = input("advance").value_as_number() as u32 + 5;
            input("advance").set_value(&v.to_string());
            field_draw(false, !app(|a| a.mode));
            if v >= 180 {
                stop_field()
            }
        }
        if app(|a| a.evolve) {
            let v = input("moment").value_as_number() as u32 + 1;
            input("moment").set_value(&v.to_string());
            orbit();
            if v >= 400 {
                app(|a| a.evolve = false);
                set("evolve", "Play paths")
            }
        }
    })
}
fn orbit() {
    let n = input("moment").value_as_number() as usize * 20;
    let mut svg = String::from(r#"<svg viewBox="0 0 640 400">"#);
    app(|a| {
        for (i, c) in ["#86e5ff", "#ffc18c"].iter().enumerate() {
            let mut d = String::new();
            let mut pos = (0., 0.);
            for &(x, y) in a.paths[n.saturating_sub(2400)..=n].iter().step_by(2) {
                let p = if i == 0 { x } else { y };
                pos = (320. + 14. * p[0], 380. - 7. * p[2]);
                d += &format!("{:.1},{:.1} ", pos.0, pos.1);
            }
            svg += &format!(
                r#"<polyline points="{d}" fill="none" stroke="{c}" opacity=".82" stroke-width="1.65"/><circle cx="{}" cy="{}" r="6" fill="{c}"/>"#,
                pos.0, pos.1
            )
        }
        let (x, y) = a.paths[n];
        let distance = (0..3).map(|i| (x[i] - y[i]).powi(2)).sum::<f64>().sqrt();
        set("separation", &format!("3D separation · {distance:.5}"));
    });
    svg += "</svg>";
    html("orbits", &svg);
    set("clock", &format!("t={:.1}", n as f64 * 0.005))
}
pub(super) fn count_frame(now: f64) {
    app(|a| {
        if a.frames < 90 {
            if a.frames == 0 || now - a.last > 500. {
                a.frames = 0;
                a.first = now
            }
            a.last = now;
            a.frames += 1
        }
    })
}
