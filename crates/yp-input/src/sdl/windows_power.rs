use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, SyncSender, TryRecvError};
use std::time::{Duration, Instant};

use windows_sys::Win32::Devices::DeviceAndDriverInstallation::{
    CM_Get_DevNode_PropertyW, CM_Get_Device_IDW, CM_Get_Device_Interface_PropertyW, CM_Get_Parent,
    CM_LOCATE_DEVNODE_NORMAL, CM_Locate_DevNodeW, CR_SUCCESS, MAX_DEVICE_ID_LEN,
};
use windows_sys::Win32::Devices::Properties::{
    DEVPKEY_Device_InstanceId, DEVPROP_TYPE_BYTE, DEVPROP_TYPE_STRING,
};
use windows_sys::Win32::Foundation::DEVPROPKEY;
use windows_sys::core::GUID;

use crate::{Connection, DeviceDetails, Power};

const BATTERY_PERCENT: DEVPROPKEY = DEVPROPKEY {
    fmtid: GUID::from_u128(0x104ea319_6ee2_4701_bd47_8ddbf425bbe5),
    pid: 2,
};
const REFRESH: Duration = Duration::from_secs(5);
const MAX_AGE: Duration = Duration::from_secs(30);

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
struct Report {
    connection: Connection,
    percent: Option<u8>,
}

impl Report {
    fn apply(self, mut details: DeviceDetails) -> DeviceDetails {
        if details.connection == Connection::Unknown
            || (details.connection == Connection::Wireless
                && self.connection == Connection::Bluetooth)
        {
            details.connection = self.connection;
        }
        if details.connection == Connection::Bluetooth
            && details.battery.percent.is_none()
            && details.battery.level.is_none()
            && matches!(details.battery.power, Power::Unknown | Power::Battery)
            && let Some(percent) = self.percent
        {
            details.battery.power = Power::Battery;
            details.battery.percent = Some(percent);
            details.windows_battery = true;
        } else if details.connection == Connection::Wired
            && self.connection == Connection::Wired
            && details.battery.power == Power::Unknown
        {
            details.battery.power = Power::Wired;
        }
        details
    }
}

struct Job {
    path: Arc<str>,
    usb: Option<(u16, u16)>,
    reply: mpsc::Sender<(Instant, Report)>,
}

pub(super) struct Worker(Option<SyncSender<Job>>);

impl Worker {
    pub(super) fn new() -> Self {
        let (sender, jobs) = mpsc::sync_channel::<Job>(16);
        let started = std::thread::Builder::new()
            .name("yp-device-power".into())
            .spawn(move || {
                for job in jobs {
                    let report = query(&job.path, job.usb).unwrap_or_default();
                    let _ = job.reply.send((Instant::now(), report));
                }
            });
        Self(started.ok().map(|_| sender))
    }
}

pub(super) struct Probe {
    path: Arc<str>,
    pending: Option<Receiver<(Instant, Report)>>,
    last: Option<(Instant, Report)>,
    next: Option<Instant>,
}

impl Probe {
    pub(super) fn new(path: String) -> Self {
        Self {
            path: path.into(),
            pending: None,
            last: None,
            next: None,
        }
    }

    pub(super) fn virtual_bus(&self) -> Option<bool> {
        use windows_sys::Win32::Devices::Properties::DEVPKEY_Device_Service;
        let mut node = interface_node(&self.path)?;
        for _ in 0..12 {
            let mut kind = 0;
            let mut name = [0u16; 128];
            let mut size = std::mem::size_of_val(&name) as u32;
            let rc = unsafe {
                CM_Get_DevNode_PropertyW(
                    node,
                    &DEVPKEY_Device_Service,
                    &mut kind,
                    name.as_mut_ptr().cast(),
                    &mut size,
                    0,
                )
            };
            if rc == CR_SUCCESS && kind == DEVPROP_TYPE_STRING {
                let end = name.iter().position(|v| *v == 0)?;
                if String::from_utf16_lossy(&name[..end]).eq_ignore_ascii_case("ViGEmBus") {
                    return Some(true);
                }
            }
            if node_id(node)?.starts_with("HTREE\\ROOT") {
                return Some(false);
            }
            let mut parent = 0;
            if unsafe { CM_Get_Parent(&mut parent, node, 0) } != CR_SUCCESS || parent == node {
                return None;
            }
            node = parent;
        }
        None
    }

    pub(super) fn refine(
        &mut self,
        worker: &Worker,
        details: DeviceDetails,
        now: Instant,
    ) -> DeviceDetails {
        if self.path.is_empty()
            || (details.connection != Connection::Unknown
                && (details.battery.percent.is_some()
                    || details.battery.level.is_some()
                    || !matches!(details.battery.power, Power::Unknown | Power::Battery)))
        {
            return details;
        }
        let Some(sender) = &worker.0 else {
            return details;
        };
        if let Some(reply) = &self.pending {
            match reply.try_recv() {
                Ok(report) => {
                    self.last = Some(report);
                    self.pending = None;
                }
                Err(TryRecvError::Disconnected) => self.pending = None,
                Err(TryRecvError::Empty) => (),
            }
        }
        if self.pending.is_none() && self.next.is_none_or(|t| now >= t) {
            let (reply, result) = mpsc::channel();
            let job = Job {
                path: self.path.clone(),
                usb: details.vendor_id.zip(details.product_id),
                reply,
            };
            if sender.try_send(job).is_ok() {
                self.pending = Some(result);
            }
            self.next = Some(now + REFRESH);
        }
        self.last
            .filter(|(at, _)| now.saturating_duration_since(*at) < MAX_AGE)
            .map_or(details, |(_, report)| report.apply(details))
    }
}

fn interface_node(path: &str) -> Option<u32> {
    if path.contains('\0') || path.len() > 32767 {
        return None;
    }
    let path: Vec<u16> = path.encode_utf16().chain([0]).collect();
    let mut id = [0u16; MAX_DEVICE_ID_LEN as usize];
    let mut size = size_of_val(&id) as u32;
    let mut kind = 0;
    let result = unsafe {
        CM_Get_Device_Interface_PropertyW(
            path.as_ptr(),
            &DEVPKEY_Device_InstanceId,
            &mut kind,
            id.as_mut_ptr().cast(),
            &mut size,
            0,
        )
    };
    if result != CR_SUCCESS
        || kind != DEVPROP_TYPE_STRING
        || size < 4
        || size & 1 != 0
        || size as usize > size_of_val(&id)
        || id[..size as usize / 2 - 1].contains(&0)
        || id[size as usize / 2 - 1] != 0
    {
        return None;
    }
    let mut node = 0;
    let result = unsafe { CM_Locate_DevNodeW(&mut node, id.as_ptr(), CM_LOCATE_DEVNODE_NORMAL) };
    (result == CR_SUCCESS).then_some(node)
}

fn node_id(node: u32) -> Option<String> {
    let mut id = [0u16; MAX_DEVICE_ID_LEN as usize];
    let result = unsafe { CM_Get_Device_IDW(node, id.as_mut_ptr(), MAX_DEVICE_ID_LEN, 0) };
    if result != CR_SUCCESS {
        return None;
    }
    let end = id.iter().position(|v| *v == 0)?;
    Some(String::from_utf16(&id[..end]).ok()?.to_ascii_uppercase())
}

fn percent(node: u32) -> Option<u8> {
    let mut kind = 0;
    let mut level = 0u8;
    let mut size = 1;
    let result = unsafe {
        CM_Get_DevNode_PropertyW(node, &BATTERY_PERCENT, &mut kind, &mut level, &mut size, 0)
    };
    (result == CR_SUCCESS && kind == DEVPROP_TYPE_BYTE && size == 1 && level <= 100)
        .then_some(level)
}

fn query(path: &str, usb: Option<(u16, u16)>) -> Option<Report> {
    let start = interface_node(path)?;
    let parents = std::iter::successors(Some(start), |&node| {
        let mut parent = 0;
        let result = unsafe { CM_Get_Parent(&mut parent, node, 0) };
        (result == CR_SUCCESS && parent != node).then_some(parent)
    });
    let chain = parents
        .take(12)
        .map_while(|node| Some((node, node_id(node)?)));
    classify(chain, usb, percent)
}

fn classify(
    chain: impl IntoIterator<Item = (u32, String)>,
    usb: Option<(u16, u16)>,
    read_percent: impl Fn(u32) -> Option<u8>,
) -> Option<Report> {
    let mut bluetooth = false;
    for (node, id) in chain {
        let (bus, rest) = id.split_once('\\')?;
        match bus {
            "BTHLEDEVICE" | "BTHENUM" | "BTHLE" => {
                bluetooth = true;
                let percent = read_percent(node).filter(|level| *level <= 100);
                if percent.is_some() || rest.starts_with("DEV_") {
                    return Some(Report {
                        connection: Connection::Bluetooth,
                        percent,
                    });
                }
            }
            "USB" if !bluetooth => {
                let (vendor, product) = usb?;
                let expected = format!("VID_{vendor:04X}&PID_{product:04X}");
                let hardware = rest.split('\\').next()?;
                if hardware == expected
                    || hardware
                        .strip_prefix(&expected)
                        .is_some_and(|s| s.starts_with('&'))
                {
                    return Some(Report {
                        connection: Connection::Wired,
                        percent: None,
                    });
                }
                return None;
            }
            "HID" | "XUSB" => (),
            _ => break,
        }
    }
    bluetooth.then_some(Report {
        connection: Connection::Bluetooth,
        percent: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Battery;

    fn chain(ids: &[&str]) -> Vec<(u32, String)> {
        ids.iter()
            .enumerate()
            .map(|(i, id)| (i as u32, (*id).into()))
            .collect()
    }

    #[test]
    fn only_a_matching_usb_parent_proves_a_cable() {
        let usb = Some((0x045e, 0x0b4e));
        let direct = chain(&[r"HID\PAD", r"USB\VID_045E&PID_0B4E&MI_00"]);
        let report = classify(direct, usb, |_| None).unwrap();
        assert_eq!(report.connection, Connection::Wired);
        assert_eq!(report.percent, None);
        let unrelated = chain(&[
            r"HID\PAD",
            r"USB\VID_045E&PID_0B4F",
            r"USB\VID_045E&PID_0B4E",
        ]);
        assert_eq!(classify(unrelated, usb, |_| None), None);
        let missing = chain(&[r"HID\PAD", r"USB\VID_045E&PID_0B4E"]);
        assert_eq!(classify(missing, None, |_| None), None);
    }

    #[test]
    fn bluetooth_stops_before_the_adapter_and_rejects_invalid_values() {
        let parents = chain(&[
            r"HID\PAD",
            r"BTHLEDEVICE\SERVICE",
            r"BTHLE\DEV_PAD",
            r"USB\VID_045E&PID_0B4E",
        ]);
        for value in [0, 100, 101, 255] {
            let report = classify(parents.clone(), Some((0x045e, 0x0b4e)), |id| {
                (id == 2).then_some(value)
            })
            .unwrap();
            assert_eq!(report.connection, Connection::Bluetooth);
            assert_eq!(report.percent, (value <= 100).then_some(value));
        }
    }

    #[test]
    fn preserves_native_telemetry_and_marks_only_the_windows_result() {
        let report = Report {
            connection: Connection::Bluetooth,
            percent: Some(100),
        };
        let native = DeviceDetails {
            connection: Connection::Bluetooth,
            battery: Battery {
                power: Power::Charging,
                percent: Some(73),
                level: None,
            },
            ..Default::default()
        };
        assert_eq!(report.apply(native), native);
        let fallback = report.apply(DeviceDetails::default());
        assert_eq!(fallback.battery.percent, Some(100));
        assert!(fallback.windows_battery);
        assert_eq!(fallback.battery.power, Power::Battery);
    }

    #[test]
    fn blocked_probes_never_block_polling_or_leak_across_connections() {
        let (tx, rx) = mpsc::sync_channel(1);
        let worker = Worker(Some(tx));
        let now = Instant::now();
        let mut a = Probe::new("one".into());
        let mut b = Probe::new("two".into());
        let unknown = DeviceDetails::default();
        assert_eq!(a.refine(&worker, unknown, now), unknown);
        assert_eq!(b.refine(&worker, unknown, now), unknown);
        let job = rx.try_recv().unwrap();
        let report = Report {
            connection: Connection::Bluetooth,
            percent: Some(75),
        };
        job.reply.send((now, report)).unwrap();
        assert_eq!(a.refine(&worker, unknown, now).battery.percent, Some(75));
        assert_eq!(b.refine(&worker, unknown, now), unknown);
        assert_eq!(a.refine(&worker, unknown, now + MAX_AGE), unknown);
        assert_eq!(
            Probe::new("one".into()).refine(&worker, unknown, now),
            unknown
        );
    }
}
