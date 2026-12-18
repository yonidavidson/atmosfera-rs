//! Input adapters. A missing value stays missing, even when plotted.
use serde::{Deserialize, Serialize};
use time::{macros::format_description, OffsetDateTime, PrimitiveDateTime};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Site(pub String, pub f64, pub f64, pub Option<f64>, pub String);
pub const NETWORK: [(&str, &str, f64, f64); 10] = [
    ("JFK", "New York", 40.7128, -74.006),
    ("LLBG", "Tel Aviv", 32.0853, 34.7818),
    ("LLHA", "Pardes Hanna", 32.475, 34.977),
    ("EGLL", "London", 51.5072, -0.1276),
    ("BIRK", "Reykjavík", 64.1466, -21.9426),
    ("WSSS", "Singapore", 1.3521, 103.8198),
    ("RJTT", "Tokyo", 35.6762, 139.6503),
    ("OMDB", "Dubai", 25.2048, 55.2708),
    ("LOWI", "Innsbruck", 47.2692, 11.4041),
    ("TJSJ", "San Juan", 18.4655, -66.1057),
];
pub const DEMO: i64 = 1720443600; // 8 July 2024 at 13:00 UTC, just after the 12 UTC reports
/// Keep raw device precision out of requests, saved runs and exports.
pub fn device_point(lat: f64, lon: f64) -> Option<(f64, f64)> {
    if !(-90.0..=90.).contains(&lat) || !(-180.0..=180.).contains(&lon) {
        return None;
    }
    Some(((100. * lat).round() / 100., (100. * lon).round() / 100.))
}
pub fn km(a: f64, b: f64, c: f64, d: f64) -> f64 {
    let r = f64::to_radians;
    let h = (r(c - a) / 2.).sin().powi(2) + r(a).cos() * r(c).cos() * (r(d - b) / 2.).sin().powi(2);
    12742. * h.clamp(0., 1.).sqrt().asin()
}
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Obs {
    pub at: i64,
    pub t: f64,
    pub td: Option<f64>,
    pub rh: Option<f64>,
    pub wind: Option<f64>,
    pub dir: Option<f64>,
    /// Altimeter setting for METAR or mean sea level pressure for grid data.
    pub p: Option<f64>,
    pub mm: Option<f64>,
    pub feels: Option<f64>,
    pub cloud: Option<f64>,
    pub sun: Option<f64>,
    // Display only. Never infer phase from temperature or accumulated precipitation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weather: Option<Weather>,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Weather {
    Rain,
    Snow,
    Mixed,
    Fog,
}

pub fn weather_code(codes: &str) -> Option<Weather> {
    let (mut rain, mut snow, mut fog) = (false, false, false);
    for raw in codes.split_whitespace() {
        let group = raw.trim_start_matches(['-', '+']);
        if group.starts_with("VC") || group.starts_with("RE") {
            continue;
        }
        for code in group.as_bytes().chunks_exact(2) {
            rain |= matches!(code, b"RA" | b"DZ");
            snow |= matches!(code, b"SN" | b"SG");
            fog |= matches!(code, b"FG" | b"BR");
        }
    }
    match (rain, snow, fog) {
        (true, true, _) => Some(Weather::Mixed),
        (_, true, _) => Some(Weather::Snow),
        (true, _, _) => Some(Weather::Rain),
        (_, _, true) => Some(Weather::Fog),
        _ => None,
    }
}
fn wmo(code: Option<f64>) -> Option<Weather> {
    match code? as i32 {
        45 | 48 => Some(Weather::Fog),
        51 | 53 | 55 | 56 | 57 | 61 | 63 | 65 | 66 | 67 | 80..=82 => Some(Weather::Rain),
        71 | 73 | 75 | 77 | 85 | 86 => Some(Weather::Snow),
        _ => None,
    }
}
pub fn annotate_weather(id: &str, data: &mut [Obs], csv: &str) {
    for row in csv.lines().skip(1) {
        let mut cells = row.split(',');
        if cells.next() != Some(id) {
            continue;
        }
        if let (Some(at), Some(code)) = (cells.next().and_then(parse_time), cells.next()) {
            if let Ok(i) = data.binary_search_by_key(&at, |o| o.at) {
                data[i].weather = weather_code(code)
            }
        }
    }
}
pub fn dt(s: i64) -> OffsetDateTime {
    OffsetDateTime::from_unix_timestamp(s).unwrap()
}
pub fn stamp(s: i64) -> String {
    dt(s)
        .format(format_description!("[year]-[month]-[day] [hour]:[minute]"))
        .unwrap()
}
pub fn parse_time(s: &str) -> Option<i64> {
    Some(
        PrimitiveDateTime::parse(
            s,
            format_description!("[year]-[month]-[day] [hour]:[minute]"),
        )
        .ok()?
        .assume_utc()
        .unix_timestamp(),
    )
}
pub fn metar(id: &str, s: &str) -> Vec<Obs> {
    let mut result = Vec::new();
    let columns = match s.lines().next().map(str::trim_end) {
        Some("station,valid,tmpf,dwpf,relh,drct,sknt,p01i,alti,mslp,feel") => 11,
        Some("station,valid,tmpf,dwpf,relh,drct,sknt,p01i,alti,mslp,feel,wxcodes") => 12,
        _ => return result,
    };
    for line in s.lines().skip(1) {
        let f: Vec<_> = line.split(',').collect();
        if f.len() != columns || f[0] != id {
            continue;
        }
        let n = |i: usize, min: f64, max: f64| {
            f[i].trim()
                .parse::<f64>()
                .ok()
                .filter(|x| (min..=max).contains(x))
        };
        let c = |v: f64| (v - 32.) / 1.8;
        if let (Some(at), Some(tf)) = (parse_time(f[1]), n(2, -130., 145.)) {
            result.push(Obs {
                at,
                t: c(tf),
                td: n(3, -150., 115.).map(c),
                rh: n(4, 0., 100.),
                wind: n(6, 0., 220.).map(|v| v * 0.514444),
                dir: n(5, 0., 360.),
                p: n(8, 24., 33.).map(|v| v * 33.86389),
                mm: n(7, 0., 30.).map(|v| v * 25.4),
                feels: n(10, -180., 180.).map(c),
                weather: f.get(11).and_then(|s| weather_code(s)),
                ..Obs::default()
            })
        }
    }
    result.sort_by_key(|o| o.at);
    result.dedup_by_key(|o| o.at);
    result
}
pub fn iem(id: &str, start: i64, end: i64) -> String {
    let a = dt(start);
    let b = dt(end + 86400);
    format!("https://mesonet.agron.iastate.edu/cgi-bin/request/asos.py?station={id}&data=tmpf&data=dwpf&data=relh&data=drct&data=sknt&data=p01i&data=alti&data=mslp&data=feel&year1={}&month1={}&day1={}&year2={}&month2={}&day2={}&tz=Etc%2FUTC&format=onlycomma&report_type=3",a.year(),a.month() as u8,a.day(),b.year(),b.month() as u8,b.day())
}
pub fn grid_url(lat: f64, lon: f64, days: u32, model: bool) -> String {
    let model = if model { "&models=gfs_seamless" } else { "" };
    format!("https://api.open-meteo.com/v1/forecast?latitude={lat:.4}&longitude={lon:.4}&past_days={days}&forecast_days=5&wind_speed_unit=ms&timeformat=unixtime&hourly=temperature_2m,dew_point_2m,relative_humidity_2m,pressure_msl,precipitation,wind_speed_10m,wind_direction_10m,apparent_temperature,cloud_cover,shortwave_radiation,weather_code{model}")
}
pub fn grid(s: &str) -> Vec<Obs> {
    let Ok(v) = serde_json::from_str::<serde_json::Value>(s) else {
        return vec![];
    };
    let h = &v["hourly"];
    let Some(ts) = h["time"].as_array() else {
        return vec![];
    };
    ts.iter()
        .enumerate()
        .filter_map(|(i, t)| {
            let f = |k: &str| h[k][i].as_f64();
            let temp = f("temperature_2m")?;
            if !(-90.0..=65.).contains(&temp) {
                return None;
            }
            Some(Obs {
                at: t.as_i64()?,
                t: temp,
                td: f("dew_point_2m"),
                rh: f("relative_humidity_2m"),
                p: f("pressure_msl"),
                mm: f("precipitation"),
                wind: f("wind_speed_10m"),
                dir: f("wind_direction_10m"),
                feels: f("apparent_temperature"),
                cloud: f("cloud_cover"),
                sun: f("shortwave_radiation"),
                weather: wmo(f("weather_code")),
            })
        })
        .collect()
}
pub fn nearest(v: &[Obs], at: i64) -> Option<Obs> {
    v.iter()
        .min_by_key(|o| (o.at - at).abs())
        .filter(|o| (o.at - at).abs() <= 1800)
        .copied()
}
pub fn stations(s: &str) -> Vec<Site> {
    serde_json::from_str(s).unwrap_or_default()
}
/// Lookup by station, month and UTC hour. No extrapolation into unsupported periods.
pub type Normals = std::collections::BTreeMap<String, Vec<Option<f64>>>;
pub fn normal(norm: &Normals, id: &str, at: i64) -> Option<f64> {
    let d = dt(at);
    *norm
        .get(id)?
        .get((d.month() as usize - 1) * 24 + d.hour() as usize)?
}
