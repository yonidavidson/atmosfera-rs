//! The soundtrack to A forecast in your pocket. All instruments are synthesized
//! here. Piper supplies only the dry, mono narration stem.
use crate::{
    canvas::{rand, smooth},
    SECONDS,
};
use std::{
    f64::consts::TAU,
    fs,
    io::{BufWriter, Write},
};

const RATE: usize = 48_000;
const BEAT: f64 = 5. / 6.; // 72 bpm
const BAR: f64 = 4. * BEAT;
type Frame = [f32; 2];
fn at(t: f64) -> usize {
    (t * RATE as f64).round() as usize
}
fn freq(midi: i32) -> f64 {
    440. * 2f64.powf((midi - 69) as f64 / 12.)
}

fn instrument(
    mix: &mut [Frame],
    start: f64,
    duration: f64,
    pan: f64,
    gain: f64,
    mut signal: impl FnMut(f64) -> f64,
) {
    let (right, left) = ((pan + 1.) * TAU / 8.).sin_cos();
    let i = at(start);
    for (j, out) in mix[i..].iter_mut().take(at(duration)).enumerate() {
        let sample = gain * signal(j as f64 / RATE as f64);
        out[0] += (left * sample) as f32;
        out[1] += (right * sample) as f32;
    }
}

// Slowly beating string voices drift apart on either side of the stereo field.
fn pad(mix: &mut [Frame], start: f64, pitch: i32, pan: f64, gain: f64) {
    for sign in [-1., 1.] {
        let omega = TAU * freq(pitch) * (1. + sign * 0.0017);
        instrument(mix, start, BAR + 1.8, pan * 0.37 + sign * 0.57, gain, |t| {
            let amp = smooth(t, 0., 1.5) * smooth(t, BAR + 1.8, BAR - 0.35);
            let p = t * omega + 0.14 * (t * 4.8 + pan).sin();
            amp * (p.sin()
                + 0.21 * (p * 2.001).sin()
                + 0.092 * (p * 3.).sin()
                + 0.04 * (p * 5.002).sin())
        });
    }
}

// A soft mallet with a quiet inharmonic attack followed by a clear, long ring.
fn mallet(mix: &mut [Frame], start: f64, pitch: i32, pan: f64, gain: f64) {
    let omega = TAU * freq(pitch);
    instrument(mix, start, 4.6, pan, gain, |t| {
        let amp = smooth(t, 0., 0.009) * (-1.66 * t).exp() * smooth(t, 4.6, 3.9);
        let p = t * omega;
        amp * ((p + 0.45 * (-7. * t).exp() * (p * 2.002).sin()).sin()
            + 0.24 * (2.003 * p).sin()
            + 0.16 * (-4. * t).exp() * (5.12 * p).sin())
    });
}

fn pulse(mix: &mut [Frame], start: f64, gain: f64) {
    instrument(mix, start, 1.3, 0., gain, |t| {
        let p = TAU * (49. * t + 2.3 * (1. - (-24. * t).exp()));
        smooth(t, 0., 0.006) * (-6. * t).exp() * (p.sin() + 0.31 * (p * 2.).sin())
    });
}

fn transition(mix: &mut [Frame], peak: f64, gain: f64) {
    // A noise swell sweeps through two first-order filters. The difference
    // gives a soft band-pass without the treble energy of white noise.
    for (j, pan) in [-0.7, 0.7].iter().enumerate() {
        let (mut hi, mut lo, mut n) = (0., 0., j * at(3.) + at(peak));
        instrument(mix, peak - 1.5, 3.4, *pan, gain, |t| {
            let env = smooth(t, 0., 1.5) * smooth(t, 3.4, 1.5);
            n += 1;
            let noise = 2. * rand(n) - 1.;
            hi += (0.043 + 0.12 * env) * (noise - hi);
            lo += 0.027 * (noise - lo);
            env * (hi - lo)
        });
    }
    instrument(mix, peak, 3., 0., gain, |t| {
        smooth(t, 0., 0.024)
            * (-2.1 * t).exp()
            * (TAU * (43. * t + 3. * (1. - (-10. * t).exp()))).sin()
    });
}

fn score() -> Vec<Frame> {
    let mut mix = vec![[0., 0.]; SECONDS * RATE];
    // Changing inversions provide the rising middle voice in the orbit and
    // chaos passages. The return at bar 39 holds on D under the title.
    const DM: [i32; 5] = [38, 57, 62, 64, 65];
    const BB: [i32; 5] = [34, 53, 57, 60, 62];
    const F: [i32; 5] = [41, 53, 57, 60, 67];
    const C: [i32; 5] = [36, 55, 60, 62, 64];
    const G: [i32; 5] = [31, 55, 58, 62, 65];
    const AM: [i32; 5] = [33, 52, 57, 60, 64];
    const D2: [i32; 5] = [38, 50, 57, 60, 64];
    const D5: [i32; 5] = [38, 50, 57, 62, 69];
    let progression = [
        DM, BB, F, C, G, BB, DM, C, F, C, BB, AM, D2, DM, BB, C, DM, F, BB, C, G, AM, BB, C, DM,
        BB, G, AM, BB, C, D2, D2, AM, BB, F, C, G, BB, C, F, C, BB, DM, D5, D5,
    ];
    for (bar, notes) in progression.into_iter().enumerate() {
        let start = bar as f64 * BAR;
        let gain = match bar {
            0..=3 => 1.14,
            12..=19 => 0.72,
            20..=24 => 1.16,
            30..=31 => 0.40,
            38..=43 => 1.25,
            _ => 0.88,
        };
        for (i, pitch) in notes.into_iter().enumerate() {
            let pan = 2. * rand(i + 11 * bar) - 1.;
            let bass = i == 0;
            pad(
                &mut mix,
                start + 0.09 * i as f64,
                pitch,
                pan,
                gain * if bass { 0.76 } else { 0.33 },
            );
        }
        if (4..30).contains(&bar) || (32..41).contains(&bar) {
            pulse(&mut mix, start, gain * 1.2);
            pulse(&mut mix, start + 2. * BEAT, gain * 0.69);
        }
        if (4..30).contains(&bar) || (32..40).contains(&bar) {
            let dense = (20..25).contains(&bar) || (34..38).contains(&bar);
            for (j, i) in [1, 3, 2, 4, 2, 3, 1, 2].into_iter().enumerate() {
                if !dense && j % 2 == 1 {
                    continue;
                }
                let pan = 0.6 * (j as f64 * 1.4).cos();
                let a = if j % 2 == 0 { 0.42 } else { 0.21 };
                mallet(
                    &mut mix,
                    start + j as f64 * BEAT / 2.,
                    notes[i],
                    pan,
                    gain * a,
                );
            }
        }
    }
    // The same falling fourth returns over the final orbit.
    for &(start, note) in &[
        (0.45, 81),
        (1.06, 76),
        (3.33, 74),
        (5.88, 77),
        (6.67, 81),
        (8.33, 79),
        (10., 76),
        (12.5, 74),
        (18.33, 77),
        (19.58, 74),
        (23.33, 72),
        (26.67, 69),
        (32.91, 74),
        (34., 77),
        (35., 81),
        (36., 84),
        (44.06, 81),
        (49.85, 74),
        (51.13, 77),
        (52.41, 81),
        (56.67, 74),
        (60., 72),
        (64.17, 76),
        (65.83, 79),
        (68.33, 77),
        (70., 76),
        (73.33, 77),
        (77.5, 79),
        (78.33, 84),
        (80., 81),
        (81.25, 76),
        (82.5, 74),
        (84.34, 65),
        (84.76, 69),
        (85.18, 72),
        (85.6, 74),
        (90., 76),
        (93.33, 74),
        (95.83, 76),
        (103.8, 74),
        (107.92, 76),
        (110.79, 77),
        (115., 81),
        (120.60, 74),
        (124.1, 77),
        (128.33, 79),
        (130., 81),
        (131.67, 84),
        (133.33, 79),
        (135., 76),
        (136.67, 74),
        (139.17, 77),
        (140., 81),
        (140.63, 76),
        (142.92, 74),
        (145., 69),
        (146.67, 74),
        (147.50, 81),
    ] {
        mallet(&mut mix, start, note, 0.35 * (start * 2.).sin(), 1.05);
    }
    for peak in [
        6.1, 14., 20.7, 32., 39., 44., 49., 56., 65., 77.42, 84., 88.5, 102., 118.5, 128., 139.,
    ] {
        transition(
            &mut mix,
            peak,
            if [14., 39., 65., 84., 102., 128.].contains(&peak) {
                2.1
            } else {
                0.79
            },
        );
    }
    // Interleaved stereo echoes decay into a pair of short, damped chambers.
    for (delay, feedback) in [(BEAT * 0.75, 0.20), (0.173, 0.16), (0.237, 0.11)] {
        let n = at(delay);
        let mut damped = [0., 0.];
        for i in n..mix.len() {
            for (ch, state) in damped.iter_mut().enumerate() {
                *state += 0.19 * (mix[i - n][1 - ch] - *state);
                mix[i][ch] += feedback * *state;
            }
        }
    }
    mix
}

fn vtt_time(ms: usize) -> String {
    format!(
        "{:02}:{:02}:{:02}.{:03}",
        ms / 3600000,
        (ms / 60000) % 60,
        (ms / 1000) % 60,
        ms % 1000
    )
}
fn ms(s: &str) -> usize {
    (s.parse::<f64>().unwrap() * 1000.).round() as usize
}
fn subtitles() -> String {
    let mut vtt = String::from("WEBVTT\n\n");
    let mut transcript = Vec::new();
    let mut prev = 0;
    for line in include_str!("../subtitles.txt").lines() {
        let mut parts = line.split('|');
        let start = ms(parts.next().unwrap());
        let end = ms(parts.next().unwrap());
        assert!(prev <= start && start < end && end <= SECONDS * 1000);
        prev = end;
        let text = parts.collect::<Vec<_>>();
        assert!(text.len() <= 2 && text.iter().all(|l| l.chars().count() <= 42));
        vtt.push_str(&format!(
            "{} --> {}\n{}\n\n",
            vtt_time(start),
            vtt_time(end),
            text.join("\n")
        ));
        transcript.push(text.join(" "));
    }
    let words = include_str!("../narration.txt")
        .lines()
        .map(|s| s.split('|').nth(1).unwrap())
        .collect::<Vec<_>>()
        .join(" ");
    assert_eq!(transcript.join(" "), words);
    vtt
}
fn chapters() -> (String, String) {
    let mut vtt = String::from("WEBVTT\n\n");
    let mut meta = String::from(";FFMETADATA1\n");
    let lines: Vec<_> = include_str!("../chapters.txt")
        .lines()
        .map(|s| {
            let (time, title) = s.split_once('|').unwrap();
            (ms(time), title)
        })
        .collect();
    for (i, &(start, title)) in lines.iter().enumerate() {
        let end = lines.get(i + 1).map_or(SECONDS * 1000, |s| s.0);
        assert!(start < end);
        vtt.push_str(&format!(
            "{} --> {}\n{title}\n\n",
            vtt_time(start),
            vtt_time(end)
        ));
        meta.push_str(&format!(
            "[CHAPTER]\nTIMEBASE=1/1000\nSTART={start}\nEND={end}\ntitle={title}\n"
        ));
    }
    (vtt, meta)
}

pub fn build() {
    let (chapters, metadata) = chapters();
    fs::write("work/chapters.ffmeta", metadata).unwrap();
    fs::write("../web/chapters.vtt", chapters).unwrap();
    fs::write("../web/captions.vtt", subtitles()).unwrap();
    let mut music = score();
    let rms = (music
        .iter()
        .map(|f| ((f[0] * f[0] + f[1] * f[1]) / 2.) as f64)
        .sum::<f64>()
        / music.len() as f64)
        .sqrt();
    let mut voice = vec![0f32; SECONDS * RATE];
    let mut duck = vec![1f32; voice.len()];
    let mut last = 0;
    for line in include_str!("../narration.txt").lines() {
        let start = line.split('|').next().unwrap();
        let offset = at(start.parse().unwrap());
        let raw = fs::read(format!("work/{start}.raw")).unwrap();
        let end = offset + raw.len() / 4;
        assert!(
            offset >= last && end <= voice.len(),
            "Speech overlaps at {start} s. Check the timing and resynthesize."
        );
        last = end;
        for (dst, bytes) in voice[offset..end].iter_mut().zip(raw.chunks_exact(4)) {
            *dst = f32::from_le_bytes(bytes.try_into().unwrap());
        }
        for (k, v) in duck
            .iter_mut()
            .enumerate()
            .take(end + at(0.55))
            .skip(offset.saturating_sub(at(0.36)))
        {
            let a = smooth(k as f64, (offset - at(0.36)) as f64, offset as f64);
            let b = smooth(k as f64, (end + at(0.55)) as f64, end as f64);
            *v = v.min((1. - 0.49 * a * b) as f32);
        }
    }
    let mut out = BufWriter::new(fs::File::create("work/mix.raw").unwrap());
    for (i, s) in music.iter_mut().enumerate() {
        let t = i as f64 / RATE as f64;
        let fade = smooth(t, 0., 0.65) * smooth(t, 150., 147.6);
        for sample in s {
            let bed = *sample * (fade * 0.086 / rms) as f32 * duck[i];
            let mixed = bed + voice[i] * 0.77;
            let level = mixed.abs();
            let output = if level < 0.73 {
                mixed
            } else {
                mixed.signum() * (0.73 + 0.115 * ((level - 0.73) / 0.115).tanh())
            };
            out.write_all(&output.to_le_bytes()).unwrap();
        }
    }
    out.flush().unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn subtitles_match_spoken_text() {
        assert!(subtitles().starts_with("WEBVTT\n"));
    }
    #[test]
    fn chapters_index_entire_film() {
        let (vtt, meta) = chapters();
        assert_eq!(vtt.matches("-->").count(), 8);
        assert!(meta.contains("END=150000"));
    }
}
