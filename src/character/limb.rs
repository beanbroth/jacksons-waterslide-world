use super::rig::{HINGE, PARTS, SIZE};
use crate::core::{SpringVec3, Tune};
use glam::{Quat, Vec3};

// Hardest sudden change of speed a joint passes on, in metres a second, and the fastest a limb turns
const JOLT: f32 = 6.0;
const FASTEST: f32 = 28.0;
const TWIST_DRAG: f32 = 12.0;
const BOUNCE: f32 = 0.35;
const BOUNCE_FROM: f32 = 2.0;

// Radians a second a limb picks up for each metre a second its joint is jerked: a rod's middle over its inertia
const SWING: [f32; PARTS] = [0.0, 1.4, 2.1, 2.1, 2.0, 2.0];

// An axis of the part, one of the torso's and the least cosine allowed between them
type Limit = (Vec3, Vec3, f32);
pub const LIMITS: [&[Limit]; PARTS] = [
    &[],
    &[(Vec3::Y, Vec3::Y, 0.4), (Vec3::Z, Vec3::Z, 0.0)],
    &[(Vec3::NEG_Y, Vec3::NEG_X, -0.2)],
    &[(Vec3::NEG_Y, Vec3::X, -0.2)],
    &[(Vec3::NEG_Y, Vec3::NEG_X, -0.2), (Vec3::NEG_Y, Vec3::NEG_Y, -0.35)],
    &[(Vec3::NEG_Y, Vec3::X, -0.2), (Vec3::NEG_Y, Vec3::NEG_Y, -0.35)],
];

// The torso as the limbs feel it, in the world
#[derive(Clone, Copy)]
pub struct Trunk {
    pub turn: Quat,
    pub spin: Vec3,
}

// A stiff rod on a ball joint. It keeps its own spin in the world, so it lags and swings when the torso moves
#[derive(Clone, Copy, Default)]
pub struct Limb {
    // Against the torso
    pub turn: Quat,
    pub spin: Vec3,
    // Of its joint
    pub speed: Vec3,
}

// The turn that takes `from` to `to`, the short way round
fn between(from: Quat, to: Quat) -> Vec3 {
    let d = to * from.conjugate();
    let d = if d.w < 0.0 { -d } else { d };
    let sin = d.xyz().length();
    d.xyz() * if sin > 1e-4 { 2.0 * sin.atan2(d.w) / sin } else { 2.0 }
}

pub fn chase(turn: &mut Quat, spin: &mut Vec3, target: Quat, tune: Tune, dt: f32) {
    let mut away = SpringVec3 { value: between(target, *turn), speed: *spin };
    away.step(Vec3::ZERO, tune, dt);
    *turn = (Quat::from_scaled_axis(away.value) * target).normalize();
    *spin = away.speed;
}

// How far a part reaches down from the torso's middle, in studs, with `up` in the torso's space
pub fn reach(part: usize, turn: Quat, up: Vec3) -> f32 {
    let (hinge, middle) = HINGE[part];
    let along = turn.conjugate() * up;
    along.abs().dot(SIZE[part] * 0.5) - hinge.dot(up) - middle.dot(along)
}

impl Limb {
    pub fn at(turn: Quat, speed: Vec3) -> Self {
        Self { turn, spin: Vec3::ZERO, speed }
    }

    // `speed` is the joint's, `pull` gravity and wind in metres a second squared
    pub fn step(&mut self, part: usize, target: Quat, trunk: Trunk, speed: Vec3, pull: Vec3, tune: Tune, dt: f32) {
        let along = HINGE[part].1.normalize_or_zero();
        let jolt = (pull * dt - (speed - self.speed)).clamp_length_max(JOLT);
        self.speed = speed;
        self.spin += (trunk.turn * (self.turn * along)).cross(jolt) * SWING[part];

        let mut spin = trunk.turn.conjugate() * (self.spin - trunk.spin);
        let axis = self.turn * along;
        spin -= axis * axis.dot(spin) * (1.0 - 1.0 / (1.0 + TWIST_DRAG * dt));
        chase(&mut self.turn, &mut spin, target, tune, dt);
        self.limit(part, &mut spin);
        self.spin = (trunk.spin + trunk.turn * spin).clamp_length_max(FASTEST);
    }

    fn limit(&mut self, part: usize, spin: &mut Vec3) {
        for _ in 0..6 {
            let mut held = true;
            for &(own, to, least) in LIMITS[part] {
                let points = self.turn * own;
                let cos = points.dot(to);
                if cos >= least {
                    continue;
                }
                held = false;
                let back = points.cross(to).try_normalize().unwrap_or(Vec3::X);
                self.turn = (Quat::from_axis_angle(back, cos.max(-1.0).acos() - least.acos()) * self.turn).normalize();
                let into = spin.dot(back);
                if into < 0.0 {
                    *spin -= back * into * (1.0 + BOUNCE);
                }
            }
            if held {
                break;
            }
        }
    }

    // Swings up off a floor `height` studs below the torso's middle, as far as its joint lets it. `up` is in the
    // torso's space
    pub fn rest(&mut self, part: usize, height: f32, up: Vec3, trunk: Trunk) {
        let along = HINGE[part].1.normalize_or_zero();
        let mut spin = trunk.turn.conjugate() * (self.spin - trunk.spin);
        let mut touched = false;
        for _ in 0..4 {
            let deep = reach(part, self.turn, up) - height;
            let points = self.turn * along;
            let slope = -points.dot(up);
            // Past level it is the end behind the joint that digs in, and lifting only makes that worse
            if deep <= 0.0 || slope <= 0.0 {
                break;
            }
            let lever = points.cross(up);
            let Some(axis) = lever.try_normalize() else { break };
            let by = (deep / (lever.length() * 1.5).max(0.4)).min(slope.min(1.0).asin()).min(0.5);
            self.turn = (Quat::from_axis_angle(axis, by) * self.turn).normalize();
            let into = spin.dot(axis);
            if into < 0.0 {
                let bounce = if into < -BOUNCE_FROM { BOUNCE } else { 0.0 };
                spin -= axis * into * (1.0 + bounce);
            }
            touched = true;
        }
        if touched {
            self.limit(part, &mut spin);
            self.spin = trunk.spin + trunk.turn * spin;
        }
    }
}
