use super::Lane;
use glam::Vec3;

pub const SPEED: f32 = 26.0;
pub const GRAVITY: f32 = 16.0;
// Metres a second that a ramp throws riders up beyond its slope, and the least they rise
pub const POP: f32 = 2.5;
pub const LEAST_RISE: f32 = 6.0;
// Metres into the next lane that a rider who left the lip at `SPEED` comes down
pub const TOUCHDOWN: f32 = 10.0;
// Height of a rider's middle over the slide
const RIDE: f32 = 0.45;

// How far below the lip the next lane has to start, `gap` level metres on, to catch a rider at `TOUCHDOWN`
pub fn drop(lip: f32, gap: f32, landing: f32) -> f32 {
    let along = gap + TOUCHDOWN * landing.cos() + RIDE * (lip.sin() - landing.sin());
    let time = along / (SPEED * lip.cos());
    let height = SPEED * lip.sin() * time - 0.5 * GRAVITY * time * time + RIDE * lip.cos();
    RIDE * landing.cos() + TOUCHDOWN * landing.sin() - height
}

// Where a curve is that leaves `from` along `out` and comes in to `to` along `into`, `k` from 0 to 1 of the way
pub fn glide(from: Vec3, out: Vec3, to: Vec3, into: Vec3, k: f32) -> Vec3 {
    let (k2, k3) = (k * k, k * k * k);
    from * (2.0 * k3 - 3.0 * k2 + 1.0) + out * (k3 - 2.0 * k2 + k) + to * (3.0 * k2 - 2.0 * k3) + into * (k3 - k2)
}

#[derive(Clone, Copy)]
pub struct Flight {
    from: Vec3,
    speed: Vec3,
}

impl Flight {
    pub fn off(lane: &Lane) -> Self {
        let lip = lane.frame(f32::MAX);
        Self { from: lip.pos + lip.up * RIDE, speed: lip.tangent * SPEED }
    }

    // The last one, that no landing has a say in
    pub fn thrown(self) -> Self {
        Self { speed: self.speed.with_y((self.speed.y + POP).max(LEAST_RISE)), ..self }
    }

    pub fn at(&self, time: f32) -> Vec3 {
        self.from + self.speed * time - Vec3::Y * 0.5 * GRAVITY * time * time
    }

    pub fn time_down_to(&self, y: f32) -> f32 {
        let up = self.speed.y;
        (up + (up * up + 2.0 * GRAVITY * (self.from.y - y)).max(0.0).sqrt()) / GRAVITY
    }
}
