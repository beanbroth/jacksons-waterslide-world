pub mod bounce;
pub mod flight;
mod fork;
mod frame;
mod furniture;
pub mod generate;
pub mod hole;
pub mod loops;
pub mod mesh;
mod pen;
mod pillars;
pub mod rim;
mod scatter;
mod section;
mod sheet;
mod stacks;
mod stream;
mod water;

pub use bounce::Bounce;
pub use frame::Frame;
pub use stacks::bouncers;
pub use furniture::Furniture;
pub use hole::{Bump, BumpKind, Hole, Restaurant};
use glam::Vec3;
pub use loops::Loop;
pub use rim::Leap;
#[cfg(test)]
pub use stream::pour;

// Metres between frames
pub const STEP: f32 = 1.0;

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Spot {
    pub lane: usize,
    pub s: f32,
    pub x: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Flavor {
    Trunk,
    Stars,
    Boosts,
    Jumps,
    Smash,
}

#[derive(Clone, Copy, Debug)]
pub struct Exit {
    pub lane: usize,
    // Where the next lane's centre lies across this lane's end, in metres right
    pub offset: f32,
}

// Where the water runs across one slice of the slide: its middle in metres right of the centre, and half its width
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Stream {
    pub x: f32,
    pub half: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ending {
    // Into the pool
    Pool,
    // Down the rocky hole
    Hole,
}

pub struct Lane {
    pub frames: Vec<Frame>,
    // One for each frame
    pub stream: Vec<Stream>,
    // One to three. More than one is a fork. Empty is the end of the slide
    pub exits: Vec<Exit>,
    pub flavor: Flavor,
    // Course distance at this lane's start and per metre of it, so every branch covers the same progress
    pub start: f32,
    pub scale: f32,
    // The lane ends on a ramp: riders fly off it and land on its one exit
    pub jump: bool,
}

// Mirrored by SMASHED in web/js/calls.js and SMASHES in web/js/audio.js
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PropKind {
    Crate,
    BeachBall,
    Duck,
    Ring,
    Pin,
    Barrel,
    Balloon,
    Present,
    Cone,
    TaxiBarrel,
    Pizza,
    Pretzel,
    Bagel,
    HotDog,
    Cart,
    Sign,
    Hydrant,
    Bauble,
    CandyCane,
    Snowman,
    Gingerbread,
    IceCream,
    Popcorn,
    Spotlight,
    Drum,
    TopHat,
    Letter,
    Pumpkin,
    Leaves,
    Basket,
    COUNT,
}

#[derive(Clone, Copy, Debug)]
pub struct PropSpot {
    pub kind: PropKind,
    pub pos: Vec3,
    pub yaw: f32,
    pub scale: f32,
    pub spot: Spot,
    // Which of its kind's colours it has, or which letter it is
    pub look: usize,
}

#[derive(Clone, Copy, Debug)]
pub struct StarSpot {
    pub pos: Vec3,
    pub up: Vec3,
    pub spot: Spot,
    // Stars laid out together share one, and all of them caught earn a little speed
    pub row: usize,
}

pub struct Course {
    pub level: u32,
    pub lanes: Vec<Lane>,
    // Course distance to the end of the last lane, whose ramp throws riders at the pool
    pub length: f32,
    // The middle of what the last ramp throws riders at, at the height of the ground there
    pub pool: Vec3,
    pub ending: Ending,
    // What `Ending::Hole` ends in
    pub hole: Option<Hole>,
    // Stars that earn the wings, in a level that has them
    pub wings: Option<u32>,
    pub stars: Vec<StarSpot>,
    pub props: Vec<PropSpot>,
    pub boosts: Vec<Spot>,
    pub leaps: Vec<Leap>,
    pub loops: Vec<Loop>,
    pub bounce: Option<Bounce>,
}

pub enum Step {
    On(Spot),
    // Left the slide over a ramp, `lane` is the one that ended
    Off { lane: usize },
}

impl Lane {
    pub fn len(&self) -> f32 {
        self.frames.len().saturating_sub(1) as f32 * STEP
    }

    pub fn frame(&self, s: f32) -> Frame {
        let at = (s / STEP).clamp(0.0, (self.frames.len() - 1) as f32);
        let i = (at as usize).min(self.frames.len().saturating_sub(2));
        self.frames[i].mix(&self.frames[(i + 1).min(self.frames.len() - 1)], at - i as f32)
    }
}

impl Lane {
    pub fn stream(&self, s: f32) -> Stream {
        let at = (s / STEP).clamp(0.0, (self.stream.len() - 1) as f32);
        let i = (at as usize).min(self.stream.len().saturating_sub(2));
        let (a, b, t) = (self.stream[i], self.stream[(i + 1).min(self.stream.len() - 1)], at - i as f32);
        Stream { x: a.x + (b.x - a.x) * t, half: a.half + (b.half - a.half) * t }
    }
}

impl Course {
    pub fn frame(&self, spot: Spot) -> Frame {
        self.lanes[spot.lane].frame(spot.s)
    }

    pub fn distance(&self, spot: Spot) -> f32 {
        let lane = &self.lanes[spot.lane];
        lane.start + spot.s * lane.scale
    }

    pub fn advance(&self, mut spot: Spot, by: f32) -> Step {
        spot.s += by;
        loop {
            let lane = &self.lanes[spot.lane];
            let over = spot.s - lane.len();
            if over < 0.0 {
                return Step::On(spot);
            }
            if lane.jump || lane.exits.is_empty() {
                return Step::Off { lane: spot.lane };
            }
            let mut exit = lane.exits[0];
            for e in &lane.exits {
                if (spot.x - e.offset).abs() < (spot.x - exit.offset).abs() {
                    exit = *e;
                }
            }
            spot = Spot { lane: exit.lane, s: over, x: spot.x - exit.offset };
        }
    }

    // Where a flying body is over a lane: the spot below it and its height over the surface there.
    // `s` is negative before the lane starts. `hint` is the last answer's `s`
    pub fn over(&self, lane: usize, pos: Vec3, hint: f32) -> (Spot, f32) {
        let l = &self.lanes[lane];
        let mut s = hint.clamp(0.0, l.len());
        let mut ahead = 0.0;
        for _ in 0..6 {
            let f = l.frame(s);
            ahead = (pos - f.pos).dot(f.tangent);
            s = (s + ahead).clamp(0.0, l.len());
            if ahead.abs() < 0.05 {
                break;
            }
        }
        let f = l.frame(s);
        let x = (pos - f.pos).dot(f.right);
        let height = (pos - f.point(x)).dot(f.normal(x));
        let s = if s <= 0.0 && ahead < 0.0 { ahead } else { s };
        (Spot { lane, s, x }, height)
    }
}

#[cfg(test)]
mod tests;
