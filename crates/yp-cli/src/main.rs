use std::process::ExitCode;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use yp_engine::Engine;
use yp_formats::xpadder::{Profile, SET_COUNT, to_mapping};
use yp_input::{Button, DeviceId, Event, GamepadState};
use yp_model::mapping::Mapping;
use yp_output::{OutputSink, SendInputSink};

const USAGE: &str = "Usage: ypadder run <profile.xpadderprofile> [--set 1-8] [--rate HZ]";
const PAUSE_HOLD: Duration = Duration::from_millis(1000);

struct Options {
    profile: String,
    set: usize,
    rate: u32,
}

fn parse_args() -> Result<Options, String> {
    let mut args = std::env::args().skip(1);
    if args.next().as_deref() != Some("run") {
        return Err(USAGE.into());
    }
    let profile = args.next().ok_or(USAGE)?;
    let mut opts = Options {
        profile,
        set: 0,
        rate: 250,
    };
    while let Some(a) = args.next() {
        let value = args.next().ok_or(USAGE)?;
        match a.as_str() {
            "--set" => {
                let n: usize = value.parse().map_err(|_| USAGE)?;
                if !(1..=SET_COUNT).contains(&n) {
                    return Err("--set must be between 1 and 8".into());
                }
                opts.set = n - 1;
            }
            "--rate" => {
                opts.rate = value.parse().map_err(|_| USAGE)?;
                if !(50..=1000).contains(&opts.rate) {
                    return Err("--rate must be between 50 and 1000".into());
                }
            }
            _ => return Err(USAGE.into()),
        }
    }
    Ok(opts)
}

fn load(opts: &Options) -> Result<Mapping, String> {
    let bytes = std::fs::read(&opts.profile).map_err(|e| format!("{}: {e}", opts.profile))?;
    let (profile, warnings) = Profile::from_bytes(&bytes).map_err(|e| e.to_string())?;
    for w in &warnings {
        eprintln!("Note: {}={}: {}", w.key, w.value, w.message);
    }
    let (mapping, notes) = to_mapping(&profile, opts.set);
    for n in &notes {
        match &n.target {
            Some(t) => eprintln!("Note: {t}: {}", n.message),
            None => eprintln!("Note: {}", n.message),
        }
    }
    Ok(mapping)
}

fn run(opts: &Options) -> Result<(), String> {
    let mapping = load(opts)?;
    println!(
        "Loaded {} with {} bindings in set {}.",
        opts.profile,
        mapping.bindings.len(),
        opts.set + 1
    );
    println!("Press Ctrl+C to quit. Hold View + Menu for one second to pause or resume.");

    let stop = Arc::new(AtomicBool::new(false));
    let flag = stop.clone();
    ctrlc::set_handler(move || flag.store(true, Ordering::SeqCst)).map_err(|e| e.to_string())?;

    let mut backend = yp_input::default_backend();
    let mut engine = Engine::new(mapping);
    let mut sink = SendInputSink::new();
    let mut events = Vec::new();
    let mut active: Option<DeviceId> = None;
    let mut state = GamepadState::default();
    let mut paused = false;
    let mut combo_since: Option<Instant> = None;
    let period = Duration::from_secs(1) / opts.rate;
    let mut last = Instant::now();

    while !stop.load(Ordering::SeqCst) {
        let now = Instant::now();
        let dt = now - last;
        last = now;
        backend.poll(now, &mut events);
        for e in events.drain(..) {
            match e {
                Event::Connected(info) if active.is_none() => {
                    println!("Connected: {}", info.name);
                    active = Some(info.id);
                }
                Event::Disconnected(id) if active == Some(id) => {
                    println!("Disconnected. Releasing all keys and buttons.");
                    active = None;
                    state = GamepadState::default();
                    let _ = sink.send(&engine.release_all());
                }
                Event::State(id, s) if active == Some(id) => state = s,
                _ => {}
            }
        }

        let combo =
            state.buttons.is_pressed(Button::Back) && state.buttons.is_pressed(Button::Start);
        match (combo, combo_since) {
            (true, None) => combo_since = Some(now),
            (true, Some(t)) if now - t >= PAUSE_HOLD => {
                paused = !paused;
                combo_since = Some(now + Duration::from_secs(3600));
                let _ = sink.send(&engine.release_all());
                println!("{}", if paused { "Paused." } else { "Resumed." });
            }
            (false, _) => combo_since = None,
            _ => {}
        }

        if !paused && combo_since.is_none() {
            let out = engine.tick(&state, dt);
            if let Err(e) = sink.send(&out) {
                eprintln!("Output: {e}");
            }
        }

        let spent = now.elapsed();
        if spent < period {
            std::thread::sleep(period - spent);
        }
    }
    let _ = sink.send(&engine.release_all());
    println!("Stopped.");
    Ok(())
}

fn main() -> ExitCode {
    let result = parse_args().and_then(|o| run(&o));
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
