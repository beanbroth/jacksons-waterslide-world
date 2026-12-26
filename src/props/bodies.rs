use crate::core::Rgb;
use crate::course::{Course, PropKind, Step};
use crate::render::MeshId;
use glam::{Quat, Vec3};

pub const MOST: usize = 120;
const LONGEST_STEP: f32 = 1.0 / 60.0;
pub const GRAVITY: f32 = 20.0;
const FASTEST: f32 = 60.0;
const FASTEST_SPIN: f32 = 25.0;
// How quickly the slide's surface turns a body to roll with it
const ROLL: f32 = 6.0;
// Deeper under the surface than this is not on it at all
const DEEP: f32 = 1.4;
const SHRINK: f32 = 0.35;

// How a kind of body moves
#[derive(Clone, Copy)]
pub struct Feel {
    pub radius: f32,
    pub mass: f32,
    // Share of its speed into the slide that it bounces back with
    pub bounce: f32,
    // Speed the slide's surface takes off it, a second
    pub grip: f32,
    pub drag: f32,
}

#[derive(Clone, Copy)]
pub struct Body {
    pub pos: Vec3,
    pub vel: Vec3,
    pub turn: Quat,
    pub spin: Vec3,
    pub feel: Feel,
    pub scale: f32,
    pub lane: usize,
    pub s: f32,
    // Seconds before it shrinks away
    pub left: f32,
    // Before it can be knocked again
    pub rest: f32,
    pub mesh: MeshId,
    pub tints: [Rgb; 2],
    // What it still is, or none for a broken piece
    pub whole: Option<PropKind>,
}

impl Body {
    pub fn radius(&self) -> f32 {
        self.feel.radius * self.scale
    }

    // Its size as it shrinks away
    pub fn size(&self) -> f32 {
        self.scale * (self.left / SHRINK).clamp(0.0, 1.0)
    }

    pub fn fading(&self) -> bool {
        self.left <= SHRINK
    }

    // Shrink away from now on, whatever time it had
    pub fn fade(&mut self) {
        self.left = self.left.min(SHRINK);
    }
}

// Everything loose: spheres that bounce down the slide and off each other
pub struct Bodies {
    pub live: Vec<Body>,
}

impl Bodies {
    pub fn new() -> Self {
        Self { live: Vec::with_capacity(MOST) }
    }

    // Past the cap the one with least time left makes way
    pub fn add(&mut self, body: Body) {
        if self.live.len() < MOST {
            self.live.push(body);
        } else if let Some(old) = self.live.iter_mut().min_by(|a, b| a.left.total_cmp(&b.left)) {
            *old = body;
        }
    }

    // `travel` moves one of them on by some seconds
    pub fn step(&mut self, dt: f32, travel: impl Fn(&mut Body, f32)) {
        let steps = (dt / LONGEST_STEP).ceil().max(1.0);
        let slice = dt / steps;
        for _ in 0..steps as usize {
            for body in &mut self.live {
                travel(body, slice);
            }
            self.knock();
        }
        self.live.retain_mut(|body| {
            body.left -= dt;
            body.rest -= dt;
            body.left > 0.0
        });
    }

    fn knock(&mut self) {
        for i in 1..self.live.len() {
            let (before, rest) = self.live.split_at_mut(i);
            let Some(a) = rest.first_mut() else { return };
            for b in before {
                let apart = a.pos - b.pos;
                let reach = a.radius() + b.radius();
                let far = apart.length_squared();
                if far >= reach * reach || far < 1e-6 {
                    continue;
                }
                let far = far.sqrt();
                let normal = apart / far;
                let share = b.feel.mass / (a.feel.mass + b.feel.mass);
                a.pos += normal * (reach - far) * share * 0.5;
                b.pos -= normal * (reach - far) * (1.0 - share) * 0.5;
                let closing = (a.vel - b.vel).dot(normal);
                if closing < 0.0 {
                    let push = normal * -closing * (1.0 + a.feel.bounce.min(b.feel.bounce));
                    a.vel += push * share;
                    b.vel -= push * (1.0 - share);
                    a.spin += normal.cross(push) * 0.3;
                    b.spin += normal.cross(push) * 0.3;
                }
            }
        }
    }
}

pub fn fall(body: &mut Body, dt: f32) {
    body.vel.y -= GRAVITY * dt;
    body.vel *= (-body.feel.drag * dt).exp();
    body.vel = body.vel.clamp_length_max(FASTEST);
    body.spin = body.spin.clamp_length_max(FASTEST_SPIN);
    body.pos += body.vel * dt;
    body.turn = (Quat::from_scaled_axis(body.spin * dt) * body.turn).normalize();
}

// Down the slide
pub fn travel(body: &mut Body, course: &Course, dt: f32) {
    fall(body, dt);
    let (spot, height) = course.over(body.lane, body.pos, body.s);
    let lane = &course.lanes[body.lane];
    body.s = spot.s;
    if spot.s >= lane.len() {
        match course.advance(spot, 0.01) {
            Step::On(next) => {
                body.lane = next.lane;
                body.s = next.s;
            }
            Step::Off { .. } => match lane.exits.first() {
                Some(exit) => {
                    body.lane = exit.lane;
                    body.s = 0.0;
                }
                None => body.s = lane.len(),
            },
        }
        return;
    }
    let f = lane.frame(spot.s);
    let radius = body.radius();
    if spot.s < 0.0 || spot.x.abs() > f.half_width() + radius * 0.5 || height > radius || height < -DEEP {
        return;
    }
    let normal = f.normal(spot.x);
    body.pos += normal * (radius - height);
    let into = body.vel.dot(normal);
    if into < 0.0 {
        // A soft touch rolls instead of jittering
        let back = if into < -1.2 { body.feel.bounce } else { 0.0 };
        body.vel -= normal * into * (1.0 + back);
    }
    body.vel *= (-body.feel.grip * dt).exp();
    let rolling = normal.cross(body.vel) / radius;
    body.spin += (rolling - body.spin) * (1.0 - (-ROLL * dt).exp());
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::Rng;
    use crate::core::color::WHITE;
    use crate::course::generate::generate;

    #[test]
    fn a_full_pool_stays_calm_at_any_frame_rate() {
        let course = generate(1);
        for dt in [1.0 / 144.0, 1.0 / 60.0, 1.0 / 20.0] {
            let mut rng = Rng::new(3);
            let mut bodies = Bodies::new();
            for i in 0..MOST + 30 {
                let f = course.lanes[0].frame(20.0 + (i % 12) as f32);
                bodies.add(Body {
                    pos: f.point(rng.signed() * 2.0) + f.up * rng.range(0.5, 2.5),
                    vel: f.tangent * rng.range(5.0, 40.0) + rng.ball() * 9.0,
                    turn: Quat::IDENTITY,
                    spin: rng.ball() * 20.0,
                    feel: Feel { radius: rng.range(0.2, 0.5), mass: 1.0, bounce: 0.7, grip: 0.3, drag: 0.05 },
                    scale: 1.0,
                    lane: 0,
                    s: 20.0,
                    left: 8.0,
                    rest: 0.0,
                    mesh: MeshId(0),
                    tints: [WHITE; 2],
                    whole: None,
                });
            }
            assert_eq!(bodies.live.len(), MOST);
            assert_eq!(bodies.live.capacity(), MOST);
            let mut on_slide = 0;
            for frame in 0..(6.0 / dt) as usize {
                bodies.step(dt, |b, dt| travel(b, &course, dt));
                for b in &bodies.live {
                    assert!(b.pos.is_finite() && b.turn.is_finite() && b.vel.length() <= FASTEST * 1.5);
                }
                if frame == (2.0 / dt) as usize {
                    on_slide = bodies.live.iter().filter(|b| course.over(b.lane, b.pos, b.s).1.abs() < 4.0).count();
                }
            }
            assert!(on_slide > MOST / 2, "only {on_slide} still on the slide at dt {dt}");
        }
    }
}
