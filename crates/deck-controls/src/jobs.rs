use crate::action::{ACTIONS, Action, Command, Does, job_of};
use crate::grip::Grip;
use crate::handle::{Assigned, Handle, HandleKind, Touch, Usual};
use crate::shown::{Midi, ShownAssigned, ShownJob};
use crate::wheel::Wheel;
use std::time::Instant;

/// How many half steps the pitch can be bent at most, and how many when nobody chose.
const MOST_BEND: u8 = 12;
pub const USUAL_BEND: u8 = 2;
/// Half of the way down. From here on a pedal or button is pressed.
const PRESSED: f32 = 0.5;

/// Something that has a job, and how it is now.
#[derive(Debug)]
struct Worker {
    assigned: Assigned,
    does: Does,
    grip: Grip,
    is_down: bool,
    /// Where it was turned to, until that is done.
    turned: Option<f32>,
}

impl Worker {
    fn new(assigned: Assigned) -> Option<Self> {
        let does = job_of(&assigned.job)?.does;
        Some(Self {
            assigned,
            does,
            grip: Grip::default(),
            is_down: false,
            turned: None,
        })
    }
}

/// Who has which job, and what they were asked to do since the last time.
#[derive(Debug)]
pub struct Jobs {
    workers: Vec<Worker>,
    plugged: Vec<String>,
    learning: Option<&'static Action>,
    /// The pedals that let notes sound on now.
    holding: Vec<Handle>,
    was_holding: bool,
    /// What makes the song faster or slower now, and how. The last one counts.
    pushing: Vec<(Handle, f32)>,
    was_pushing: f32,
    pitch: Wheel,
    modulation: Wheel,
    /// How many half steps the pitch goes up and down.
    bend: u8,
    /// The seconds since `begun` at which the speed was tapped.
    taps: Vec<f64>,
    begun: Instant,
    pressed: Vec<Command>,
    /// What was pressed just now, for what can't wait for the window.
    just_pressed: Option<Command>,
    /// What the buttons of the deck do.
    buttons: Vec<(String, String)>,
    is_new: bool,
}

impl Default for Jobs {
    fn default() -> Self {
        Self {
            workers: Vec::new(),
            plugged: Vec::new(),
            learning: None,
            holding: Vec::new(),
            was_holding: false,
            pushing: Vec::new(),
            was_pushing: 0.0,
            pitch: Wheel::default(),
            modulation: Wheel::default(),
            bend: USUAL_BEND,
            taps: Vec::new(),
            begun: Instant::now(),
            pressed: Vec::new(),
            just_pressed: None,
            buttons: Vec::new(),
            is_new: false,
        }
    }
}

impl Jobs {
    pub fn new(assigned: Vec<Assigned>, bend: u8) -> Self {
        Self {
            workers: assigned.into_iter().filter_map(Worker::new).collect(),
            bend: bend.clamp(1, MOST_BEND),
            ..Self::default()
        }
    }

    pub fn assigned(&self) -> Vec<Assigned> {
        self.workers.iter().map(|it| it.assigned.clone()).collect()
    }

    pub fn shown(&self) -> Midi {
        let assigned = self.assigned().into_iter().map(|it| ShownAssigned {
            is_plugged: self.plugged.contains(&it.handle.device),
            handle: it.handle,
            job: it.job,
            is_reversed: it.is_reversed,
        });
        Midi {
            jobs: ACTIONS.iter().filter_map(ShownJob::of).collect(),
            assigned: assigned.collect(),
            learning: self.learning.map(|job| job.id),
            bend: self.bend,
        }
    }

    pub fn bend(&self) -> u8 {
        self.bend
    }

    /// Changes how many half steps the pitch goes up and down.
    pub fn set_bend(&mut self, notes: u8) {
        self.bend = notes.clamp(1, MOST_BEND);
        self.is_new = true;
    }

    /// Whether the window has to be told again.
    pub fn is_new(&mut self) -> bool {
        std::mem::take(&mut self.is_new)
    }

    /// Gives this job to whatever is touched next. Without a job it stops waiting for that.
    pub fn learn(&mut self, job: Option<&str>) {
        self.learning = job.and_then(job_of);
        self.is_new = true;
    }

    /// Takes the job of one of them away, or of all.
    pub fn forget(&mut self, handle: Option<&Handle>) {
        let is_it = |it: &Handle| handle.is_none_or(|handle| handle == it);
        self.workers.retain(|it| !is_it(&it.assigned.handle));
        self.holding.retain(|it| !is_it(it));
        self.pushing.retain(|(it, _)| !is_it(it));
        self.is_new = true;
    }

    /// Changes which way round a pedal works.
    pub fn reverse(&mut self, handle: &Handle) {
        self.holding.retain(|it| it != handle);
        self.pushing.retain(|(it, _)| it != handle);
        for worker in &mut self.workers {
            if worker.assigned.handle == *handle {
                worker.assigned.is_reversed = !worker.assigned.is_reversed;
                worker.is_down = false;
            }
        }
        self.is_new = true;
    }

    /// Nobody knows where the knobs of a device are that was just plugged in.
    pub fn plug_in(&mut self, device: &str) {
        self.plugged.push(device.to_owned());
        for worker in &mut self.workers {
            if worker.assigned.handle.device == device {
                worker.grip = Grip::default();
                worker.is_down = false;
                worker.turned = None;
            }
        }
        self.is_new = true;
    }

    pub fn unplug(&mut self, device: &str) {
        self.plugged.retain(|it| it != device);
        self.holding.retain(|it| it.device != device);
        self.pushing.retain(|(it, _)| it.device != device);
        self.pitch.unplug(device);
        self.modulation.unplug(device);
        self.is_new = true;
    }

    /// The pitch of a keyboard was moved, to somewhere from -1 to 1.
    pub fn bent(&mut self, device: &str, channel: u8, to: f32) {
        self.pitch.turn(device, channel, to);
    }

    /// A keyboard says that Pitch and Mod are as at the start.
    pub fn all_back(&mut self, device: &str, channel: u8) {
        self.pitch.let_go(device, channel);
        self.modulation.let_go(device, channel);
    }

    /// Follows a touch, and says whether it was for a job. If not, it can be played.
    pub fn touched(&mut self, touch: Touch) -> bool {
        if self.has_learned(&touch) {
            return true;
        }
        let is_it = |worker: &&mut Worker| worker.assigned.handle == touch.handle;
        let Some(worker) = self.workers.iter_mut().find(is_it) else {
            return self.does_as_usual(&touch);
        };
        let is_down = match touch.handle.kind {
            HandleKind::Note => touch.place > 0.0,
            HandleKind::Control => (touch.place >= PRESSED) != worker.assigned.is_reversed,
        };
        let was_down = std::mem::replace(&mut worker.is_down, is_down);
        match worker.does {
            Does::Hold => self.hold(&touch.handle, is_down),
            Does::Tap => {
                if is_down && !was_down {
                    self.taps.push(self.begun.elapsed().as_secs_f64());
                }
            }
            Does::Push(how) => {
                self.pushing.retain(|(it, _)| *it != touch.handle);
                if is_down {
                    self.pushing.push((touch.handle, how));
                }
            }
            Does::Command(command) => {
                if is_down && !was_down {
                    self.pressed.push(command);
                    self.just_pressed = Some(command);
                }
            }
            Does::Volume
            | Does::Level(_)
            | Does::ThisSound
            | Does::Knob(_)
            | Does::Shape(_)
            | Does::Effect(_)
            | Does::Speed => worker.turned = Some(touch.place),
        }
        true
    }

    fn does_as_usual(&mut self, touch: &Touch) -> bool {
        let handle = &touch.handle;
        match touch.usual {
            Some(Usual::Mod(to)) => self.modulation.turn(&handle.device, handle.channel, to),
            Some(Usual::Sustain) => self.hold(handle, touch.place >= PRESSED),
            None => return false,
        }
        true
    }

    fn hold(&mut self, handle: &Handle, is_down: bool) {
        self.holding.retain(|it| it != handle);
        if is_down {
            self.holding.push(handle.clone());
        }
    }

    /// Gives the job away that somebody chose. What teaches it does nothing else yet.
    fn has_learned(&mut self, touch: &Touch) -> bool {
        let Some(job) = self.learning else {
            return false;
        };
        let handle = &touch.handle;
        let is_up = touch.place <= 0.0;
        let is_right = match handle.kind {
            HandleKind::Note => job.is_press() && !is_up,
            HandleKind::Control => true,
        };
        let assigned = Assigned {
            handle: handle.clone(),
            job: job.id.to_owned(),
            is_reversed: job.is_press() && is_up,
        };
        let Some(worker) = Worker::new(assigned).filter(|_| is_right) else {
            return false;
        };
        self.forget(Some(handle));
        if matches!(touch.usual, Some(Usual::Mod(_))) {
            self.modulation.let_go(&handle.device, handle.channel);
        }
        self.workers.push(Worker {
            is_down: true,
            grip: Grip::at(touch.place),
            ..worker
        });
        self.learning = None;
        true
    }

    /// Whether notes sound on from now on, if that changed.
    pub fn new_hold(&mut self) -> Option<bool> {
        let is_holding = !self.holding.is_empty();
        let was_holding = std::mem::replace(&mut self.was_holding, is_holding);
        (is_holding != was_holding).then_some(is_holding)
    }

    /// How the song is pushed from now on, if that changed.
    pub fn new_push(&mut self) -> Option<f32> {
        let now = self.pushing.last().map_or(0.0, |(_, how)| *how);
        let before = std::mem::replace(&mut self.was_pushing, now);
        (now.to_bits() != before.to_bits()).then_some(now)
    }

    /// How many notes the pitch is moved from now on, if that changed.
    pub fn new_bend(&mut self) -> Option<f32> {
        self.pitch.news(f32::from(self.bend))
    }

    /// Where Mod is from now on, if that changed.
    pub fn new_mod(&mut self) -> Option<f32> {
        self.modulation.news(1.0)
    }

    /// When the speed was tapped since the last time.
    pub fn taps(&mut self) -> Vec<f64> {
        std::mem::take(&mut self.taps)
    }

    /// What the touch before this one pressed.
    pub fn just_pressed(&mut self) -> Option<Command> {
        self.just_pressed.take()
    }

    pub fn set_buttons(&mut self, jobs: Vec<(String, String)>) {
        self.buttons = jobs;
    }

    /// What a button of the deck does. Until the window has said it, Play plays.
    pub fn job_of_button(&self, button: &str) -> Option<Command> {
        if self.buttons.is_empty() {
            return Some(Command::Play).filter(|play| play.id() == button);
        }
        let (_, job) = self.buttons.iter().find(|(name, _)| name == button)?;
        Command::of(job)
    }

    /// The buttons and pedals that were pressed since the last time.
    pub fn presses(&mut self) -> Vec<Command> {
        std::mem::take(&mut self.pressed)
    }

    /// What was turned since the last time, and where to. `now` says where that is now.
    pub fn turns(&mut self, now: impl Fn(Does) -> f32) -> Vec<(Does, f32)> {
        self.workers
            .iter_mut()
            .filter_map(|worker| {
                let to = worker.turned.take()?;
                let takes = worker.grip.takes(to, now(worker.does));
                takes.then_some((worker.does, to))
            })
            .collect()
    }
}

#[cfg(test)]
mod tests;
