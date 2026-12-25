use std::collections::BTreeMap;
use std::io::{Write, stdout};
use std::time::{Duration, Instant};

use crossterm::event::{self, Event as TermEvent, KeyCode, KeyEventKind, KeyModifiers};
use crossterm::style::{Attribute, Color, Print, ResetColor, SetAttribute, SetForegroundColor};
use crossterm::{cursor, execute, queue, terminal};
use yp_input::{Button, DeviceId, DeviceInfo, Event, GamepadState, Stick};

const POLL: Duration = Duration::from_millis(4);
const FRAME: Duration = Duration::from_millis(33);
const BAR: usize = 24;

struct Device {
    info: DeviceInfo,
    state: GamepadState,
    updates: u64,
}

fn bar(value: f32, signed: bool) -> String {
    if signed {
        let half = BAR / 2;
        let n = (value.abs() * half as f32).round() as usize;
        let (left, right) = if value < 0.0 {
            (
                format!("{}{}", " ".repeat(half - n), "█".repeat(n)),
                " ".repeat(half),
            )
        } else {
            (
                " ".repeat(half),
                format!("{}{}", "█".repeat(n), " ".repeat(half - n)),
            )
        };
        format!("[{left}|{right}]")
    } else {
        let n = (value * BAR as f32).round() as usize;
        format!("[{}{}]", "█".repeat(n), "·".repeat(BAR - n))
    }
}

fn stick_lines(name: &str, s: Stick) -> [String; 2] {
    [
        format!("  {name} X {:>+6.3} {}", s.x, bar(s.x, true)),
        format!(
            "  {name} Y {:>+6.3} {}   Betrag {:.3}",
            s.y,
            bar(s.y, true),
            s.magnitude()
        ),
    ]
}

fn draw(
    out: &mut impl Write,
    devices: &BTreeMap<DeviceId, Device>,
    rumble: bool,
    rate: f64,
) -> std::io::Result<()> {
    queue!(
        out,
        cursor::MoveTo(0, 0),
        terminal::Clear(terminal::ClearType::All)
    )?;
    queue!(
        out,
        SetAttribute(Attribute::Bold),
        Print("yPadder · Eingabemonitor (XInput)"),
        SetAttribute(Attribute::Reset),
        Print(format!(
            "   {rate:.0} Abfragen/s   [r] Rumble {}   [q] Beenden\r\n\r\n",
            if rumble { "an" } else { "aus" }
        )),
    )?;
    if devices.is_empty() {
        queue!(
            out,
            SetForegroundColor(Color::DarkGrey),
            Print("Kein Controller verbunden. Schließe einen Xbox-kompatiblen Controller an.\r\n"),
            ResetColor
        )?;
    }
    for d in devices.values() {
        let s = &d.state;
        queue!(
            out,
            SetForegroundColor(Color::Cyan),
            Print(format!("● {}", d.info.name)),
            ResetColor,
            Print(format!("  ({}, {} Updates)\r\n", d.info.id, d.updates)),
        )?;
        for line in stick_lines("LS", s.left_stick)
            .into_iter()
            .chain(stick_lines("RS", s.right_stick))
        {
            queue!(out, Print(line), Print("\r\n"))?;
        }
        queue!(
            out,
            Print(format!(
                "  LT   {:>6.3} {}\r\n",
                s.left_trigger,
                bar(s.left_trigger, false)
            )),
            Print(format!(
                "  RT   {:>6.3} {}\r\n",
                s.right_trigger,
                bar(s.right_trigger, false)
            )),
            Print("  Tasten "),
        )?;
        for b in Button::ALL {
            if s.buttons.is_pressed(b) {
                queue!(
                    out,
                    SetAttribute(Attribute::Reverse),
                    SetForegroundColor(Color::Magenta),
                    Print(format!(" {} ", b.xbox_label())),
                    ResetColor,
                    SetAttribute(Attribute::Reset),
                    Print(" ")
                )?;
            } else {
                queue!(
                    out,
                    SetForegroundColor(Color::DarkGrey),
                    Print(format!(" {} ", b.xbox_label())),
                    ResetColor,
                    Print(" ")
                )?;
            }
        }
        queue!(out, Print("\r\n\r\n"))?;
    }
    out.flush()
}

fn run() -> std::io::Result<()> {
    let mut backend = yp_input::default_backend();
    let mut devices: BTreeMap<DeviceId, Device> = BTreeMap::new();
    let mut events = Vec::new();
    let mut out = stdout();
    let mut rumble = false;
    let mut last_frame = Instant::now() - FRAME;
    let mut polls = 0u32;
    let mut rate_start = Instant::now();
    let mut rate = 0.0;

    loop {
        let now = Instant::now();
        backend.poll(now, &mut events);
        polls += 1;
        for e in events.drain(..) {
            match e {
                Event::Connected(info) => {
                    devices.insert(
                        info.id,
                        Device {
                            info,
                            state: GamepadState::default(),
                            updates: 0,
                        },
                    );
                }
                Event::Disconnected(id) => {
                    devices.remove(&id);
                }
                Event::State(id, state) => {
                    if let Some(d) = devices.get_mut(&id) {
                        d.state = state;
                        d.updates += 1;
                    }
                }
            }
        }
        if now.duration_since(rate_start) >= Duration::from_secs(1) {
            rate = f64::from(polls) / now.duration_since(rate_start).as_secs_f64();
            polls = 0;
            rate_start = now;
        }
        if now.duration_since(last_frame) >= FRAME {
            last_frame = now;
            draw(&mut out, &devices, rumble, rate)?;
        }
        if !event::poll(Duration::ZERO)? {
            std::thread::sleep(POLL);
        } else {
            if let TermEvent::Key(k) = event::read()? {
                if k.kind != KeyEventKind::Press {
                    continue;
                }
                match k.code {
                    KeyCode::Char('q') | KeyCode::Esc => break,
                    KeyCode::Char('c') if k.modifiers.contains(KeyModifiers::CONTROL) => break,
                    KeyCode::Char('r') => {
                        rumble = !rumble;
                        let level = if rumble { 0.4 } else { 0.0 };
                        for id in devices.keys() {
                            let _ = backend.set_rumble(*id, level, level);
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    for id in devices.keys() {
        let _ = backend.set_rumble(*id, 0.0, 0.0);
    }
    Ok(())
}

fn main() -> std::io::Result<()> {
    let mut out = stdout();
    terminal::enable_raw_mode()?;
    execute!(out, terminal::EnterAlternateScreen, cursor::Hide)?;
    let result = run();
    execute!(out, cursor::Show, terminal::LeaveAlternateScreen)?;
    terminal::disable_raw_mode()?;
    result
}
