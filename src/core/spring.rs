use glam::Vec3;
use std::f32::consts::TAU;

#[derive(Clone, Copy)]
pub struct Tune {
    pub hz: f32,
    pub damping: f32,
}

impl Tune {
    pub const fn new(hz: f32, damping: f32) -> Self {
        Self { hz, damping }
    }

    // Closed form, so the damping ratio holds at any frame rate
    fn solve(self, dt: f32) -> [f32; 4] {
        let omega = TAU * self.hz;
        let zeta = self.damping.min(1.0);
        let decay = (-zeta * omega * dt).exp();
        let (cos, sin) = if zeta < 0.999 {
            let damped = omega * (1.0 - zeta * zeta).sqrt();
            ((damped * dt).cos(), (damped * dt).sin() / damped)
        } else {
            (1.0, dt)
        };
        [
            decay * (cos + zeta * omega * sin),
            decay * sin,
            -decay * omega * omega * sin,
            decay * (cos - zeta * omega * sin),
        ]
    }

    // How hard it pulls back for each unit it is off, so a steady push shifts it by the push over this
    pub fn stiffness(self) -> f32 {
        (TAU * self.hz).powi(2)
    }

    // The speed that makes a kick's first swing peak at `peak`
    pub fn kick(self, peak: f32) -> f32 {
        let omega = TAU * self.hz;
        let zeta = self.damping.min(1.0);
        let lift = if zeta < 0.999 { (zeta * zeta.acos() / (1.0 - zeta * zeta).sqrt()).exp() } else { std::f32::consts::E };
        peak * omega * lift
    }
}

#[derive(Clone, Copy, Default)]
pub struct Spring {
    pub value: f32,
    pub speed: f32,
}

impl Spring {
    pub const fn at(value: f32) -> Self {
        Self { value, speed: 0.0 }
    }

    pub fn step(&mut self, target: f32, tune: Tune, dt: f32) -> f32 {
        let [hold, carry, pull, keep] = tune.solve(dt);
        let offset = self.value - target;
        self.value = target + hold * offset + carry * self.speed;
        self.speed = pull * offset + keep * self.speed;
        self.value
    }

    pub fn kick(&mut self, peak: f32, tune: Tune) {
        self.speed += tune.kick(peak);
    }
}

#[derive(Clone, Copy, Default)]
pub struct SpringVec3 {
    pub value: Vec3,
    pub speed: Vec3,
}

impl SpringVec3 {
    pub const fn at(value: Vec3) -> Self {
        Self { value, speed: Vec3::ZERO }
    }

    pub fn step(&mut self, target: Vec3, tune: Tune, dt: f32) -> Vec3 {
        let [hold, carry, pull, keep] = tune.solve(dt);
        let offset = self.value - target;
        self.value = target + hold * offset + carry * self.speed;
        self.speed = pull * offset + keep * self.speed;
        self.value
    }

    pub fn kick(&mut self, peak: Vec3, tune: Tune) {
        self.speed += peak * tune.kick(1.0);
    }
}
