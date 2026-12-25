use std::io::{self, Read, Write};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};
use vigem_client::{Client, TargetId, XButtons, XGamepad, Xbox360Wired};
use yp_input::xinput::{SystemXInput, XInputSource};

pub const ARG: &str = "--ypad-x360-bridge";
const KEY: [u8; 4] = *b"YPB2";
pub type Frame = [u8; 24];
pub type Feedback = [u8; 4];

const EXCHANGE_TIMEOUT: Duration = Duration::from_secs(1);
const ALLOCATION_TIMEOUT: Duration = Duration::from_secs(8);
const MOTOR_TTL: Duration = Duration::from_millis(900);

#[derive(Default)]
struct Motors {
    values: Feedback,
    last: [Option<Instant>; 2],
}

impl Motors {
    fn record(&mut self, slot: usize, values: [u8; 2], now: Instant) {
        self.values[slot * 2..slot * 2 + 2].copy_from_slice(&values);
        self.last[slot] = (values != [0, 0]).then_some(now);
    }

    fn sample(&mut self, now: Instant) -> Feedback {
        for slot in 0..2 {
            if self.last[slot].is_some_and(|last| now.saturating_duration_since(last) >= MOTOR_TTL)
            {
                self.record(slot, [0, 0], now);
            }
        }
        self.values
    }
}

fn occupied() -> u8 {
    (0..4).fold(0, |mask, i| {
        if SystemXInput.get_state(i).is_some() {
            mask | (1 << i)
        } else {
            mask
        }
    })
}

fn decode(data: &[u8]) -> XGamepad {
    let axis = |i| i16::from_le_bytes([data[i], data[i + 1]]);
    XGamepad {
        buttons: XButtons {
            raw: u16::from_le_bytes([data[0], data[1]]),
        },
        left_trigger: data[2],
        right_trigger: data[3],
        thumb_lx: axis(4),
        thumb_ly: axis(6),
        thumb_rx: axis(8),
        thumb_ry: axis(10),
    }
}

fn new_slot(old: u8, current: u8) -> Result<Option<u8>, u8> {
    let diff = current & !old;
    if old & current != old || diff.count_ones() > 1 {
        return Err(4);
    }
    Ok((diff != 0).then(|| diff.trailing_zeros() as u8))
}

fn neutral(slot: u8) -> bool {
    SystemXInput.get_state(slot).is_some_and(|mut state| {
        state.packet = 0;
        state == Default::default()
    })
}

type Allocation<'a> = (Vec<Xbox360Wired<&'a Client>>, [u8; 2]);
fn allocate(client: &Client, count: usize) -> Result<Allocation<'_>, u8> {
    let mut pads = Vec::new();
    let mut slots = [255; 2];
    let mut old = occupied();
    if old.count_ones() as usize + count > 4 {
        return Err(2);
    }
    for slot in slots.iter_mut().take(count) {
        let mut pad = Xbox360Wired::new(client, TargetId::XBOX360_WIRED);
        pad.plugin().map_err(|_| 3)?;
        let until = Instant::now() + ALLOCATION_TIMEOUT;
        let mut candidate = None;
        let mut stable = 0;
        loop {
            let current = occupied();
            let observed = new_slot(old, current)?;
            if let Some(index) = observed
                && pad
                    .update(&XGamepad {
                        thumb_lx: 1,
                        thumb_ry: -1,
                        ..Default::default()
                    })
                    .is_ok()
                && {
                    thread::sleep(Duration::from_millis(6));
                    SystemXInput
                        .get_state(index)
                        .is_some_and(|s| s.thumb_lx == 1 && s.thumb_ry == -1)
                }
                && pad.update(&XGamepad::default()).is_ok()
                && {
                    thread::sleep(Duration::from_millis(6));
                    neutral(index)
                }
            {
                if candidate != observed {
                    candidate = observed;
                    stable = 0;
                }
                stable += 1;
                if stable >= 4 && occupied() == current {
                    *slot = index;
                    old = current;
                    break;
                }
            } else {
                stable = 0;
            }
            if Instant::now() >= until {
                return Err(4);
            }
            thread::sleep(Duration::from_millis(32));
        }
        pads.push(pad);
    }
    if occupied() != old || slots[..count].iter().any(|slot| !neutral(*slot)) {
        return Err(4);
    }
    Ok((pads, slots))
}

pub fn worker() {
    let mut header = [0u8; 5];
    if io::stdin().read_exact(&mut header).is_err()
        || header[..4] != KEY
        || !(1..=2).contains(&header[4])
    {
        return;
    }
    let count = usize::from(header[4]);
    let mut out = io::stdout().lock();
    let mut send = |data: &[u8]| out.write_all(data).and_then(|_| out.flush());
    let Ok(client) = Client::connect() else {
        let _ = send(&[1, 255, 255]);
        return;
    };
    let (mut pads, slots) = match allocate(&client, count) {
        Ok(v) => v,
        Err(e) => {
            let _ = send(&[e, 255, 255]);
            return;
        }
    };
    let mut rumble: Vec<_> = pads
        .iter_mut()
        .map(|pad| {
            let mut n = Box::pin(pad.request_notification().ok()?);
            n.as_mut().request();
            Some(n)
        })
        .collect();
    if send(&[0, slots[0], slots[1]]).is_err() {
        return;
    }
    let (tx, rx) = mpsc::sync_channel(1);
    thread::spawn(move || {
        let mut input = io::stdin().lock();
        let mut frame = Frame::default();
        while input.read_exact(&mut frame).is_ok() && tx.send(frame).is_ok() {}
    });
    let mut previous = Frame::default();
    let mut feedback = Motors::default();
    loop {
        let frame = match rx.recv_timeout(Duration::from_millis(300)) {
            Ok(f) => f,
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
            Err(mpsc::RecvTimeoutError::Timeout) => {
                for pad in &mut pads {
                    let _ = pad.update(&XGamepad::default());
                }
                previous.fill(0);
                feedback = Motors::default();
                continue;
            }
        };
        for (i, pad) in pads.iter_mut().enumerate() {
            let r = i * 12..(i + 1) * 12;
            if previous[r.clone()] != frame[r.clone()] && pad.update(&decode(&frame[r])).is_err() {
                return;
            }
            if let Some(n) = &mut rumble[i] {
                match n.as_mut().poll(false) {
                    Ok(Some(value)) => {
                        feedback.record(i, [value.large_motor, value.small_motor], Instant::now());
                        n.as_mut().request();
                    }
                    Ok(None) => {}
                    Err(_) => {
                        feedback.record(i, [0, 0], Instant::now());
                        rumble[i] = None;
                    }
                }
            }
        }
        previous = frame;
        if send(&feedback.sample(Instant::now())).is_err() {
            break;
        }
    }
    for pad in &mut pads {
        let _ = pad.update(&XGamepad::default());
    }
}

pub struct Bridge {
    child: Child,
    commands: Option<mpsc::SyncSender<Frame>>,
    responses: mpsc::Receiver<Feedback>,
    pub slots: [u8; 2],
}

fn await_start(
    ready: &mpsc::Receiver<[u8; 3]>,
    count: u8,
    cancelled: impl Fn() -> bool,
) -> Result<[u8; 2], u8> {
    let deadline = Instant::now() + ALLOCATION_TIMEOUT * u32::from(count) + Duration::from_secs(2);
    loop {
        if cancelled() {
            return Err(7);
        }
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err(5);
        }
        let [status, one, two] = match ready.recv_timeout(remaining.min(Duration::from_millis(20)))
        {
            Ok(msg) => msg,
            Err(mpsc::RecvTimeoutError::Disconnected) => return Err(5),
            Err(mpsc::RecvTimeoutError::Timeout) => continue,
        };
        if cancelled() {
            return Err(7);
        }
        if status != 0 {
            return Err(status);
        }
        if one >= 4 || count == 1 && two != 255 || count == 2 && (two >= 4 || one == two) {
            return Err(4);
        }
        return Ok([one, two]);
    }
}

impl Bridge {
    pub fn start(count: u8, cancelled: impl Fn() -> bool) -> Result<Self, u8> {
        use std::os::windows::process::CommandExt;
        if !(1..=2).contains(&count) {
            return Err(2);
        }
        if cancelled() {
            return Err(7);
        }
        let child = Command::new(std::env::current_exe().map_err(|_| 5u8)?)
            .arg(ARG)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .creation_flags(0x0800_0000)
            .spawn()
            .map_err(|_| 5u8)?;
        let (commands, frames) = mpsc::sync_channel::<Frame>(1);
        let (replies, responses) = mpsc::sync_channel(1);
        let (started, ready) = mpsc::sync_channel(1);
        let mut this = Self {
            child,
            commands: Some(commands),
            responses,
            slots: [255; 2],
        };
        let mut input = this.child.stdin.take().ok_or(5u8)?;
        let mut output = this.child.stdout.take().ok_or(5u8)?;
        thread::Builder::new()
            .name("ypad-x360-pipe".into())
            .spawn(move || {
                let mut answer = [0; 3];
                let mut header = [0; 5];
                header[..4].copy_from_slice(&KEY);
                header[4] = count;
                if input.write_all(&header).is_err()
                    || output.read_exact(&mut answer).is_err()
                    || started.send(answer).is_err()
                    || answer[0] != 0
                {
                    return;
                }
                while let Ok(frame) = frames.recv() {
                    let mut feedback = Feedback::default();
                    if input.write_all(&frame).is_err()
                        || output.read_exact(&mut feedback).is_err()
                        || replies.send(feedback).is_err()
                    {
                        break;
                    }
                }
            })
            .map_err(|_| 5u8)?;
        this.slots = await_start(&ready, count, cancelled)?;
        Ok(this)
    }

    pub fn exchange(&mut self, frame: &Frame) -> io::Result<Feedback> {
        let commands = self.commands.take().ok_or(io::ErrorKind::BrokenPipe)?;
        commands
            .try_send(*frame)
            .map_err(|_| io::ErrorKind::BrokenPipe)?;
        match self.responses.recv_timeout(EXCHANGE_TIMEOUT) {
            Ok(feedback) => {
                self.commands = Some(commands);
                Ok(feedback)
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {
                let _ = self.child.kill();
                Err(io::ErrorKind::TimedOut.into())
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => Err(io::ErrorKind::BrokenPipe.into()),
        }
    }
}

impl Drop for Bridge {
    fn drop(&mut self) {
        let graceful = self.commands.take().is_some() && self.slots[0] < 4;
        if graceful {
            let deadline = Instant::now() + Duration::from_millis(350);
            while Instant::now() < deadline {
                match self.child.try_wait() {
                    Ok(Some(_)) => return,
                    Ok(None) => thread::sleep(Duration::from_millis(5)),
                    Err(_) => break,
                }
            }
        }
        let _ = self.child.kill();
        let _ = self.child.try_wait();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rumble_expires_independently_for_each_slot() {
        let mut state = Motors::default();
        let now = Instant::now();
        state.record(0, [100, 50], now);
        state.record(1, [2, 3], now + Duration::from_millis(500));
        assert_eq!(
            state.sample(now + Duration::from_millis(700)),
            [100, 50, 2, 3]
        );
        assert_eq!(state.sample(now + Duration::from_secs(1)), [0, 0, 2, 3]);
        assert_eq!(state.sample(now + Duration::from_millis(1500)), [0; 4]);
    }

    #[test]
    fn slot_assignment_needs_exactly_one_new_slot_and_valid_worker_response() {
        assert_eq!(new_slot(5, 5), Ok(None));
        assert_eq!(new_slot(5, 13), Ok(Some(3)));
        assert_eq!(new_slot(5, 15), Err(4));
        assert_eq!(new_slot(5, 9), Err(4));
        let (tx, rx) = mpsc::sync_channel(1);
        assert_eq!(await_start(&rx, 2, || true), Err(7));
        tx.send([0, 2, 2]).unwrap();
        assert_eq!(await_start(&rx, 2, || false), Err(4));
        tx.send([0, 3, 1]).unwrap();
        assert_eq!(await_start(&rx, 2, || false), Ok([3, 1]));
        drop(tx);
        assert_eq!(await_start(&rx, 2, || false), Err(5));
    }
}
