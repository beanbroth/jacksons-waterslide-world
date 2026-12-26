use super::models::{Kind, shape};
use super::footprint::Footprint;
use crate::course::{Course, Frame, STEP, hole::RIM};
use glam::{Vec2, Vec3, Vec3Swizzles};

// Metres kept free beside the slide and over it, and round the path of a flight
const BESIDE: f32 = 3.0;
const ABOVE: f32 = 13.0;
// A roof this far under the slide is clear of it
const BELOW: f32 = 3.5;
const FLIGHT_HALF: f32 = 9.0;
const FLIGHT_ABOVE: f32 = 20.0;
const FLIGHT_BULGE: f32 = 0.18;
const VIEW_HALF: f32 = 14.0;
// The rider's camera and how far down the road it has to see
const EYE_BACK: f32 = 6.5;
const EYE_UP: f32 = 3.4;
const ROAD: usize = 60;

struct Mark {
    pos: Vec3,
    half: f32,
    above: f32,
}

// From the rider's camera to a bit of road ahead, and on the plan its middle and half its length
struct Sight {
    eye: Vec3,
    seen: Vec3,
    middle: Vec2,
    half: f32,
}

// The space round the slide where nothing may stand
pub struct Keepout {
    marks: Vec<Mark>,
    sights: Vec<Sight>,
}

impl Keepout {
    pub fn new(course: &Course) -> Self {
        let mut marks = Vec::new();
        let mut sights = Vec::new();
        for lane in &course.lanes {
            for f in lane.frames.iter().step_by(2).chain(lane.frames.last()) {
                marks.push(Mark { pos: f.pos, half: f.half_width() + BESIDE, above: ABOVE });
            }
            let Some(end) = lane.frames.last() else { continue };
            if lane.exits.is_empty() {
                fly(&mut marks, end, course.pool);
            }
            for exit in &lane.exits {
                let next = &course.lanes[exit.lane].frames;
                if lane.jump {
                    fly(&mut marks, end, next[0].pos);
                }
                let road: Vec<&Frame> = lane.frames.iter().chain(next.iter().take(ROAD)).collect();
                look(&mut sights, &road);
            }
            if lane.exits.is_empty() {
                look(&mut sights, &lane.frames.iter().collect::<Vec<_>>());
            }
        }
        // The camera swings out beside a loop and looks back at it
        for l in &course.loops {
            marks.extend(l.view().map(|pos| Mark { pos, half: VIEW_HALF, above: ABOVE }));
        }
        if let Some(hole) = &course.hole {
            marks.push(Mark { pos: hole.mouth, half: RIM, above: FLIGHT_ABOVE });
        }
        Self { marks, sights }
    }

    // Pillars run from the slide down to the sea, so a thing beside the slide is clear of it from its top to the water
    pub fn hits(&self, kind: Kind, pos: Vec3, scale: f32) -> bool {
        let body = shape(kind);
        let (radius, low) = (body.radius * scale, pos.y + body.low * scale);
        self.marks.iter().any(|m| low < m.pos.y + m.above && m.pos.xz().distance_squared(pos.xz()) < (m.half + radius).powi(2))
    }

    // The same for a building, which may also stand wholly under the slide
    pub fn blocked(&self, print: &Footprint) -> bool {
        let near = print.near();
        let close = |m: &&Mark| near(m.pos.xz(), m.half) && print.low < m.pos.y + m.above && print.high > m.pos.y - BELOW;
        self.marks.iter().filter(close).any(|m| print.distance(m.pos) < m.half)
    }

    pub fn veils(&self, print: &Footprint) -> bool {
        let near = print.near();
        // Give or take a metre each way, as `veils` does
        self.sights.iter().filter(|s| near(s.middle, s.half + 1.5)).any(|s| print.veils(s.eye, s.seen))
    }

    pub fn hides(&self, kind: Kind, pos: Vec3, scale: f32) -> bool {
        let body = shape(kind);
        let radius = body.radius * scale + 1.0;
        let (low, high) = (pos.y + body.low * scale - 1.0, pos.y + body.high * scale + 1.0);
        self.sights.iter().any(|s| {
            let (from, along) = (s.eye.xz(), s.seen.xz() - s.eye.xz());
            let t = ((pos.xz() - from).dot(along) / along.length_squared().max(0.01)).clamp(0.0, 1.0);
            let near: Vec3 = s.eye.lerp(s.seen, t);
            Vec2::distance_squared(near.xz(), pos.xz()) < radius * radius && near.y > low && near.y < high
        })
    }
}

fn fly(marks: &mut Vec<Mark>, end: &Frame, to: Vec3) {
    let across = end.pos.distance(to);
    let steps = (across / 4.0).ceil().max(1.0);
    for i in 0..=steps as usize {
        let t = i as f32 / steps;
        let pos = end.pos.lerp(to, t) + Vec3::Y * across * FLIGHT_BULGE * 4.0 * t * (1.0 - t);
        marks.push(Mark { pos, half: FLIGHT_HALF, above: FLIGHT_ABOVE });
    }
}

fn look(sights: &mut Vec<Sight>, road: &[&Frame]) {
    for (i, f) in road.iter().enumerate().step_by(6) {
        let eye = f.pos - f.tangent * EYE_BACK + Vec3::Y * EYE_UP;
        for ahead in [20.0, 40.0, 60.0] {
            if let Some(seen) = road.get(i + (ahead / STEP) as usize) {
                let (seen, flat) = (seen.pos + Vec3::Y, seen.pos.xz());
                sights.push(Sight { eye, seen, middle: eye.xz().midpoint(flat), half: eye.xz().distance(flat) * 0.5 });
            }
        }
    }
}
