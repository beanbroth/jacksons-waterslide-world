use glam::{Vec2, Vec3, Vec3Swizzles};

// The space a building fills: a turned box from its bottom to its top
#[derive(Clone, Copy, Debug)]
pub struct Footprint {
    pub middle: Vec2,
    // Which way its own x axis points on the plan
    pub along: Vec2,
    pub half: Vec2,
    pub low: f32,
    pub high: f32,
}

impl Footprint {
    fn own(&self, at: Vec2) -> Vec2 {
        let to = at - self.middle;
        Vec2::new(to.dot(self.along), to.dot(self.along.perp()))
    }

    // Whether a circle on the plan may touch it. Quick, for leaving out most of what is far off
    pub fn near(&self) -> impl Fn(Vec2, f32) -> bool {
        let (middle, reach) = (self.middle, self.half.length());
        move |at, radius| middle.distance_squared(at) < (reach + radius).powi(2)
    }

    // Level metres from a point to its walls, 0 inside
    pub fn distance(&self, at: Vec3) -> f32 {
        (self.own(at.xz()).abs() - self.half).max(Vec2::ZERO).length()
    }

    pub fn touches(&self, other: &Self) -> bool {
        if self.low >= other.high || other.low >= self.high {
            return false;
        }
        let gap = other.middle - self.middle;
        if gap.length() > self.half.length() + other.half.length() {
            return false;
        }
        [self.along, self.along.perp(), other.along, other.along.perp()].iter().all(|axis| {
            let reach = |f: &Self| f.half.x * f.along.dot(*axis).abs() + f.half.y * f.along.perp().dot(*axis).abs();
            gap.dot(*axis).abs() < reach(self) + reach(other)
        })
    }

    // Whether it stands between two points, give or take a metre
    pub fn veils(&self, eye: Vec3, seen: Vec3) -> bool {
        let (from, to) = (self.own(eye.xz()), self.own(seen.xz()));
        let (way, room) = (to - from, self.half + 1.0);
        let (mut enter, mut leave) = (0.0_f32, 1.0_f32);
        for i in 0..2 {
            if way[i].abs() < 1e-4 {
                if from[i].abs() > room[i] {
                    return false;
                }
                continue;
            }
            let (a, b) = ((-room[i] - from[i]) / way[i], (room[i] - from[i]) / way[i]);
            (enter, leave) = (enter.max(a.min(b)), leave.min(a.max(b)));
        }
        let (a, b) = (eye.lerp(seen, enter).y, eye.lerp(seen, leave).y);
        enter < leave && a.min(b) < self.high + 1.0 && a.max(b) > self.low - 1.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turned_boxes_know_what_they_touch() {
        let house = |x: f32, turn: f32| Footprint { middle: Vec2::new(x, 0.0), along: Vec2::from_angle(turn), half: Vec2::new(5.0, 3.0), low: 0.0, high: 20.0 };
        assert!(house(0.0, 0.0).touches(&house(9.0, 0.0)) && !house(0.0, 0.0).touches(&house(11.0, 0.0)));
        assert!(!house(0.0, 0.0).touches(&house(8.5, std::f32::consts::FRAC_PI_2)));
        assert_eq!(house(0.0, 0.0).distance(Vec3::new(8.0, 99.0, 0.0)), 3.0);
        assert!(house(0.0, 0.0).veils(Vec3::new(-20.0, 10.0, 0.0), Vec3::new(20.0, 10.0, 0.0)));
        assert!(!house(0.0, 0.0).veils(Vec3::new(-20.0, 30.0, 0.0), Vec3::new(20.0, 30.0, 0.0)));
    }
}
