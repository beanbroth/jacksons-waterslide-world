use super::Lane;
use glam::Vec3;

pub const SPEED: f32 = 26.0;
pub const GRAVITY: f32 = 16.0;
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

// A rider's middle `time` seconds off a lip
#[derive(Clone, Copy)]
pub struct Flight {
    from: Vec3,
    speed: Vec3,
}

impl Flight {
    // Off the end of a lane, down its middle
    pub fn off(lane: &Lane) -> Self {
        let lip = lane.frame(f32::MAX);
        Self { from: lip.pos + lip.up * RIDE, speed: lip.tangent * SPEED }
    }

    pub fn at(&self, time: f32) -> Vec3 {
        self.from + self.speed * time - Vec3::Y * 0.5 * GRAVITY * time * time
    }

    pub fn time_to(&self, level_metres: f32) -> f32 {
        level_metres / self.speed.with_y(0.0).length()
    }

    // When it comes down through height `y`
    pub fn time_down_to(&self, y: f32) -> f32 {
        let up = self.speed.y;
        (up + (up * up + 2.0 * GRAVITY * (self.from.y - y)).max(0.0).sqrt()) / GRAVITY
    }
}
