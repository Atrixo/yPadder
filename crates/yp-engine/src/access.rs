use super::*;

#[derive(Default)]
pub(super) struct Access {
    buttons: BTreeMap<Button, Latch>,
    keys: BTreeMap<KeyCode, Latch>,
}

#[derive(Default)]
struct Latch {
    down: bool,
    spent: bool,
    combined: bool,
    until: Option<Duration>,
}

impl Latch {
    fn update(&mut self, down: bool, now: Duration, timeout: Duration) {
        if self.until.is_some_and(|until| now >= until) {
            self.until = None;
        }
        if down && !self.down {
            self.combined = false;
            self.spent = self.until.is_some();
            self.until = None;
        }
        if !down && self.down && !self.spent {
            self.until = Some(now + timeout);
        }
        self.down = down;
    }

    fn consume(&mut self) {
        self.spent = true;
        self.until = None;
    }
}

pub(super) fn modifier(k: KeyCode) -> bool {
    matches!(
        (k.scancode, k.extended),
        (0x1d | 0x38, _) | (0x2a | 0x36, false)
    )
}

impl Access {
    pub(super) fn new(mapping: &Mapping) -> Self {
        let mut access = Self::default();
        if mapping.one_handed_ms.is_some() {
            for b in &mapping.bindings {
                if let Some(chord) = b.chord {
                    access.buttons.entry(chord).or_default();
                }
                if let [Output::Key(key)] = b.outputs.as_slice()
                    && modifier(*key)
                    && !b.toggle
                    && b.turbo.is_none()
                    && b.trigger == Trigger::Press
                {
                    access.keys.entry(*key).or_default();
                }
            }
        }
        access
    }

    pub(super) fn button_down(&self, b: Button) -> bool {
        self.buttons.get(&b).is_some_and(|s| s.until.is_some())
    }

    pub(super) fn update(&mut self, state: &GamepadState, now: Duration, timeout: Duration) {
        for (&button, latch) in &mut self.buttons {
            latch.update(state.buttons.is_pressed(button), now, timeout);
        }
    }

    pub(super) fn consume(&mut self, button: Button) {
        if let Some(s) = self.buttons.get_mut(&button) {
            s.consume();
        }
    }

    pub(super) fn outputs(
        &mut self,
        wanted: &mut BTreeMap<Held, u32>,
        down: &BTreeSet<KeyCode>,
        now: Duration,
        timeout: Duration,
    ) {
        let combined = wanted
            .keys()
            .any(|key| !matches!(key, Held::Key(k) if modifier(*k)));
        for (&key, latch) in &mut self.keys {
            let pressing = down.contains(&key);
            latch.update(pressing, now, timeout);
            if combined && latch.until.is_some() {
                latch.combined = true;
            }
            if !combined {
                latch.combined = false;
            }
            if latch.until.is_some() || latch.combined {
                wanted.entry(Held::Key(key)).or_insert(1);
            }
            if combined {
                latch.consume();
            }
        }
    }

    pub(super) fn clear(&mut self) {
        for latch in self.keys.values_mut().chain(self.buttons.values_mut()) {
            *latch = Latch::default();
        }
    }
}

impl Engine {
    pub fn layer_order(&self) -> &[u8] {
        &self.layer_order
    }

    pub fn take_snippets(&mut self) -> Vec<String> {
        std::mem::take(&mut self.snippets)
    }

    pub(super) fn rebuild_layers(&mut self, holds: &mut [(Duration, usize, u8)]) {
        holds.sort_unstable();
        self.layer_order.clear();
        for index in holds
            .iter()
            .rev()
            .map(|(_, _, layer)| *layer)
            .chain([self.current, 0])
        {
            if self.layer_order.contains(&index) {
                continue;
            }
            if let Some(layer) = self.mapping.layers.get(usize::from(index)) {
                self.layer_order.push(index);
                if index == 0 || !layer.transparent {
                    break;
                }
            }
        }
        self.layer = self.layer_order.first().copied().unwrap_or_default();
    }
}

#[cfg(test)]
mod tests;
