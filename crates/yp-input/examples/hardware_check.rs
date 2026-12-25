use std::collections::{BTreeMap, BTreeSet};
use std::time::{Duration, Instant};
use yp_input::{Backend, DeviceId, Event, GamepadState};

#[derive(Default)]
struct Sample {
    count: usize,
    invalid: usize,
    moved: bool,
}

impl Sample {
    fn record(&mut self, s: GamepadState) {
        self.count += 1;
        let axes = [
            s.left_stick.x,
            s.left_stick.y,
            s.right_stick.x,
            s.right_stick.y,
        ];
        let triggers = [s.left_trigger, s.right_trigger];
        if !axes.iter().all(|n| (-1.0..=1.0).contains(n))
            || !triggers.iter().all(|n| (0.0..=1.0).contains(n))
            || !s.gyro.iter().all(|n| n.is_finite())
        {
            self.invalid += 1;
        }
        self.moved |= axes.iter().any(|v| v.abs() > 0.3)
            || triggers.iter().any(|v| *v > 0.1)
            || !s.buttons.is_empty();
    }
}

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let seconds = args
        .iter()
        .find_map(|s| s.parse::<u64>().ok())
        .unwrap_or(30)
        .clamp(1, 3600);
    let mut backend: Box<dyn Backend> = if args.iter().any(|a| a == "--xinput") {
        Box::new(yp_input::xinput::XInputBackend::new())
    } else {
        yp_input::default_backend()
    };
    let mut pads: BTreeMap<DeviceId, Sample> = BTreeMap::new();
    let mut events = Vec::new();
    let mut disconnects = 0;
    let mut invalid = 0;
    let mut polls = 0;
    let mut timings = Vec::new();
    let mut previous: Option<Instant> = None;
    let mut intervals = Vec::new();
    let begin = Instant::now();
    let mut next = begin;
    let mut details_at = begin;
    let mut reports = 0;
    while begin.elapsed() < Duration::from_secs(seconds) {
        let start = Instant::now();
        if let Some(last) = previous.replace(start) {
            intervals.push(start.duration_since(last).as_micros());
        }
        backend.poll(start, &mut events);
        timings.push(start.elapsed().as_micros());
        polls += 1;
        for event in events.drain(..) {
            match event {
                Event::Connected(info) => {
                    pads.insert(info.id, Sample::default());
                }
                Event::Disconnected(id) => {
                    disconnects += 1;
                    if let Some(sample) = pads.remove(&id) {
                        invalid += sample.invalid;
                    }
                }
                Event::State(id, state) => pads.entry(id).or_default().record(state),
            }
        }
        if start >= details_at {
            let devices = backend.devices();
            let keys: BTreeSet<_> = devices.iter().map(|d| d.key.as_str()).collect();
            assert_eq!(keys.len(), devices.len(), "Duplicate device ID");
            for d in devices {
                backend.details(d.id);
                reports += 1;
            }
            details_at = start + Duration::from_secs(1);
        }
        next += Duration::from_millis(4);
        std::thread::sleep(next.saturating_duration_since(Instant::now()));
        if next.elapsed() > Duration::from_millis(20) {
            next = Instant::now();
        }
    }
    let elapsed = begin.elapsed().as_secs_f64();
    timings.sort_unstable();
    intervals.sort_unstable();
    for (name, samples) in [("Backend", &timings), ("Interval", &intervals)] {
        if let Some(max) = samples.last() {
            println!(
                "{} (µs) · p50 {} · p95 {} · p99 {} · max {}",
                name,
                samples[samples.len() / 2],
                samples[samples.len() * 95 / 100],
                samples[samples.len() * 99 / 100],
                max
            );
        }
    }
    println!(
        "{} · {:.1} s · {} polls · {:.1} Hz · {} disconnects · {} status requests",
        backend.name(),
        elapsed,
        polls,
        f64::from(polls) / elapsed,
        disconnects,
        reports
    );
    for (i, d) in backend.devices().iter().enumerate() {
        let details = backend.details(d.id);
        let sample = pads.entry(d.id).or_default();
        invalid += sample.invalid;
        println!(
            "Device {} · {} · {:?} · {:?} · {:?} · {} events · input detected {}",
            i + 1,
            d.family.id(),
            details.connection,
            details.identity,
            details.battery,
            sample.count,
            sample.moved
        );
    }
    assert_eq!(invalid, 0, "Invalid input values");
    if pads.is_empty() {
        eprintln!("No controller detected");
        std::process::exit(2);
    }
}
