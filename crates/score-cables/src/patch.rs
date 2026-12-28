use crate::{Dial, Module, Mover};

pub const BOXES: usize = 12;
pub const CABLES: usize = 24;
pub const LOOPS: usize = 4;
pub const MOVERS: usize = 8;

/// A box in its patch, by its number from 0 to 11. It stays the same while others come and go.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Id(pub u8);

/// Where a cable begins or ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    /// The sound that enters the chain. A cable can only begin here.
    In,
    Box(Id),
    /// What leaves the chain. A cable can only end here.
    Out,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cable {
    pub from: End,
    pub to: End,
    /// From 0 to 1.
    pub level: f32,
}

impl Cable {
    pub(crate) fn is_same(self, other: Self) -> bool {
        self.from == other.from && self.to == other.to
    }
}

/// Why something can't be added.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    TooManyBoxes,
    TooManyCables,
    TooManyLoops,
    TooManyMovers,
    /// The box, or the setting of it, is not there, or the cable has a wrong end.
    NotThere,
}

/// Boxes, cables and movers. A plain value: copying it is all it takes to change what plays.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Patch {
    /// In the order in which they are worked out.
    boxes: [Option<(Id, Module)>; BOXES],
    cables: [Option<Cable>; CABLES],
    movers: [Option<Mover>; MOVERS],
}

impl Default for Patch {
    /// No box, and nothing comes out.
    fn default() -> Self {
        Self {
            boxes: [None; BOXES],
            cables: [None; CABLES],
            movers: [None; MOVERS],
        }
    }
}

fn fill<T>(list: &mut [Option<T>], value: T) -> Option<()> {
    *list.iter_mut().find(|place| place.is_none())? = Some(value);
    Some(())
}

impl Patch {
    /// In the order in which they are worked out.
    pub fn boxes(&self) -> impl Iterator<Item = (Id, Module)> + '_ {
        self.boxes.iter().flatten().copied()
    }

    pub fn cables(&self) -> impl Iterator<Item = Cable> + '_ {
        self.cables.iter().flatten().copied()
    }

    pub fn movers(&self) -> impl Iterator<Item = Mover> + '_ {
        self.movers.iter().flatten().copied()
    }

    pub(crate) fn rank(&self, id: Id) -> Option<usize> {
        self.boxes().position(|(own, _)| own == id)
    }

    /// Whether this cable goes to an earlier box or to the same one. Then it arrives one sample later.
    #[must_use]
    pub fn is_loop(&self, cable: Cable) -> bool {
        let (End::Box(from), End::Box(to)) = (cable.from, cable.to) else {
            return false;
        };
        self.rank(from) >= self.rank(to)
    }

    /// One more box at the end of the order, without a cable.
    ///
    /// # Errors
    /// When there are 12.
    pub fn put(self, module: Module) -> Result<(Self, Id), Refused> {
        let free = (0..BOXES as u8).map(Id).find(|id| self.rank(*id).is_none());
        let id = free.ok_or(Refused::TooManyBoxes)?;
        Ok((self.put_as(id, module)?, id))
    }

    /// The same, for a box that had this number before, such as in a file.
    ///
    /// # Errors
    /// When the number is taken or not below 12.
    pub fn put_as(mut self, id: Id, module: Module) -> Result<Self, Refused> {
        if usize::from(id.0) >= BOXES || self.rank(id).is_some() {
            return Err(Refused::NotThere);
        }
        fill(&mut self.boxes, (id, module)).ok_or(Refused::TooManyBoxes)?;
        Ok(self)
    }

    /// A cable, or another level for the one that is there. If it would go backward without closing a loop, the order
    /// changes, so that it does not.
    ///
    /// # Errors
    /// When there are too many cables or loops, or an end is wrong.
    pub fn join(self, from: End, to: End, level: f32) -> Result<Self, Refused> {
        let is_there = |end| match end {
            End::Box(id) => self.rank(id).is_some(),
            _ => true,
        };
        if from == End::Out || to == End::In || !is_there(from) || !is_there(to) {
            return Err(Refused::NotThere);
        }
        let level = if level.is_nan() {
            0.0
        } else {
            level.clamp(0.0, 1.0)
        };
        let cable = Cable { from, to, level };
        let mut next = self;
        if let Some(own) = next
            .cables
            .iter_mut()
            .flatten()
            .find(|own| own.from == from && own.to == to)
        {
            own.level = level;
            return Ok(next);
        }
        if let (End::Box(from), End::Box(to)) = (from, to)
            && self.is_loop(cable)
            && !self.reaches(to, from)
        {
            next = next.moved_behind(to);
        }
        fill(&mut next.cables, cable).ok_or(Refused::TooManyCables)?;
        if next.cables().filter(|cable| next.is_loop(*cable)).count() > LOOPS {
            return Err(Refused::TooManyLoops);
        }
        Ok(next)
    }

    /// Without this cable.
    #[must_use]
    pub fn cut(mut self, from: End, to: End) -> Self {
        for place in &mut self.cables {
            if place.is_some_and(|cable| cable.from == from && cable.to == to) {
                *place = None;
            }
        }
        self
    }

    /// Without this box, its cables and its movers.
    #[must_use]
    pub fn remove(mut self, id: Id) -> Self {
        let mut kept = [None; BOXES];
        for (place, own) in kept
            .iter_mut()
            .zip(self.boxes().filter(|(own, _)| *own != id))
        {
            *place = Some(own);
        }
        self.boxes = kept;
        for place in &mut self.cables {
            if place.is_some_and(|cable| [cable.from, cable.to].contains(&End::Box(id))) {
                *place = None;
            }
        }
        for place in &mut self.movers {
            if place.is_some_and(|mover| mover.to == id) {
                *place = None;
            }
        }
        self
    }

    /// The same patch with another box, or other settings, in one place.
    #[must_use]
    pub fn set(mut self, id: Id, module: Module) -> Self {
        if let Some((_, own)) = self.boxes.iter_mut().flatten().find(|(own, _)| *own == id) {
            *own = module;
        }
        self
    }

    /// # Errors
    /// When there are 8, or the box has no such setting.
    pub fn moving(mut self, mover: Mover) -> Result<Self, Refused> {
        let module = self.boxes().find(|(id, _)| *id == mover.to);
        if module
            .and_then(|(_, module)| module.range(mover.dial))
            .is_none()
            || mover.toward.is_nan()
        {
            return Err(Refused::NotThere);
        }
        fill(&mut self.movers, mover).ok_or(Refused::TooManyMovers)?;
        Ok(self)
    }

    /// Another movement in the place of one that is there.
    #[must_use]
    pub fn set_mover(mut self, at: usize, mover: Mover) -> Self {
        if let Some(own) = self.movers.iter_mut().flatten().nth(at) {
            *own = mover;
        }
        self
    }

    /// Without any movement of this setting.
    #[must_use]
    pub fn still(mut self, id: Id, dial: Dial) -> Self {
        for place in &mut self.movers {
            if place.is_some_and(|mover| mover.to == id && mover.dial == dial) {
                *place = None;
            }
        }
        self
    }

    /// Every box that hears this one in the same sample, and itself.
    fn after(&self, id: Id) -> [bool; BOXES] {
        let mut found = [false; BOXES];
        let mut mark = |id: Id| {
            if let Some(place) = found.get_mut(usize::from(id.0)) {
                *place = true;
            }
        };
        mark(id);
        for (own, _) in self.boxes() {
            let is_found = found.get(usize::from(own.0)).copied().unwrap_or(false);
            if !is_found {
                continue;
            }
            for cable in self
                .cables()
                .filter(|cable| cable.from == End::Box(own) && !self.is_loop(*cable))
            {
                if let End::Box(to) = cable.to
                    && let Some(place) = found.get_mut(usize::from(to.0))
                {
                    *place = true;
                }
            }
        }
        found
    }

    /// Whether this cable closes a loop here. Nothing if one of its boxes is not here.
    pub(crate) fn closes_loop(&self, cable: Cable) -> Option<bool> {
        let is_there = |end| match end {
            End::Box(id) => self.rank(id).is_some(),
            _ => true,
        };
        (is_there(cable.from) && is_there(cable.to)).then(|| self.is_loop(cable))
    }

    fn reaches(&self, from: Id, to: Id) -> bool {
        self.after(from)
            .get(usize::from(to.0))
            .copied()
            .unwrap_or(false)
    }

    /// The box and all that hear it go to the end of the order, and stay in order among themselves.
    fn moved_behind(mut self, id: Id) -> Self {
        let after = self.after(id);
        let is_after = |id: Id| after.get(usize::from(id.0)).copied().unwrap_or(false);
        let mut next = [None; BOXES];
        let stay = self.boxes().filter(|(id, _)| !is_after(*id));
        let go = self.boxes().filter(|(id, _)| is_after(*id));
        for (place, own) in next.iter_mut().zip(stay.chain(go)) {
            *place = Some(own);
        }
        self.boxes = next;
        self
    }
}
