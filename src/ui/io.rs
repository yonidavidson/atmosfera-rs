use super::*;
use serde_json::Value;
pub(super) async fn get(url: &str) -> Result<String, String> {
    let err = || "Data request failed. Try again or use a bundled station replay.".to_string();
    let abort = web_sys::AbortController::new().map_err(|_| err())?;
    let init = web_sys::RequestInit::new();
    init.set_signal(Some(&abort.signal()));
    let timeout = Closure::once(move || abort.abort());
    let id = win()
        .set_timeout_with_callback_and_timeout_and_arguments_0(
            timeout.as_ref().unchecked_ref(),
            25000,
        )
        .unwrap();
    let reply = JsFuture::from(win().fetch_with_str_and_init(url, &init)).await;
    win().clear_timeout_with_handle(id);
    let r: Response = reply.map_err(|_| err())?.unchecked_into();
    if !r.ok() {
        return Err(format!(
            "Data provider returned HTTP {}. Try again or choose a replay.",
            r.status()
        ));
    }
    JsFuture::from(r.text().map_err(|_| err())?)
        .await
        .map_err(|_| err())?
        .as_string()
        .ok_or_else(err)
}
fn site_by_id(id: &str) -> Site {
    app(|a| a.sites.iter().find(|s| s.0 == id).unwrap().clone())
}
fn sorted(lat: f64, lon: f64) -> Vec<Site> {
    let mut sites = app(|a| {
        a.sites
            .iter()
            .filter(|s| km(lat, lon, s.1, s.2) < 90.)
            .cloned()
            .collect::<Vec<_>>()
    });
    sites.sort_by(|a, b| km(lat, lon, a.1, a.2).total_cmp(&km(lat, lon, b.1, b.2)));
    sites
}
pub(super) fn search() {
    let q = input("town").value().trim().to_owned();
    if q.trim().chars().count() < 2 {
        set("places", "Enter at least two characters.");
        return;
    }
    if let Some((y, x)) = q.split_once(',') {
        if let (Ok(y), Ok(x)) = (y.trim().parse::<f64>(), x.trim().parse::<f64>()) {
            if (-90.0..=90.).contains(&y) && (-180.0..=180.).contains(&x) {
                pick(format!("{y:.3}°, {x:.3}°"), y, x);
                return;
            }
            set(
                "places",
                "Latitude must be between −90 and 90, longitude between −180 and 180.",
            );
            return;
        }
    }
    let ticket = app(|a| {
        a.search += 1;
        a.search
    });
    hide("pin", true);
    set("places", "Searching…");
    spawn_local(async move {
        let url = format!(
            "https://geocoding-api.open-meteo.com/v1/search?name={}&count=6&language=en",
            String::from(js_sys::encode_uri_component(&q))
        );
        let response = get(&url).await;
        if ticket != app(|a| a.search) {
            return;
        }
        let mut list = vec![];
        let value: Value = response
            .as_ref()
            .ok()
            .and_then(|s| serde_json::from_str(s).ok())
            .unwrap_or_default();
        if let Some(items) = value["results"].as_array() {
            for v in items {
                if let (Some(n), Some(y), Some(x)) = (
                    v["name"].as_str(),
                    v["latitude"].as_f64(),
                    v["longitude"].as_f64(),
                ) {
                    let region = v["admin1"]
                        .as_str()
                        .filter(|r| *r != n)
                        .map(|r| format!(", {r}"))
                        .unwrap_or_default();
                    if list
                        .iter()
                        .any(|item: &(String, f64, f64)| km(item.1, item.2, y, x) < 1.)
                    {
                        continue;
                    }
                    list.push((
                        format!("{n}{region} · {}", v["country_code"].as_str().unwrap_or("")),
                        y,
                        x,
                    ))
                }
            }
        }
        if list.is_empty() {
            for (id, n, y, x) in NETWORK {
                if n.to_lowercase().contains(&q.to_lowercase()) || id.eq_ignore_ascii_case(&q) {
                    list.push((n.into(), y, x))
                }
            }
        }
        if list.is_empty() {
            set(
                "places",
                if response.is_err() {
                    "Search unavailable. Enter coordinates or select a point on the globe."
                } else {
                    "No match. Try a longer name or coordinates."
                },
            );
            return;
        }
        set("hint", "Select a result to start a live forecast.");
        html(
            "places",
            &list
                .iter()
                .enumerate()
                .map(|(i, (name, lat, lon))| {
                    format!(r#"<button data-i="{i}"><span>{}</span><small>{lat:.2}°, {lon:.2}°</small></button>"#, escaped(name))
                })
                .collect::<String>(),
        );
        app(|a| a.results = list)
    })
}
pub(super) fn load_case() {
    stop();
    stop_field();
    controls();
    let ticket = app(|a| {
        a.generation += 1;
        a.active = None;
        a.latest = None;
        a.nearby.clear();
        a.generation
    });
    navigation::ready(false);
    hide("weather", true);
    hide("recovery", true);
    heading(&app(|a| a.city.0.clone()));
    guide::progress(0, "active");
    set("status", "Finding a reporting station…");
    el("status").set_class_name("loading");
    hide("fieldtools", true);
    set("field", "");
    set("message", "");
    set("saves", "");
    if !app(|a| a.ready) {
        return;
    }
    set(
        "status",
        if app(|a| a.modeled) {
            "Reading local model estimates from the past week…"
        } else {
            "Reading the past week of weather reports…"
        },
    );

    spawn_local(async move {
        let res = prepare(ticket).await;
        if app(|a| a.generation) != ticket {
            return;
        }
        match res {
            Ok(e) => {
                el("status").set_class_name("");
                app(|a| {
                    a.step = a.h;
                    a.last_check = now();
                    a.active = Some(e)
                });
                navigation::ready(true);
                details();
                draw();
                app(|a| {
                    if a.loaded == 0. {
                        a.loaded = win().performance().unwrap().now()
                    }
                });
            }
            Err(msg) => {
                set("status", &msg);
                hide("recovery", false);
                hide("progress", true);
                el("status").set_class_name("error")
            }
        }
    });
}
async fn prepare(ticket: u32) -> Result<Experiment, String> {
    let replay = !app(|a| a.mode);
    let (name, lat, lon) = if replay {
        let (_, n, y, x) = NETWORK[idx("preset")];
        (n.to_string(), y, x)
    } else {
        app(|a| a.city.clone())
    };
    let cut = if replay {
        if select("date").value() == SNOW_DAY && NETWORK[idx("preset")].0 == "BIRK" {
            parse_time("2024-01-18 12:00").unwrap()
        } else {
            parse_time(&format!("{} 13:00", select("date").value()))
                .filter(|s| (DEMO - 3 * 86400..=DEMO + 3 * 86400).contains(s))
                .ok_or("Select July 5–11, 2024.")?
        }
    } else {
        now()
    };
    let modeled = !replay && app(|a| a.modeled);
    let mut neighbors = vec![];
    let mut neighbor_ids = vec![];
    let (site, raw) = if replay {
        let id = NETWORK[idx("preset")].0;
        let site = site_by_id(id);
        let winter = select("date").value() == SNOW_DAY;
        let file = if winter { "BIRK-winter" } else { id };
        let mut rows = metar(id, &get(&format!("data/{file}.csv")).await?);
        if !winter {
            if let Ok(codes) = get("data/weather.csv").await {
                annotate_weather(id, &mut rows, &codes)
            }
        }
        if id == "JFK" {
            for k in ["LGA", "EWR"] {
                let data = metar(k, &get(&format!("data/{k}.csv")).await?);
                if let Some(o) = data.into_iter().filter(|o| o.at <= cut).next_back() {
                    neighbor_ids.push(k.to_string());
                    neighbors.push(Neighbor::new(&site, &site_by_id(k), o))
                }
            }
        }
        (site, rows)
    } else if modeled {
        let s = get(&grid_url(lat, lon, 8, false)).await?;
        let meta: Value = serde_json::from_str(&s).map_err(|_| "Grid data unavailable")?;
        (
            Site(
                "GRID".into(),
                meta["latitude"].as_f64().unwrap_or(lat),
                meta["longitude"].as_f64().unwrap_or(lon),
                meta["elevation"].as_f64(),
                "Open-Meteo best match".into(),
            ),
            grid(&s),
        )
    } else {
        let candidates: Vec<_> = sorted(lat, lon).into_iter().take(3).collect();
        if candidates.is_empty() {
            return Err("No airport in the station catalog within 90 km. Select Local model grid for estimates at this point.".into());
        }
        let ids = candidates
            .iter()
            .map(|s| s.0.as_str())
            .collect::<Vec<_>>()
            .join("&station=");
        set("status", "Checking nearby airport reports…");
        let text = get(&station_url(&ids, cut - 8 * 86400, cut)).await?;
        if app(|a| a.generation) != ticket {
            return Err("Cancelled".into());
        }
        candidates.into_iter().find_map(|site|{
            let rows=metar(&site.0,&text);
            let fresh=rows.iter().any(|o|o.at<=cut && cut-o.at<=10800);
            (fresh && rows.iter().filter(|o|o.at<=cut && o.at>cut-7*86400).count()>=24).then_some((site,rows))
        }).ok_or("No recent series at the nearest airports. Select Local model grid for estimates at this point.")?
    };
    let history: Vec<_> = raw.iter().copied().filter(|o| o.at <= cut).collect();
    if !modeled && !replay {
        if let Some(initial) = history.last() {
            set(
                "status",
                "Checking if wind is bringing in warmer or cooler air…",
            );
            let other: Vec<_> = sorted(site.1, site.2)
                .into_iter()
                .filter(|b| {
                    b.0 != site.0
                        && km(site.1, site.2, b.1, b.2) > 2.
                        && b.3.zip(site.3).is_some_and(|(z, y)| (z - y).abs() < 150.)
                })
                .take(2)
                .collect();
            if !other.is_empty() {
                let id = other
                    .iter()
                    .map(|s| s.0.as_str())
                    .collect::<Vec<_>>()
                    .join("&station=");
                if let Ok(text) = get(&iem(&id, cut - 86400, cut)).await {
                    for b in other {
                        if let Some(o) = metar(&b.0, &text)
                            .into_iter()
                            .rfind(|o| o.at <= initial.at && initial.at - o.at <= 3600)
                        {
                            neighbors.push(Neighbor::new(&site, &b, o));
                            neighbor_ids.push(b.0)
                        }
                    }
                }
            }
        }
    }
    if app(|a| a.generation) != ticket {
        return Err("Cancelled".into());
    }
    guide::progress(1, "active");
    set("status", "Calculating 17 forecast paths in this browser…");
    let run = app(|a| forecast(&history, &neighbors, cut, 72, params(), &a.norm, &site.0))
        .map_err(|m| {
            if replay {
                format!("{m}. Try another replay date. No gap was filled.")
            } else {
                m.into()
            }
        })?;
    let professional = if replay {
        vec![]
    } else {
        if app(|a| a.generation) != ticket {
            return Err("Cancelled".into());
        }
        guide::progress(2, "active");
        set(
            "status",
            "Forecast ready. Loading the professional forecast for comparison…",
        );
        get(&grid_url(site.1, site.2, 0, true))
            .await
            .map(|s| grid(&s).into_iter().filter(|o| o.at > cut).collect())
            .unwrap_or_default()
    };
    let mut e = Experiment {
        horizon: app(|a| a.h),
        neighbor_ids,
        site,
        name,
        lat,
        lon,
        cut,
        history,
        neighbors,
        run,
        modeled,
        replay,
        issued: now(),
        professional,
        observed: vec![],
    };
    if replay {
        e.extend(&raw, i64::MAX)
    }
    Ok(e)
}
pub(super) fn station_url(id: &str, start: i64, end: i64) -> String {
    iem(id, start, end).replace("&data=feel&", "&data=feel&data=wxcodes&")
}
pub(super) fn refresh() {
    let Some((ticket, url, cut, recent)) = app(|a| {
        let e = a.active.as_ref()?;
        if e.replay {
            return None;
        }
        let cut = now();
        a.last_check = cut;
        Some((
            a.generation,
            if e.modeled {
                grid_url(e.lat, e.lon, 8, false)
            } else {
                station_url(&e.site.0, e.cut, cut.min(e.cut + 4 * 86400))
            },
            cut,
            (!e.modeled && cut > e.cut + 4 * 86400)
                .then(|| station_url(&e.site.0, cut - 86400, cut)),
        ))
    }) else {
        return;
    };
    set("message", "Checking for later data…");
    spawn_local(async move {
        let r = get(&url).await;
        let recent = if let Some(next) = recent {
            if ticket != app(|a| a.generation) {
                return;
            }
            get(&next).await.ok()
        } else {
            None
        };
        if ticket != app(|a| a.generation) {
            return;
        }
        let Ok(raw) = r else {
            set(
                "message",
                "Could not reach the provider. Your original forecast is unchanged.",
            );
            return;
        };
        app(|a| {
            if let Some(e) = a.active.as_mut() {
                let mut data = if e.modeled {
                    grid(&raw)
                } else {
                    metar(&e.site.0, &raw)
                };
                if let Some(now) = recent {
                    data.extend(metar(&e.site.0, &now));
                }
                if data.is_empty() {
                    set(
                        "message",
                        "No usable data returned. Your saved forecast is unchanged.",
                    );
                    return;
                }
                a.latest = data
                    .iter()
                    .filter(|o| o.at <= cut && o.at > e.run.initial.at)
                    .next_back()
                    .copied()
                    .or(a.latest);
                e.extend(&data, cut);
                set("message", &format!("Last checked at {} UTC.", stamp(cut)));
                if is_tracked(e) {
                    update_matches(e);
                }
            }
        });
        details();
        draw()
    })
}
const KEY: &str = "atmosfera.v2";
fn store() -> Option<web_sys::Storage> {
    win().local_storage().ok().flatten()
}
pub(super) fn records() -> Vec<Experiment> {
    store()
        .and_then(|s| s.get_item(KEY).ok().flatten())
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}
const FOLLOW: &str = "atmosfera.tracking";
fn identity(e: &Experiment) -> String {
    format!(
        "{}|{}|{}|{}|{}|{}|{:?}",
        e.site.0, e.lat, e.lon, e.cut, e.issued, e.replay, e.run.params
    )
}
pub(super) fn is_tracked(e: &Experiment) -> bool {
    !e.replay
        && store()
            .and_then(|s| s.get_item(FOLLOW).ok().flatten())
            .is_some_and(|id| id == identity(e))
}
pub(super) fn tracked_position() -> Option<usize> {
    records().iter().position(is_tracked)
}
fn write_records(v: &[Experiment]) -> bool {
    store().is_some_and(|s| s.set_item(KEY, &serde_json::to_string(v).unwrap()).is_ok())
}
pub(super) fn update_matches(e: &Experiment) {
    let mut v = records();
    if let Some(old) = v.iter_mut().find(|r| identity(r) == identity(e)) {
        old.extend(&e.observed, now());
        old.horizon = e.horizon;
        if !write_records(&v) {
            set(
                "message",
                "Storage is full. Export JSON to keep the latest matches.",
            )
        }
    }
}
pub(super) fn save() {
    let Some(e) = app(|a| a.active.clone()) else {
        return;
    };
    if is_tracked(&e) {
        if store().is_some_and(|s| s.remove_item(FOLLOW).is_ok()) {
            set(
                "message",
                "Tracking stopped. The original forecast is still in Saved runs.",
            );
            details()
        }
        return;
    }
    let mut v = records();
    let replacing = v.iter().any(is_tracked);
    let id = identity(&e);
    if let Some(old) = v.iter_mut().find(|r| identity(r) == id) {
        old.horizon = e.horizon;
        old.extend(&e.observed, now());
    } else {
        if v.len() >= 14 {
            set(
                "message",
                "Storage limit reached. Remove an old saved run or export JSON.",
            );
            return;
        }
        v.insert(0, e.clone());
    }
    if !write_records(&v) {
        set(
            "message",
            "Browser storage unavailable. Export JSON to keep a copy.",
        );
        return;
    }
    if e.replay {
        set("message", "Replay saved in this browser.")
    } else if store().is_some_and(|s| s.set_item(FOLLOW, &id).is_ok()) {
        set(
            "message",
            if replacing {
                "Your previous forecast is in Saved runs."
            } else {
                ""
            },
        )
    } else {
        set(
            "message",
            "Saved locally. Automatic resume was unavailable.",
        )
    }
    details()
}
pub(super) fn saved() {
    let v = records();
    if v.is_empty() {
        set("saves", "No experiments saved here yet.");
        return;
    }
    html("saves",&v.iter().enumerate().map(|(i,e)|format!(r#"<div><button data-i="{i}"><span>{}</span><small>{} · {} UTC</small></button><button data-i="{}" aria-label="Delete run {}">Remove</button></div>"#,escaped(&e.name),if e.replay{"Replay"}else if is_tracked(e){"Tracking"}else if e.modeled{"Grid"}else{"Station"},stamp(e.run.initial.at),i+100,i+1)).collect::<String>())
}
pub(super) fn restore(i: usize) {
    let mut v = records();
    if i >= 100 {
        if i - 100 < v.len()
            && win()
                .confirm_with_message("Remove this local copy?")
                .unwrap_or(false)
        {
            let removed = v.remove(i - 100);
            if is_tracked(&removed) {
                if let Some(s) = store() {
                    let _ = s.remove_item(FOLLOW);
                }
            }
            if let Some(s) = store() {
                let _ = s.set_item(KEY, &serde_json::to_string(&v).unwrap());
            }
            saved()
        }
        return;
    }
    let Some(e) = v.get(i).cloned() else { return };
    stop();
    stop_field();
    hide("fieldtools", true);
    sliders(e.run.params);
    let live = !e.replay;
    select("view").set_selected_index(0);
    earth::select(e.lat, e.lon);
    app(|a| a.modeled = e.modeled);
    if e.replay {
        select("preset").set_selected_index(
            NETWORK
                .iter()
                .position(|n| n.0 == e.site.0)
                .unwrap_or_default() as i32,
        );
        select("date").set_value(&stamp(e.cut)[..10])
    }
    app(|a| {
        a.city = (e.name.clone(), e.lat, e.lon);
        a.mode = !e.replay;
        a.h = e.horizon;
        a.generation += 1;
        a.step = a.h;
        a.latest = None;
        a.active = Some(e);
        a.nearby.clear()
    });
    set("field", "");
    set("saves", "");
    set("message", "Restored the original run.");
    show_lab();
    el("status").set_class_name("");
    navigation::ready(true);
    details();
    draw();
    if live {
        refresh()
    }
}
pub(super) fn export(ext: &str) {
    let Some((name, s)) = app(|a| {
        a.active.as_ref().map(|e| {
            let data = if ext == "csv" {
                e.csv()
            } else {
                serde_json::to_string_pretty(e).unwrap()
            };
            (
                format!("atmosfera-{}-{}.{ext}", e.site.0, e.run.initial.at),
                data,
            )
        })
    }) else {
        return;
    };
    let parts = js_sys::Array::new();
    parts.push(&s.into());
    let blob = web_sys::Blob::new_with_str_sequence(&parts).unwrap();
    let url = web_sys::Url::create_object_url_with_blob(&blob).unwrap();
    let a: web_sys::HtmlAnchorElement = doc().create_element("a").unwrap().unchecked_into();
    a.set_href(&url);
    a.set_download(&name);
    a.click();
    let later = Closure::once_into_js(move || {
        let _ = web_sys::Url::revoke_object_url(&url);
    });
    let _ =
        win().set_timeout_with_callback_and_timeout_and_arguments_0(later.unchecked_ref(), 30000);
}
pub(super) fn field(pressure: bool) {
    stop_field();
    input("advance").set_value("0");
    let Some((gen, site, cut, replay)) = app(|a| {
        a.active
            .as_ref()
            .map(|e| (a.generation, e.site.clone(), e.cut, e.replay))
    }) else {
        return;
    };
    if app(|a| !a.nearby.is_empty()) {
        field_draw(pressure, replay);
        return;
    }
    set("field", "Loading spatial estimates…");
    spawn_local(async move {
        let mut ys = vec![];
        let mut xs = vec![];
        for j in -2..=2 {
            for i in -2..=2 {
                ys.push(format!("{:.4}", (site.1 - j as f64 * 0.2).clamp(-90., 90.)));
                xs.push(format!(
                    "{:.4}",
                    (site.2 + i as f64 * 0.2 + 180.).rem_euclid(360.) - 180.
                ));
            }
        }
        let base = if replay {
            "https://archive-api.open-meteo.com/v1/archive"
        } else {
            "https://api.open-meteo.com/v1/forecast"
        };
        let d = stamp(cut);
        let date = &d[..10];
        let model = if replay { "&models=era5" } else { "" };
        let url=format!("{base}?latitude={}&longitude={}&hourly=temperature_2m,pressure_msl,wind_speed_10m,wind_direction_10m&wind_speed_unit=ms&start_date={date}&end_date={date}&timeformat=unixtime{model}",ys.join(","),xs.join(","));
        let r = get(&url).await;
        if app(|a| a.generation) != gen {
            return;
        }
        let xs: Vec<Value> = r
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        let pts: Vec<_> = xs
            .iter()
            .filter_map(|x| nearest(&grid(&x.to_string()), cut / 3600 * 3600))
            .collect();
        if pts.len() != 25 {
            set(
                "field",
                "The grid was unavailable or incomplete. No cells were filled in.",
            );
            return;
        }
        app(|a| a.nearby = pts);
        field_draw(pressure, replay)
    })
}
