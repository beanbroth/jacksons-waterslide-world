use super::bounce;
use super::flight::{Flight, SPEED};
use super::furniture::Part;
use super::pen::RADIUS;
use super::loops::LONG;
use super::section::THICK;
use super::{Course, Frame};
use crate::core::Rgb;
use crate::core::color::STEEL;
use crate::render::{Builder, Library, MeshId, Meshes, Queue};
use glam::{Affine3A, Mat3, Quat, Vec3};
use std::f32::consts::{PI, TAU};

const APART: f32 = 23.0;
const FOOT: f32 = -4.0;
const FAR: f32 = 260.0;
const CRADLE_FAR: f32 = 150.0;
const JOINT_FAR: f32 = 90.0;
const BRACE_FAR: f32 = 140.0;
const MARGIN: f32 = 1.0;
const BEAM: f32 = 0.45;
const BAY: f32 = 15.0;
const BAYS: usize = 14;
// How far out the outer foot of a loop's A-frame may stand for each metre of its height, and the most metres in all
const LEANS: [f32; 5] = [0.3, 0.22, 0.4, 0.14, 0.08];
const LEAN_MOST: f32 = 16.0;
// Metres of the ring either side of an A-frame that curve away from it
const OWN: f32 = 30.0;
// Under the giant trampoline: how many legs, metres from its middle to them and down from it to their tops, and how far out
// their feet may stand
const MAT_LEGS: usize = 8;
const MAT_OUT: f32 = bounce::RIM - 1.0;
const MAT_UNDER: f32 = 0.7;
const MAT_BAYS: usize = 3;
const SPREADS: [f32; 6] = [3.0, 6.0, 0.0, 10.0, -5.0, -10.0];
const JOINT_STEEL: Rgb = Rgb::hex(0x646b73);
// Metres to move along the slide looking for a clear way down
const SHIFTS: [f32; 7] = [0.0, 3.0, -3.0, 6.0, -6.0, 8.0, -8.0];

struct Pillar {
    top: Vec3,
    from: usize,
    to: usize,
}

// Rolled steel from web/models/props.bin. A metre long up from the origin and one in radius, but for the foot, which is
// for a leg half a metre in radius
struct Steel {
    leg: MeshId,
    beam: MeshId,
    brace: MeshId,
    joint: MeshId,
    foot: MeshId,
    // The right half of a cradle under the trough, from where its floor starts to curve
    rib: MeshId,
}

pub struct Pillars {
    steel: Steel,
    pillars: Vec<Pillar>,
    parts: Vec<Part>,
}

struct Block {
    pos: Vec3,
    half: f32,
}

#[derive(Clone, Copy)]
struct Leg {
    top: Vec3,
    foot: Vec3,
    radius: f32,
}

impl Leg {
    fn at(&self, y: f32) -> Vec3 {
        self.top.lerp(self.foot, ((self.top.y - y) / (self.top.y - self.foot.y)).clamp(0.0, 1.0))
    }

    fn clear(&self, blocks: &[Block]) -> bool {
        blocks.iter().all(|b| {
            let near = b.half + self.radius + MARGIN;
            b.pos.y > self.top.y - 3.0 || (self.at(b.pos.y + 1.0) - b.pos).with_y(0.0).length_squared() > near * near
        })
    }
}

impl Pillars {
    pub fn new(meshes: &mut Meshes, library: &Library) -> Self {
        let mut cradle = Builder::new();
        rib(&mut cradle);
        let steel = Steel {
            leg: library.get("steel_leg").mesh,
            beam: library.get("steel_beam").mesh,
            brace: library.get("steel_brace").mesh,
            joint: library.get("steel_joint").mesh,
            foot: library.get("steel_foot").mesh,
            rib: meshes.add(cradle.done()),
        };
        Self { steel, pillars: Vec::new(), parts: Vec::new() }
    }

    pub fn reset(&mut self, course: &Course) {
        self.pillars.clear();
        self.parts.clear();
        let all = blocks(course, |_, _| false);
        for (n, lane) in course.lanes.iter().enumerate() {
            let count = (lane.len() / APART).floor().max(1.0) as usize;
            let apart = lane.len() / count as f32;
            for i in 0..count {
                let s = (i as f32 + 0.5) * apart;
                if course.loops.iter().any(|l| l.lane == n && s > l.from && s < l.to()) {
                    continue;
                }
                let slim = (i + n) % 2 == 0;
                let found = SHIFTS.iter().find_map(|by| {
                    let f = lane.frame((s + by).clamp(1.0, lane.len() - 1.0));
                    [slim, !slim].into_iter().find_map(|slim| {
                        let legs = if slim { mast(&f) } else { pair(&f) };
                        legs.iter().flatten().all(|leg| leg.clear(&all)).then_some((f, legs))
                    })
                });
                if let Some((f, legs)) = found {
                    self.raise(&f, legs, true);
                }
            }
        }
        for l in &course.loops {
            // An A-frame at each side of the ring, where the slide goes straight up and straight down
            let lane = &course.lanes[l.lane];
            let steep = |up: f32| (0..LONG).map(|i| l.from + i as f32).max_by(|a, b| (lane.frame(*a).tangent.y * up).total_cmp(&(lane.frame(*b).tangent.y * up)));
            for s in [steep(1.0), steep(-1.0)].into_iter().flatten() {
                let f = &lane.frame(s);
                let blocks = blocks(course, |n, at| n == l.lane && (at - s).abs() < OWN);
                let legs = LEANS.iter().map(|lean| a_frame(f, *lean)).find(|legs| legs.iter().flatten().all(|leg| leg.clear(&blocks)));
                if let Some(legs) = legs {
                    self.raise(f, legs, true);
                }
            }
        }
        if let Some(b) = &course.bounce {
            self.hold_up(b, &all);
        }
        let start = course.lanes[0].frames[0];
        let deck = Frame { pos: start.pos - start.tangent * 4.0 - start.up * 0.7, ..start };
        self.raise(&deck, pair(&deck), false);
    }

    // A ring of legs under the trampoline's rim, braced to each other
    fn hold_up(&mut self, b: &bounce::Bounce, blocks: &[Block]) {
        let from = self.parts.len();
        let radius = thick(b.middle.y) * 1.3;
        let legs: [Option<Leg>; MAT_LEGS] = std::array::from_fn(|i| {
            let out = Quat::from_rotation_y((i as f32 + 0.5) / MAT_LEGS as f32 * TAU) * b.ahead;
            let top = b.middle + out * MAT_OUT - Vec3::Y * MAT_UNDER;
            let leg = |by: &f32| Leg { top, foot: (top + out * *by).with_y(FOOT), radius };
            SPREADS.iter().map(leg).find(|leg| leg.clear(blocks))
        });
        let Steel { leg: long, brace, joint, foot, .. } = self.steel;
        for (i, leg) in legs.iter().enumerate() {
            let Some(leg) = leg else { continue };
            self.add(long, rod(leg.foot, leg.top, leg.radius), STEEL, f32::MAX);
            self.add(foot, Affine3A::from_scale_rotation_translation(Vec3::splat(radius * 2.0), Quat::IDENTITY, leg.at(0.0)), JOINT_STEEL, CRADLE_FAR);
            let Some(next) = &legs[(i + 1) % MAT_LEGS] else { continue };
            for bay in 0..MAT_BAYS {
                let (high, low) = (b.middle.y - 4.0 - bay as f32 * BAY, b.middle.y - 4.0 - (bay + 1) as f32 * BAY);
                if low < 4.0 {
                    break;
                }
                self.add(joint, rod(leg.at(low - 0.5), leg.at(low + 0.5), radius), JOINT_STEEL, BRACE_FAR);
                self.add(brace, rod(leg.at(low), next.at(low), 0.16), STEEL, BRACE_FAR);
                self.add(brace, rod(leg.at(high), next.at(low), 0.12), STEEL, BRACE_FAR);
            }
        }
        self.pillars.push(Pillar { top: b.middle, from, to: self.parts.len() });
    }

    fn raise(&mut self, f: &Frame, legs: [Option<Leg>; 2], cradled: bool) {
        let from = self.parts.len();
        let turned = Mat3::from_cols(f.right, f.up, -f.tangent);
        let under = f.pos - f.up * (THICK + BEAM * 0.5);
        let wide = 2.0 * (f.flat + 0.5);
        let deep = legs.iter().flatten().map(|leg| leg.radius * 2.5).fold(0.0, f32::max);
        let Steel { leg: long, beam, brace, joint, foot, rib } = self.steel;
        let beamed = Affine3A::from_mat3_translation(turned * Mat3::from_diagonal(Vec3::new(wide, BEAM, deep)), under);
        self.add(beam, beamed, JOINT_STEEL, FAR);
        for (side, half_turn) in [(1.0, 0.0), (-1.0, PI)].into_iter().filter(|_| cradled) {
            let at = Affine3A::from_mat3_translation(turned * Mat3::from_rotation_y(half_turn), f.pos + f.right * f.flat * side);
            self.add(rib, at, JOINT_STEEL, CRADLE_FAR);
        }
        for leg in legs.iter().flatten() {
            self.add(long, rod(leg.foot, leg.top, leg.radius), STEEL, f32::MAX);
            let base = Affine3A::from_scale_rotation_translation(Vec3::splat(leg.radius * 2.0), Quat::IDENTITY, leg.at(0.0));
            self.add(foot, base, JOINT_STEEL, CRADLE_FAR);
        }

        for bay in 1..BAYS {
            let y = f.pos.y - bay as f32 * BAY + BAY - 4.0;
            if y < 6.0 {
                break;
            }
            for leg in legs.iter().flatten() {
                self.add(joint, rod(leg.at(y - 0.5), leg.at(y + 0.5), leg.radius), JOINT_STEEL, JOINT_FAR);
            }
            if let [Some(a), Some(b)] = legs {
                self.add(brace, rod(a.at(y), b.at(y), 0.16), STEEL, BRACE_FAR);
                let low = y - BAY;
                if low > 4.0 {
                    self.add(brace, rod(a.at(y), b.at(low), 0.12), STEEL, BRACE_FAR);
                    self.add(brace, rod(b.at(y), a.at(low), 0.12), STEEL, BRACE_FAR);
                }
            }
        }
        self.pillars.push(Pillar { top: f.pos, from, to: self.parts.len() });
    }

    fn add(&mut self, mesh: MeshId, at: Affine3A, tint: Rgb, far: f32) {
        self.parts.push(Part { mesh, at, a: tint, b: tint, far });
    }

    pub fn draw(&self, eye: Vec3, queue: &mut Queue) {
        for p in &self.pillars {
            let nearest = p.top.with_y(eye.y.min(p.top.y));
            if nearest.distance_squared(eye) < FAR * FAR {
                self.parts.get(p.from..p.to).unwrap_or_default().iter().for_each(|part| part.draw(eye, queue));
            }
        }
    }
}

fn rib(b: &mut Builder) {
    const STEPS: usize = 5;
    let (near, far) = (RADIUS + THICK - 0.02, RADIUS + THICK + 0.36);
    let at = |radius: f32, step: usize, z: f32| {
        let (sin, cos) = (1.05 * step as f32 / STEPS as f32).sin_cos();
        Vec3::new(radius * sin, RADIUS - radius * cos, z)
    };
    for i in 0..STEPS {
        b.flat_polygon(&[at(far, i, 0.2), at(far, i, -0.2), at(far, i + 1, -0.2), at(far, i + 1, 0.2)]);
        b.flat_polygon(&[at(far, i, 0.2), at(far, i + 1, 0.2), at(near, i + 1, 0.2), at(near, i, 0.2)]);
        b.flat_polygon(&[at(far, i, -0.2), at(near, i, -0.2), at(near, i + 1, -0.2), at(far, i + 1, -0.2)]);
    }
    b.flat_polygon(&[at(far, STEPS, 0.2), at(far, STEPS, -0.2), at(near, STEPS, -0.2), at(near, STEPS, 0.2)]);
}

fn rod(from: Vec3, to: Vec3, radius: f32) -> Affine3A {
    let along = to - from;
    let length = along.length();
    Affine3A::from_scale_rotation_translation(
        Vec3::new(radius, length, radius),
        Quat::from_rotation_arc(Vec3::Y, along / length.max(1e-3)),
        from,
    )
}

fn thick(height: f32) -> f32 {
    0.3 + height * 0.001
}

fn mast(f: &Frame) -> [Option<Leg>; 2] {
    let top = f.pos - f.up * (THICK + BEAM * 0.6);
    [Some(Leg { top, foot: top.with_y(FOOT), radius: thick(top.y) * 1.35 }), None]
}

fn pair(f: &Frame) -> [Option<Leg>; 2] {
    let level = f.right.with_y(0.0).normalize_or(Vec3::X);
    let out = f.flat * 0.5 + RADIUS * 0.3;
    let leg = |side: f32| {
        let top = f.pos - f.up * (THICK + BEAM * 0.6) + f.right * out * side;
        let spread = (top.y * 0.05).min(7.0);
        Some(Leg { top, foot: (top + level * spread * side).with_y(FOOT), radius: thick(top.y) })
    };
    [leg(-1.0), leg(1.0)]
}

// Its legs stand against the back of the beam, clear of the slide that goes up past them
fn a_frame(f: &Frame, lean: f32) -> [Option<Leg>; 2] {
    let out = -f.up.with_y(0.0).normalize_or(Vec3::X);
    let radius = thick(f.pos.y) * 1.6;
    let top = f.pos + out * (THICK + BEAM + radius) + Vec3::Y * BEAM;
    let leg = |by: f32| Some(Leg { top, foot: (top + out * (top.y * by).min(LEAN_MOST)).with_y(FOOT), radius });
    [leg(0.0), leg(lean)]
}

// What legs have to stay clear of, without the metres of a lane that are `spared`
fn blocks(course: &Course, spared: impl Fn(usize, f32) -> bool) -> Vec<Block> {
    let mut blocks: Vec<Block> = course.bounce.iter().map(|b| Block { pos: b.middle, half: bounce::RIM }).collect();
    for (n, lane) in course.lanes.iter().enumerate() {
        let frames = lane.frames.iter().enumerate().step_by(3).filter(|(s, _)| !spared(n, *s as f32));
        blocks.extend(frames.map(|(_, f)| f).map(|f| Block { pos: f.pos, half: f.half_width() }));
        if lane.jump {
            let flight = Flight::off(lane);
            blocks.extend((1..20).map(|i| Block { pos: flight.at(i as f32 * 3.0 / SPEED) - Vec3::Y, half: 4.0 }));
        }
    }
    blocks
}

#[cfg(test)]
mod tests {
    use super::super::generate::generate;
    use super::super::loops::Loop;
    use super::*;

    #[test]
    fn most_of_the_slide_is_held_up() {
        let mut meshes = Meshes::default();
        let library = Library::from_disk(&mut meshes);
        let mut pillars = Pillars::new(&mut meshes, &library);
        for level in 1..=40 {
            let course = generate(level);
            pillars.reset(&course);
            let wanted: f32 = course.lanes.iter().map(|l| l.len() / APART).sum();
            let held = |l: &Loop| pillars.pillars.iter().filter(|p| p.top.distance(l.middle) < l.high * 0.7).count();
            for l in &course.loops {
                println!("level {level}: {} frames, {:.0} m up", held(l), l.middle.y);
            }
            assert!(pillars.pillars.len() as f32 > wanted * 0.8, "level {level} has {} pillars of {wanted}", pillars.pillars.len());
        }
    }
}
