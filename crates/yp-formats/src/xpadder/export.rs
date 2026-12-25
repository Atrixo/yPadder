use super::convert::{PX_PER_SPEED, control, output, turbo};
use super::{Assignment, ConvertNote, DirectionMode, MouseMode, Profile, SET_COUNT, Slot, Target};
use std::collections::BTreeMap;
use yp_model::{i18n::tr, ids::control_id, mapping::*};

fn code(out: Output) -> Option<Slot> {
    (0..=133)
        .find(|&n| match (output(n, 1), out) {
            (Some(Output::Move { dir, .. }), Output::Move { dir: other, .. }) => dir == other,
            (Some(a), b) => a == b,
            _ => false,
        })
        .map(Slot::Key)
}

fn key(k: MacroKey) -> Option<Slot> {
    code(match k {
        MacroKey::Key(k) => Output::Key(k),
        MacroKey::Mouse(b) => Output::Mouse(b),
    })
}

fn macro_slots(m: &Macro) -> Option<Vec<Slot>> {
    if m.repeat != MacroRepeat::Once {
        return None;
    }
    let mut slots = Vec::new();
    let mut held = Vec::new();
    let mut after_wait = false;
    for step in &m.steps {
        match *step {
            MacroStep::Key {
                action: MacroAction::Tap,
                key: k,
            } if held.is_empty() => {
                slots.extend([key(k)?, Slot::Pause(MACRO_TAP_MS / 10)]);
            }
            MacroStep::Key {
                action: MacroAction::Down,
                key: k,
            } if !after_wait => {
                slots.push(key(k)?);
                held.push(k);
            }
            MacroStep::Key {
                action: MacroAction::Up,
                key: k,
            } if after_wait => {
                held.remove(held.iter().position(|v| *v == k)?);
                after_wait = !held.is_empty();
            }
            MacroStep::Wheel(d) if held.is_empty() => {
                slots.push(code(Output::Wheel(d))?);
            }
            MacroStep::Wait(ms) if !after_wait && ms % 10 == 0 => {
                slots.push(Slot::Pause(ms / 10));
                after_wait = !held.is_empty();
            }
            _ => return None,
        }
    }
    if !held.is_empty() || slots.is_empty() {
        return None;
    }
    if !matches!(slots.last(), Some(Slot::Pause(_))) {
        slots.push(Slot::Pause(1));
    }
    if slots.iter().filter(|s| matches!(s, Slot::Pause(_))).count() == 1 {
        slots.push(Slot::Pause(1))
    }
    Some(slots)
}

fn speed(v: u32) -> u8 {
    (v.saturating_add(PX_PER_SPEED / 2) / PX_PER_SPEED).clamp(1, 255) as u8
}

type Reason = &'static str;

fn fill(
    a: &mut Assignment,
    b: &Binding,
    m: &Mapping,
    warn: &mut impl FnMut(Reason),
) -> Result<Option<(usize, LayerMode)>, Reason> {
    let unsupported = tr(
        "Auslöser oder Kombination nicht darstellbar, Belegung entfällt",
        "Trigger or combination unsupported, binding omitted",
    );
    if b.chord.is_some() || b.repeat_delay_ms.is_some() || (b.cycle && b.trigger != Trigger::Press)
    {
        return Err(unsupported);
    }
    a.toggle = b.toggle;
    if let Some(t) = b.turbo {
        a.turbo = true;
        a.turbo_rate = (100.0 / f32::from(t.rate_hz)).round().clamp(2.0, 250.0) as u8;
        if turbo(a.turbo_rate) != t {
            warn(tr("Turbo-Takt angenähert", "Turbo rate approximated"))
        }
    }
    let mut switch = None;
    for (i, &out) in b.outputs.iter().enumerate() {
        if b.cycle && i > 0 {
            a.slots.push(Slot::CycleStop)
        }
        match out {
            Output::Text => {
                return Err(tr(
                    "Textbaustein bleibt lokal, Belegung entfällt",
                    "Text snippet stays local, binding omitted",
                ));
            }
            Output::Layer { layer, mode }
                if b.trigger == Trigger::Press
                    && !b.cycle
                    && !b.toggle
                    && layer != b.layer
                    && usize::from(layer) < m.layers.len().min(SET_COUNT)
                    && switch.is_none() =>
            {
                a.set_select = Some(layer);
                a.toggle = mode != LayerMode::Hold;
                switch = Some((usize::from(layer), mode));
            }
            Output::Action(Action::Rumble { strength, .. })
                if !b.cycle && !a.rumble && b.trigger == Trigger::Press =>
            {
                a.rumble = true;
                a.rumble_strengths = [((u16::from(strength) * 255 + 50) / 100) as u8; 2];
                warn(tr(
                    "Vibration ohne feste Impulsdauer",
                    "Rumble without fixed pulse duration",
                ));
            }
            Output::Macro(index) if !b.cycle && b.outputs.len() == 1 => {
                let mac = m.macros.get(usize::from(index)).ok_or(unsupported)?;
                a.slots.extend(macro_slots(mac).ok_or_else(|| {
                    tr(
                        "Makro nicht als Xpadder-Sequenz darstellbar, Belegung entfällt",
                        "Macro cannot be expressed as an Xpadder sequence, binding omitted",
                    )
                })?);
                a.name = Some(clean(&mac.name));
            }
            Output::Move { speed: v, .. } => {
                let x = speed(v);
                if a.mouse_speed.is_some_and(|s| s != x) {
                    return Err(unsupported);
                }
                if u32::from(x) * PX_PER_SPEED != v {
                    warn(tr("Mausgeschwindigkeit gerundet", "Mouse speed rounded"))
                }
                a.mouse_speed = Some(x);
                a.slots.push(code(out).ok_or(unsupported)?);
            }
            _ => a.slots.push(code(out).ok_or_else(|| {
                tr(
                    "Ausgabe nicht darstellbar, Belegung entfällt",
                    "Unsupported output, binding omitted",
                )
            })?),
        }
    }
    Ok(switch)
}

fn clean(name: &str) -> String {
    name.replace(['\n', '\r', '\0'], " ")
}

fn assign(
    mut group: Vec<&Binding>,
    m: &Mapping,
    p: &mut Profile,
    layer: usize,
    target: Target,
    warn: &mut impl FnMut(Reason),
) -> Result<(), Reason> {
    let unsupported = tr(
        "Überlappende oder ungeeignete Auslöser, Belegung entfällt",
        "Overlapping or incompatible triggers, binding omitted",
    );
    let conflict = tr(
        "Konflikt mit Set-Wechsel, Belegung entfällt",
        "Conflicting set switch, binding omitted",
    );
    let i = target.index();
    if p.sets[layer].assignments[i] != Assignment::default() {
        return Err(conflict);
    }
    let mut a = Assignment::default();
    group.sort_by_key(|b| b.trigger);
    let mut edge = 0;
    let mut switch = None;
    let first = group[0];
    for (n, &b) in group.iter().enumerate() {
        if group.len() > 1
            && (first.cycle || b.cycle || first.turbo != b.turbo || first.toggle != b.toggle)
        {
            return Err(unsupported);
        }
        match b.trigger {
            Trigger::Press if n == 0 => {}
            Trigger::Hold { ms } if n == 0 && ms % 10 == 0 && (50..=10_000).contains(&ms) => {
                a.slots.push(Slot::HoldZone(ms / 10))
            }
            Trigger::Release if n + 1 == group.len() => a.slots.push(Slot::ReleaseZone(0)),
            Trigger::Duration {
                start_ms,
                end_ms: 30_000,
            } if start_ms > 0
                && start_ms % 10 == 0
                && n + 1 == group.len()
                && !matches!(first.trigger, Trigger::Release | Trigger::Axis { .. }) =>
            {
                a.slots.push(Slot::ReleaseZone(start_ms / 10));
                warn(tr(
                    "Auslösung auch nach mehr als 30 Sekunden",
                    "Also fires after more than 30 seconds",
                ));
            }
            Trigger::Axis { min_pct, max_pct }
                if matches!(first.trigger, Trigger::Axis { .. })
                    && min_pct >= edge
                    && min_pct < max_pct =>
            {
                if min_pct > edge || (n == 0 && min_pct == 0 && max_pct == 100) {
                    a.slots.push(Slot::DistanceZone(min_pct - edge))
                }
                edge = max_pct;
            }
            _ => return Err(unsupported),
        }
        let link = fill(&mut a, b, m, warn)?;
        if let Some((dest, mode)) = link {
            switch = Some((dest, mode))
        }
        if let Trigger::Axis { min_pct, max_pct } = b.trigger
            && max_pct < 100
        {
            a.slots.push(Slot::DistanceZone(max_pct - min_pct));
        }
    }
    if let Some((dest, mode)) = switch
        && mode != LayerMode::Switch
    {
        if mode == LayerMode::Hold && dest < layer {
            return Err(conflict);
        }
        let back = &mut p.sets[dest].assignments[i];
        if *back != Assignment::default()
            || m.bindings
                .iter()
                .any(|b| usize::from(b.layer) == dest && b.control == first.control)
        {
            return Err(conflict);
        }
        back.set_select = Some(layer as u8);
        back.toggle = mode == LayerMode::Toggle;
    }
    p.sets[layer].assignments[i] = a;
    Ok(())
}

pub fn from_mapping(m: &Mapping) -> (Profile, Vec<ConvertNote>) {
    let mut p = Profile::default();
    let mut notes = Vec::new();
    let mut report = |target: Option<String>, message| notes.push(ConvertNote { target, message });
    if m.one_handed_ms.is_some() {
        report(None, tr("Einhandmodus entfällt", "One-handed mode omitted"))
    }
    if !m.radial.is_empty() {
        report(None, tr("Radialmenüs entfallen", "Radial menus omitted"))
    }
    if m.gyro != GyroSettings::default() || m.touchpad != TouchpadSettings::default() {
        report(
            None,
            tr("Gyro und Touchpad entfallen", "Gyro and touchpad omitted"),
        )
    }
    if m.layers.len() > SET_COUNT {
        report(
            None,
            tr(
                "Nur die ersten acht Ebenen werden exportiert",
                "Only the first eight layers are exported",
            ),
        )
    }
    for (i, l) in m.layers.iter().take(SET_COUNT).enumerate() {
        let st = &mut p.sets[i].settings;
        if i != 0 || *l != Layer::base() {
            st.name = Some(clean(&l.name))
        }
        for (n, s) in m.sticks.iter().enumerate() {
            st.stick_dead_zones[n] = (s.inner_deadzone * 255.0).round() as u8;
            st.trigger_dead_zones[n] = (m.trigger_threshold[n] * 255.0).round() as u8;
            if s.diagonal_overlap == 0.0 {
                st.stick_modes[n] = DirectionMode::FourWay
            } else {
                st.stick_diagonal_sizes[n] = s.diagonal_overlap.round() as u8
            }
            let simple = StickSettings {
                inner_deadzone: s.inner_deadzone,
                diagonal_overlap: s.diagonal_overlap,
                mouse: s.mouse,
                ..Default::default()
            };
            if i == 0 && simple != *s {
                report(
                    Some(format!("Stick {}", n + 1)),
                    tr(
                        "Erweiterte Stickkurven und Totzonen entfallen",
                        "Advanced stick curves and dead zones omitted",
                    ),
                )
            }
        }
    }
    let mut groups = BTreeMap::new();
    for b in &m.bindings {
        groups
            .entry((usize::from(b.layer), b.control))
            .or_insert_with(Vec::new)
            .push(b);
    }
    for ((layer, c), group) in groups {
        let mut warn = |msg| report(Some(format!("Set {} · {}", layer + 1, control_id(c))), msg);
        let Some(target) = Target::all().find(|t| control(*t) == Some(c)) else {
            warn(tr(
                "Kein entsprechender Xpadder-Eingang",
                "No corresponding Xpadder input",
            ));
            continue;
        };
        if layer >= SET_COUNT {
            continue;
        }
        if let Err(message) = assign(group, m, &mut p, layer, target, &mut warn) {
            warn(message)
        }
    }
    for (layer, l) in m.layers.iter().take(SET_COUNT).enumerate() {
        if layer > 0 && l.transparent {
            report(
                Some(format!("Set {}", layer + 1)),
                tr(
                    "Durchlässige Ebene als feste Kopie der Basisbelegungen",
                    "Transparent layer uses a fixed copy of base bindings",
                ),
            );
            for i in 0..p.sets[0].assignments.len() {
                let base = &p.sets[0].assignments[i];
                let t = Target::new(i).unwrap();
                if base.set_select.is_none()
                    && p.sets[layer].assignments[i] == Assignment::default()
                    && !m
                        .bindings
                        .iter()
                        .any(|b| usize::from(b.layer) == layer && Some(b.control) == control(t))
                {
                    p.sets[layer].assignments[i] = base.clone();
                }
            }
        }
        for t in Target::all() {
            let Some(Control::Stick(side, dir)) = control(t) else {
                continue;
            };
            let Some(mouse) = m.sticks[usize::from(side == Side::Right)].mouse else {
                continue;
            };
            let a = &mut p.sets[layer].assignments[t.index()];
            if layer == 0 && dir == Dir4::Up {
                report(
                    Some(t.to_string()),
                    tr(
                        "Stick-Maus und Beschleunigung angenähert",
                        "Stick mouse and acceleration approximated",
                    ),
                )
            }
            if *a != Assignment::default() {
                report(
                    Some(format!("Set {} · {t}", layer + 1)),
                    tr(
                        "Belegung hat Vorrang vor Stick-Maus",
                        "Binding takes precedence over stick mouse",
                    ),
                );
                continue;
            }
            a.slots.extend(code(Output::Move {
                dir,
                speed: mouse.speed,
            }));
            a.mouse_speed = Some(speed(mouse.speed));
            if mouse.spring {
                a.mouse_mode = MouseMode::Spring
            }
        }
    }
    (p, notes)
}
