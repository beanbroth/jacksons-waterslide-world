use super::stance::{Cue, Feel, Floor, LEFT, RIGHT, Stance, hop};
use crate::core::{Tune, ramp, wave};
use glam::Vec3;
use std::f32::consts::{FRAC_PI_2, TAU};

const FULL_SPEED: f32 = 24.0;
const TUMBLE_SECONDS: f32 = 1.1;

const LYING: Feel = Feel {
    floor: Floor::Slide,
    body: Tune::new(3.0, 0.45),
    head: Tune::new(2.6, 0.4),
    limbs: Tune::new(1.9, 0.3),
    shift: Tune::new(4.5, 0.45),
    wind: 0.0,
};
const SPLAT: Feel = Feel { limbs: Tune::new(4.0, 0.5), ..LYING };
const SITTING: Feel = Feel {
    floor: Floor::Ring,
    body: Tune::new(1.8, 0.4),
    head: Tune::new(1.6, 0.5),
    limbs: Tune::new(1.7, 0.32),
    shift: Tune::new(1.6, 0.4),
    wind: 0.0,
};
const FLYING: Feel = Feel {
    floor: Floor::Air,
    body: Tune::new(1.5, 0.3),
    head: Tune::new(1.9, 0.25),
    limbs: Tune::new(2.1, 0.2),
    shift: Tune::new(1.6, 0.35),
    wind: 0.3,
};
const SHOWING: Feel = Feel {
    body: Tune::new(3.0, 0.5),
    head: Tune::new(2.6, 0.45),
    limbs: Tune::new(3.0, 0.35),
    wind: 0.1,
    ..FLYING
};
const TUMBLING: Feel = Feel {
    floor: Floor::Slide,
    body: Tune::new(2.6, 0.55),
    head: Tune::new(1.6, 0.25),
    limbs: Tune::new(1.2, 0.18),
    shift: Tune::new(2.2, 0.4),
    wind: 0.0,
};
const FLOATING: Feel = Feel { floor: Floor::Air, body: Tune::new(1.2, 0.4), limbs: Tune::new(2.0, 0.35), ..SITTING };

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Glide {
    Hero,
    Fist,
    Plane,
    Crawl,
}

// Mostly the superhero
pub const GLIDES: [Glide; 5] = [Glide::Hero, Glide::Fist, Glide::Hero, Glide::Plane, Glide::Crawl];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lounge {
    Look,
    Kick,
    Doze,
    Wave,
}

pub const LOUNGES: [Lounge; 4] = [Lounge::Look, Lounge::Kick, Lounge::Doze, Lounge::Wave];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Flail {
    Flap,
    Windmill,
    Panic,
    Swim,
}

pub const FLAILS: [Flail; 4] = [Flail::Flap, Flail::Windmill, Flail::Panic, Flail::Swim];

// Whole turns like a top and rolls like a log
pub const TUMBLES: [(f32, f32); 3] = [(2.0, 0.0), (0.0, 2.0), (1.0, 1.0)];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Swim {
    Paddle,
    Wave,
    Splash,
}

pub const SWIMS: [Swim; 3] = [Swim::Paddle, Swim::Wave, Swim::Splash];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Trick {
    Star,
    Flap,
    Fist,
}

pub const TRICKS: [Trick; 3] = [Trick::Star, Trick::Flap, Trick::Fist];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Hero {
    Both,
    Fist,
    Wide,
}

pub const HEROES: [Hero; 4] = [Hero::Both, Hero::Fist, Hero::Both, Hero::Wide];

pub fn belly(cue: &Cue) -> Stance {
    let mut s = Stance::new(LYING);
    let c = cue.clock;
    let fast = (cue.speed / FULL_SPEED).min(1.0);
    let kick = wave(c * 2.4);
    let steer = cue.steer;

    s.body = Vec3::new(FRAC_PI_2 - 0.06 * fast, -0.3 * steer, 0.24 * steer + 0.05 * wave(c * 0.8));
    s.shift.y = fast * 0.5 * (wave(c * 1.7) * wave(c * 2.9 + 0.3) - 0.3).max(0.0);
    s.head = Vec3::new(-0.8 + 0.06 * wave(c * 1.3), -0.5 * steer + (0.5 - 0.36 * fast) * wave(c * 0.31), 0.0);
    s.arms = [1.0, -1.0].map(|side| Vec3::new(0.1 + 0.07 * side * wave(c * 1.9), 2.88 + 0.08 * wave(c * 0.9 + side * 0.2), 0.0));
    s.legs = [1.0, -1.0].map(|side| Vec3::new(-0.2 - 0.05 * fast + (0.16 + 0.1 * fast) * side * kick, 0.14 + 0.08 * fast, 0.0));

    let (hand, other) = cue.hands();
    match GLIDES[cue.pick % GLIDES.len()] {
        Glide::Hero => {}
        Glide::Fist => s.arms[other] = Vec3::new(-0.12 + 0.1 * kick, 0.32, 0.0),
        Glide::Plane => {
            let tip = 0.22 * wave(c * 0.9);
            s.arms[RIGHT] = Vec3::new(0.18, 1.75 + tip, 0.0);
            s.arms[LEFT] = Vec3::new(0.18, 1.75 - tip, 0.0);
        }
        Glide::Crawl => {
            let stroke = cue.t * 1.6;
            s.arms[hand].x += 0.5 * wave(stroke).max(0.0);
            s.arms[other].x += 0.5 * wave(stroke + 0.5).max(0.0);
            s.arms[hand].y -= 0.5 * wave(stroke + 0.25).max(0.0);
            s.arms[other].y -= 0.5 * wave(stroke + 0.75).max(0.0);
        }
    }

    if cue.splat > 0.0 {
        s.feel = SPLAT;
        s.shift.y = 0.0;
        s.arms = [Vec3::new(0.0, 1.8, 0.0); 2];
        s.legs = [Vec3::new(0.0, 0.85, 0.0); 2];
        s.head = Vec3::new(-0.15, 0.0, 0.0);
        s.squash = 0.86;
    }
    s
}

pub fn ring(cue: &Cue) -> Stance {
    let mut s = Stance::new(SITTING);
    let c = cue.clock;
    s.shift.y = 0.14 * wave(c * 0.45);
    s.body = Vec3::new(-0.8 + 0.05 * wave(c * 0.45 + 0.2), 0.1 * wave(c * 0.13), 0.08 * wave(c * 0.31));
    s.head = Vec3::new(0.3, 0.25 * wave(c * 0.11), 0.05 * wave(c * 0.2));
    s.arms = [0.0, 0.3].map(|phase| Vec3::new(-0.3 + 0.08 * wave(c * 0.4 + phase), 1.3 + 0.08 * wave(c * 0.5 + phase), 0.0));
    s.legs = [0.0, 0.4].map(|phase| Vec3::new(1.2 + 0.1 * wave(c * 0.5 + phase), 0.32, 0.0));

    let (hand, _) = cue.hands();
    match LOUNGES[cue.pick % LOUNGES.len()] {
        Lounge::Look => s.head.y = if cue.t < cue.length * 0.5 { 0.85 } else { -0.85 } * cue.side,
        Lounge::Kick => {
            s.legs[RIGHT].x += 0.35 * wave(c * 1.7);
            s.legs[LEFT].x -= 0.35 * wave(c * 1.7);
        }
        Lounge::Doze => s.head = Vec3::new(-0.45, 0.2 * cue.side, 0.3 * cue.side),
        Lounge::Wave => {
            if cue.t < 1.6 {
                s.arms[hand] = Vec3::new(0.2, 2.5 + 0.4 * wave(cue.t * 2.4), 0.0);
            }
            s.head.y = 0.6 * cue.side;
        }
    }
    s
}

pub fn fly(cue: &Cue) -> Stance {
    let mut s = Stance::new(FLYING);
    let (c, t) = (cue.clock, cue.t);
    s.body = Vec3::new(FRAC_PI_2 - 0.15 + 0.4 * wave(c * 0.9), 0.3 * wave(c * 0.7 + 0.3), 0.55 * wave(c * 0.8 + 0.6) + 0.2 * cue.steer);
    s.head = Vec3::new(-0.5 + 0.4 * wave(c * 1.7), 0.6 * wave(c * 1.3), 0.0);

    let run = c * 1.9;
    s.legs = [0.0, 0.5].map(|phase| Vec3::new(1.15 * wave(run + phase), 0.5 + 0.45 * wave(run + phase + 0.25), 0.0));

    let beat = c * 2.3;
    s.arms = match FLAILS[cue.pick % FLAILS.len()] {
        Flail::Flap => [0.0, 0.04].map(|late| Vec3::new(0.2, 1.6 + 1.2 * wave(beat - late), 0.0)),
        Flail::Windmill => [0.0, 0.5].map(|half| Vec3::new((t * 1.8 + half) * TAU * cue.side, 0.45, 0.0)),
        Flail::Panic => [0.0, 0.37].map(|late| Vec3::new(0.9 * wave(beat * 0.8 - late), 1.5 + 1.15 * wave(beat * 1.2 - late), 0.0)),
        Flail::Swim => [0.0, 0.5].map(|half| Vec3::new(1.6 + 1.5 * wave(beat * 0.8 + half), 0.5 + 0.4 * wave(beat * 0.8 + half + 0.25), 0.0)),
    };
    s
}

pub fn trick(cue: &Cue) -> Stance {
    let mut s = Stance::new(SHOWING);
    let (c, t) = (cue.clock, cue.t);
    s.body = Vec3::new(FRAC_PI_2 - 0.35, 0.0, 0.12 * wave(c * 1.1));
    s.head = Vec3::new(-0.7, 0.35 * wave(c * 0.9), 0.0);
    s.legs = [1.0, -1.0].map(|side| Vec3::new(-0.15 + 0.3 * side * wave(c * 1.6), 0.75, 0.0));
    let (hand, other) = cue.hands();
    match TRICKS[cue.pick % TRICKS.len()] {
        Trick::Star => s.arms = [1.0, -1.0].map(|side| Vec3::new(0.1, 2.0 + 0.15 * side * wave(c * 2.0), 0.0)),
        Trick::Flap => s.arms = [0.0, 0.05].map(|late| Vec3::new(0.15, 1.6 + 1.0 * wave(t * 3.0 - late), 0.0)),
        Trick::Fist => {
            s.arms[hand] = Vec3::new(0.2, 2.9, 0.0);
            s.arms[other] = Vec3::new(-0.3, 1.0 + 0.3 * wave(c * 2.4), 0.0);
        }
    }
    s
}

// Flat out with its arms ahead, riding up and down on the beat of the wings
pub fn soar(cue: &Cue) -> Stance {
    let mut s = Stance::new(SHOWING);
    let c = cue.clock;
    let steer = cue.steer;
    s.body = Vec3::new(FRAC_PI_2 - 0.12, -0.35 * steer, 0.5 * steer + 0.06 * wave(c * 0.7));
    s.head = Vec3::new(-0.95, -0.4 * steer, 0.0);
    s.legs = [1.0, -1.0].map(|side| Vec3::new(-0.12 + 0.1 * side * wave(c * 1.5), 0.1, 0.0));
    let ahead = Vec3::new(0.12 + 0.05 * wave(c * 1.3), 2.95, 0.0);
    let (hand, other) = cue.hands();
    s.arms = [ahead; 2];
    match HEROES[cue.pick % HEROES.len()] {
        Hero::Both => {}
        Hero::Fist => s.arms[other] = Vec3::new(-0.15, 0.25, 0.0),
        Hero::Wide => {
            s.arms[hand] = Vec3::new(0.1, 1.9 + 0.1 * wave(c * 1.1), 0.0);
            s.arms[other] = Vec3::new(0.1, 1.9 - 0.1 * wave(c * 1.1), 0.0);
        }
    }
    s
}

pub fn tumble(cue: &Cue) -> Stance {
    let mut s = Stance::new(TUMBLING);
    let c = cue.clock;
    let left = 1.0 - (cue.t / TUMBLE_SECONDS).clamp(0.0, 1.0);
    let round = (1.0 - left * left) * TAU * cue.side;
    let (turns, rolls) = TUMBLES[cue.pick % TUMBLES.len()];
    s.body = Vec3::new(FRAC_PI_2 + 0.3 * left * wave(c * 1.7), turns * round, rolls * round);
    s.shift.y = hop(cue.t, 0.0, 0.5, 1.2);
    s.head = Vec3::new(-0.2, 0.5 * wave(c * 1.9), 0.0);
    let flail = 0.7 * left;
    s.arms = [0.0, 0.4].map(|late| Vec3::new(flail * wave(c * 2.1 - late), 1.7 + flail * wave(c * 1.7 - late), 0.0));
    s.legs = [0.0, 0.5].map(|late| Vec3::new(flail * wave(c * 1.8 - late), 0.6 + 0.4 * flail * wave(c * 1.4 - late), 0.0));
    s
}

pub fn float(cue: &Cue) -> Stance {
    let mut s = Stance::new(FLOATING);
    let c = cue.clock;
    s.shift.y = 0.22 * wave(c * 0.5);
    s.body = Vec3::new(-0.08 + 0.07 * wave(c * 0.4), 0.2 * wave(c * 0.09), 0.1 * wave(c * 0.33));
    s.head = Vec3::new(-0.1, 0.4 * wave(c * 0.13), 0.08 * wave(c * 0.4));
    s.arms = [0.0, 0.5].map(|phase| Vec3::new(0.35 + 0.35 * wave(c * 0.8 + phase), 1.3 + 0.25 * wave(c * 0.8 + phase + 0.25), 0.0));
    s.legs = [0.0, 0.5].map(|phase| Vec3::new(0.5 * wave(c * 0.9 + phase), 0.15, 0.0));

    let (hand, _) = cue.hands();
    match SWIMS[cue.pick % SWIMS.len()] {
        Swim::Paddle => {}
        Swim::Wave => {
            s.arms[hand] = Vec3::new(0.1, 2.45 + 0.45 * wave(cue.t * 2.4), 0.0);
            s.body.z -= 0.14 * cue.side;
            s.head.z = -0.15 * cue.side;
        }
        Swim::Splash => {
            let up = ramp(0.0, 0.3, cue.t) * wave(cue.t * 1.8);
            s.arms = [Vec3::new(0.1, 2.3 + 0.35 * up, 0.0); 2];
            s.shift.y += 0.3 * up;
            s.head.x = -0.3;
        }
    }
    s
}
