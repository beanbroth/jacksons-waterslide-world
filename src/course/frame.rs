use glam::Vec3;

// Steepest the side walls get, as a share of their radius sideways: sin of about 70 degrees
const WALL: f32 = 0.94;

// One slice across the slide. `x` is metres right of the centre, along `right`.
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub pos: Vec3,
    pub tangent: Vec3,
    pub up: Vec3,
    pub right: Vec3,
    pub flat: f32,
    pub radius: f32,
    // Side by side troughs a wide floor is about to split into, and how far their dividers have risen, 0 to 1
    pub lanes: u8,
    pub ridge: f32,
}

impl Frame {
    pub fn half_width(&self) -> f32 {
        self.flat + self.radius * WALL
    }

    pub fn lane_width(&self) -> f32 {
        2.0 * self.half_width() / self.lanes.max(1) as f32
    }

    pub fn lane_center(&self, lane: usize) -> f32 {
        (lane as f32 + 0.5) * self.lane_width() - self.half_width()
    }

    fn trough(d: f32, radius: f32) -> (f32, f32) {
        if d <= 0.0 {
            return (0.0, 0.0);
        }
        let d = d.min(radius * WALL);
        let drop = (radius * radius - d * d).sqrt();
        (radius - drop, d / drop)
    }

    // Height above the floor and its slope at `x`
    pub fn profile(&self, x: f32) -> (f32, f32) {
        let x = x.clamp(-self.half_width(), self.half_width());
        let (height, slope) = Self::trough(x.abs() - self.flat, self.radius);
        let slope = slope * x.signum();
        if self.lanes < 2 || self.ridge <= 0.0 {
            return (height, slope);
        }
        let width = self.lane_width();
        let lane = (((x + self.half_width()) / width) as usize).min(self.lanes as usize - 1);
        let local = x - self.lane_center(lane);
        let flat = (width * 0.5 - self.radius * WALL).max(0.0);
        let (own, own_slope) = Self::trough(local.abs() - flat, self.radius);
        let k = self.ridge;
        (height + (own - height).max(0.0) * k, slope + (own_slope * local.signum() - slope) * if own > height { k } else { 0.0 })
    }

    pub fn point(&self, x: f32) -> Vec3 {
        let x = x.clamp(-self.half_width(), self.half_width());
        self.pos + self.right * x + self.up * self.profile(x).0
    }

    // Along the surface, towards +x
    pub fn across(&self, x: f32) -> Vec3 {
        (self.right + self.up * self.profile(x).1).normalize_or(self.right)
    }

    pub fn normal(&self, x: f32) -> Vec3 {
        (self.up - self.right * self.profile(x).1).normalize_or(self.up)
    }

    // Turned to the right on its own floor, in radians
    pub fn aside(self, angle: f32) -> Self {
        let (sin, cos) = angle.sin_cos();
        Self { tangent: self.tangent * cos + self.right * sin, right: self.right * cos - self.tangent * sin, ..self }
    }

    pub fn mix(&self, other: &Self, t: f32) -> Self {
        let tangent = self.tangent.lerp(other.tangent, t).normalize_or(self.tangent);
        let right = self.right.lerp(other.right, t).reject_from_normalized(tangent).normalize_or(self.right);
        Self {
            pos: self.pos.lerp(other.pos, t),
            tangent,
            up: right.cross(tangent),
            right,
            flat: self.flat + (other.flat - self.flat) * t,
            radius: self.radius + (other.radius - self.radius) * t,
            lanes: if t < 0.5 { self.lanes } else { other.lanes },
            ridge: self.ridge + (other.ridge - self.ridge) * t,
        }
    }
}
