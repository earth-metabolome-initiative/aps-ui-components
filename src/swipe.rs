//! The swipe between the phases of a procedure, free of any browser type.

/// How far in pixels a finger moves before it swipes.
const SLOP: f64 = 10.0;

/// The part of the page's width a swipe covers to open a phase.
const THRESHOLD: f64 = 0.22;

/// The part of the finger's movement the page follows where no phase lies.
const RESISTANCE: f64 = 0.16;

/// Where a phase lies from the open one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Way {
    /// Earlier in the lane, on the left.
    Previous,
    /// Later in the lane, on the right.
    Next,
    /// In the lane above.
    Above,
    /// In the lane below.
    Below,
}

/// The ways a phase lies from the open one.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[expect(clippy::struct_excessive_bools, reason = "each way has a phase or none independently")]
pub struct Neighbours {
    /// Whether one lies on the left.
    pub previous: bool,
    /// Whether one lies on the right.
    pub next: bool,
    /// Whether one lies in the lane above.
    pub above: bool,
    /// Whether one lies in the lane below.
    pub below: bool,
}

impl Neighbours {
    /// Whether a phase lies `way`.
    #[must_use]
    pub fn has(self, way: Way) -> bool {
        match way {
            Way::Previous => self.previous,
            Way::Next => self.next,
            Way::Above => self.above,
            Way::Below => self.below,
        }
    }
}

/// The axis a swipe keeps until the finger lifts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Axis {
    /// Along a lane.
    Horizontal,
    /// Between lanes.
    Vertical,
}

impl Axis {
    /// The way of a page dragged by `distance`, which uncovers the opposite
    /// side.
    fn way(self, distance: f64) -> Way {
        match (self, distance < 0.0) {
            (Self::Horizontal, true) => Way::Next,
            (Self::Horizontal, false) => Way::Previous,
            (Self::Vertical, true) => Way::Below,
            (Self::Vertical, false) => Way::Above,
        }
    }
}

/// What a lifted finger did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lift {
    /// Nothing, since the swipe follows another finger or none.
    Ignored,
    /// It tapped what lies under it.
    Tap,
    /// It swiped without opening a phase.
    Back,
    /// It opened the phase lying that way.
    Open(Way),
}

/// The situation of a swipe.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub enum Swipe {
    /// No finger is down.
    #[default]
    Idle,
    /// A finger is down and has barely moved.
    Pressed {
        /// The pointer of the finger.
        finger: i32,
        /// Where it went down.
        origin: (f64, f64),
    },
    /// A finger drags the page.
    Sliding {
        /// The pointer of the finger.
        finger: i32,
        /// Where it went down.
        origin: (f64, f64),
        /// The axis the page moves on.
        axis: Axis,
        /// How far the finger is from where it went down, along the axis.
        distance: f64,
        /// How far the page has moved along the axis.
        shown: f64,
    },
}

impl Swipe {
    /// Follows `finger`, down at `x` and `y`, unless another one is down.
    pub fn press(&mut self, finger: i32, x: f64, y: f64) {
        if *self == Self::Idle {
            *self = Self::Pressed { finger, origin: (x, y) };
        }
    }

    /// Moves `finger` to `x` and `y`, with phases lying `neighbours`.
    pub fn drag(&mut self, finger: i32, x: f64, y: f64, neighbours: Neighbours) {
        if self.finger() != Some(finger) {
            return;
        }
        let (origin, axis) = match *self {
            Self::Idle => return,
            Self::Pressed { origin, .. } => {
                let (across, down) = ((x - origin.0).abs(), (y - origin.1).abs());
                if across.hypot(down) < SLOP {
                    return;
                }
                (origin, if across >= down { Axis::Horizontal } else { Axis::Vertical })
            }
            Self::Sliding { origin, axis, .. } => (origin, axis),
        };
        let distance = match axis {
            Axis::Horizontal => x - origin.0,
            Axis::Vertical => y - origin.1,
        };
        let shown =
            if neighbours.has(axis.way(distance)) { distance } else { distance * RESISTANCE };
        *self = Self::Sliding { finger, origin, axis, distance, shown };
    }

    /// Lifts `finger` from a page `width` pixels wide, with phases lying
    /// `neighbours`.
    pub fn lift(&mut self, finger: i32, width: f64, neighbours: Neighbours) -> Lift {
        if self.finger() != Some(finger) {
            return Lift::Ignored;
        }
        match std::mem::take(self) {
            Self::Sliding { axis, distance, .. } => {
                let way = axis.way(distance);
                if distance.abs() > width * THRESHOLD && neighbours.has(way) {
                    Lift::Open(way)
                } else {
                    Lift::Back
                }
            }
            Self::Idle | Self::Pressed { .. } => Lift::Tap,
        }
    }

    /// Forgets `finger`, which the browser took for itself.
    pub fn cancel(&mut self, finger: i32) {
        if self.finger() == Some(finger) {
            *self = Self::Idle;
        }
    }

    /// The way the arrow key named `key` opens, with phases lying
    /// `neighbours`.
    #[must_use]
    pub fn key(self, key: &str, neighbours: Neighbours) -> Option<Way> {
        let way = match key {
            "ArrowLeft" => Way::Previous,
            "ArrowRight" => Way::Next,
            "ArrowUp" => Way::Above,
            "ArrowDown" => Way::Below,
            _ => return None,
        };
        (self == Self::Idle && neighbours.has(way)).then_some(way)
    }

    /// How far the page has moved right and down.
    #[must_use]
    pub fn offset(self) -> (f64, f64) {
        match self {
            Self::Sliding { axis: Axis::Horizontal, shown, .. } => (shown, 0.0),
            Self::Sliding { axis: Axis::Vertical, shown, .. } => (0.0, shown),
            Self::Idle | Self::Pressed { .. } => (0.0, 0.0),
        }
    }

    /// The finger that is down.
    fn finger(self) -> Option<i32> {
        match self {
            Self::Idle => None,
            Self::Pressed { finger, .. } | Self::Sliding { finger, .. } => Some(finger),
        }
    }
}
