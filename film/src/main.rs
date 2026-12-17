//! Stream uncompressed 24 fps BGRA to FFmpeg. Each frame is a pure function
//! of its time, the source textures and the frozen experiment.
mod audio;
mod canvas;
mod orbit;
mod science;
use canvas::*;
use std::{
    env,
    io::{self, Write},
    time::Instant,
};
const SECONDS: usize = 150;
const FPS: usize = 24;
fn frame(world: &orbit::World, run: &science::Run, t: f64) -> Vec<u8> {
    let mut buf = world.backdrop();
    if !(39. ..128.).contains(&t) {
        world.planet(&mut buf, t);
        orbit::annotate(&Canvas::new(&mut buf), t);
    } else {
        run.plot(&Canvas::new(&mut buf), t);
    }
    let mut a = 1. - smooth(t, 0., 1.5) * smooth(t, 150., 148.);
    for cut in [14., 39., 65., 84., 128.] {
        a = a.max(1. - smooth((t - cut).abs(), 0., 0.52));
    }
    if a > 0. {
        Canvas::new(&mut buf).rect(0., 0., W as f64, H as f64, 0x020610, a)
    }
    buf
}
fn main() {
    let args: Vec<_> = env::args().collect();
    if args.get(1).is_some_and(|s| s == "audio") {
        audio::build();
        return;
    }
    let world = orbit::World::new();
    let run = science::Run::load();
    if let Some(s) = args.get(1) {
        for t in args[1..].iter() {
            let start = Instant::now();
            std::fs::write(
                format!("work/{t}.bgra"),
                frame(&world, &run, t.parse().unwrap()),
            )
            .unwrap();
            eprintln!("frame {t} for {s} batch: {:?}", start.elapsed());
        }
        return;
    }
    // Limit the reorder buffer and backpressure to a single outstanding
    // frame per worker. Encoding is sequential even on a multi-core host.
    let start = Instant::now();
    let workers = env::var("RENDER_THREADS")
        .ok()
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(3)
        .clamp(1, 12);
    let total = SECONDS * FPS;
    std::thread::scope(|scope| {
        let rx: Vec<_> = (0..workers)
            .map(|i| {
                let (tx, rx) = std::sync::mpsc::sync_channel(1);
                let w = &world;
                let r = &run;
                scope.spawn(move || {
                    for k in (i..total).step_by(workers) {
                        if tx.send(frame(w, r, k as f64 / FPS as f64)).is_err() {
                            break;
                        }
                    }
                });
                rx
            })
            .collect();
        let mut output = io::stdout().lock();
        for i in 0..total {
            let buf = rx[i % workers].recv().unwrap();
            if output.write_all(&buf).is_err() {
                break;
            }
            if i % (FPS * 5) == 0 {
                eprintln!(
                    "{} / {} s rendered in {:.1} s",
                    i / FPS,
                    SECONDS,
                    start.elapsed().as_secs_f64()
                )
            }
        }
    });
}
