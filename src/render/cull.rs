use glam::{Mat4, Vec3, Vec4};

#[derive(Clone, Copy)]
pub struct Ball {
    pub center: Vec3,
    pub reach: f32,
}

impl Ball {
    pub fn round(points: impl Iterator<Item = Vec3> + Clone) -> Self {
        let (low, high) = points.clone().fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(l, h), p| (l.min(p), h.max(p)));
        if low.x > high.x {
            return Self { center: Vec3::ZERO, reach: 0.0 };
        }
        let center = (low + high) * 0.5;
        Self { center, reach: points.map(|p| p.distance(center)).fold(0.0, f32::max) }
    }
}

// What the camera can make out: the space inside its projection, less whatever is too small and far to matter
pub struct Sight {
    pub frustum: Frustum,
    pub eye: Vec3,
}

// Things that look smaller than this are left out. About two pixels of a small screen
const SPECK: f32 = 0.003;
// The same for things whose shadow is left out
const SHADE_SPECK: f32 = 0.02;

impl Sight {
    // How big a thing looks, as a share of its distance
    pub fn size(&self, ball: Ball) -> f32 {
        ball.reach / ball.center.distance(self.eye).max(0.01)
    }

    pub fn sees(&self, ball: Ball) -> bool {
        self.size(ball) > SPECK && self.frustum.sees(ball)
    }

    // Whether the shadow it throws, up to three times as far as it is big, may be in view
    pub fn shaded(&self, ball: Ball) -> bool {
        self.size(ball) > SHADE_SPECK && self.frustum.sees(Ball { reach: ball.reach * 3.0 + 1.0, ..ball })
    }
}

// The space inside a projection: planes facing in, each with a unit normal
pub struct Frustum([Vec4; 6]);

impl Frustum {
    pub fn of(matrix: &Mat4) -> Self {
        let [x, y, z, w] = [0, 1, 2, 3].map(|i| matrix.row(i));
        Self([w + x, w - x, w + y, w - y, w + z, w - z].map(|p| p / p.truncate().length().max(1e-6)))
    }

    pub fn sees(&self, ball: Ball) -> bool {
        self.0.iter().all(|plane| plane.dot(ball.center.extend(1.0)) > -ball.reach)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sees_only_what_is_in_view() {
        let view = Mat4::perspective_rh_gl(1.0, 1.5, 0.2, 900.0) * Mat4::look_at_rh(Vec3::new(0.0, 5.0, 0.0), Vec3::new(0.0, 5.0, -1.0), Vec3::Y);
        let frustum = Frustum::of(&view);
        let ball = |x: f32, y: f32, z: f32, reach: f32| Ball { center: Vec3::new(x, y, z), reach };
        assert!(frustum.sees(ball(0.0, 5.0, -50.0, 0.1)));
        assert!(!frustum.sees(ball(0.0, 5.0, 10.0, 1.0)));
        assert!(frustum.sees(ball(0.0, 5.0, 10.0, 11.0)));
        assert!(!frustum.sees(ball(100.0, 5.0, -50.0, 1.0)));
        assert!(!frustum.sees(ball(0.0, 5.0, -1000.0, 50.0)));
        let sight = Sight { frustum, eye: Vec3::new(0.0, 5.0, 0.0) };
        assert!(sight.sees(ball(0.0, 5.0, -100.0, 0.5)) && !sight.sees(ball(0.0, 5.0, -500.0, 0.5)));
    }
}
