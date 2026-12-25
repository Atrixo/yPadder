use std::time::{Duration, Instant};

use yp_input::Event;

fn main() {
    let mut backend = yp_input::default_backend();
    println!("Backend: {}", backend.name());
    let start = Instant::now();
    let mut events = Vec::new();
    let mut states = 0usize;
    while start.elapsed() < Duration::from_secs(2) {
        backend.poll(Instant::now(), &mut events);
        for e in events.drain(..) {
            match e {
                Event::Connected(info) => println!(
                    "Verbunden: {} [{}] Familie {:?}, Vibration {}",
                    info.name, info.id, info.family, info.rumble
                ),
                Event::Disconnected(id) => println!("Getrennt: {id}"),
                Event::State(..) => states += 1,
            }
        }
        std::thread::sleep(Duration::from_millis(4));
    }
    println!("Zustandsmeldungen: {states}");
    for d in backend.devices() {
        println!("Gerät: {} [{}]", d.name, d.id);
    }
}
