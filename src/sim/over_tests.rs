use super::bounce::clock;
use super::bounce_tests::{bouncy, coming};
use super::{Camera, Input};
use crate::fx::{Fx, Shake};
use glam::Vec3;

// The whole way over every trampoline: smooth, clear of the slide, and with the rider in view
#[test]
fn the_camera_swings_over_clear_of_the_slide() {
    let (mut fastest, mut furthest, mut widest) = (0.0_f32, 0.0_f32, [0.0_f32; 2]);
    for (course, bounce) in bouncy() {
        for (aspect, axis) in [(0.46, 0.0), (0.46, 1.0), (1.0, 0.0), (1.78, 0.0), (1.78, -1.0)] {
            for (calm, speed) in [(false, 26.0), (true, 26.0), (false, 52.0), (false, 17.0)] {
                let (mut rider, mut fx, mut camera) = (coming(&course, &bounce, 0.0, speed), Fx::default(), Camera::default());
                camera.cut(&rider);
                let mut shake = Shake::default();
                shake.off = calm;
                let (mut eye, mut turned): (Option<Vec3>, Option<Vec3>) = (None, None);
                while rider.spot.lane == bounce.lane || rider.spot.s < 60.0 {
                    let dt = crate::game::SUBSTEP;
                    rider.step(&course, Input { axis, drag: 0.0 }, dt, &mut fx);
                    let view = camera.follow(&course, &rider, aspect, 0.0, &shake, dt);
                    let what = format!("level {} at {aspect} calm {calm} from {speed} m/s, {:?} {:.0} {:.2?} s", course.level, rider.mode, rider.spot.s, clock(&course, &rider));
                    let look = (view.target - view.eye).normalize();
                    // The swoop from the rider's face at the start is not part of it
                    let started = clock(&course, &rider).is_some();
                    if let (Some(eye), Some(turned), true) = (eye, turned, started) {
                        fastest = fastest.max(view.eye.distance(eye) / dt);
                        assert!(view.eye.distance(eye) < 80.0 * dt, "{what}: the eye goes {:.0} m/s", view.eye.distance(eye) / dt);
                        assert!(look.angle_between(turned) < 3.4 * dt, "{what}: the view turns {:.1} a second", look.angle_between(turned) / dt);
                    }
                    (eye, turned) = (Some(view.eye), Some(look));
                    if !started {
                        continue;
                    }
                    let to = rider.pos - view.eye;
                    let (up, tall) = (view.up.reject_from_normalized(look).normalize(), (view.fov * 0.5).tan());
                    let (x, y) = (to.dot(look.cross(up)) / to.dot(look) / tall / aspect, to.dot(up) / to.dot(look) / tall);
                    assert!(to.dot(look) > 0.0 && x.abs() < 0.9 && y.abs() < 0.9, "{what}: out of view at {x:.2} {y:.2}");
                    widest = [widest[0].max(x.abs()), widest[1].max(y.abs())];
                    furthest = furthest.max(to.length());
                    assert!(to.length() < 52.0, "{what}: {:.0} m away", to.length());
                    for (n, f) in course.lanes.iter().enumerate().flat_map(|(n, l)| l.frames.iter().map(move |f| (n, f))) {
                        let off = view.eye - f.pos;
                        let x = off.dot(f.right);
                        if off.dot(f.tangent).abs() < 0.6 && x.abs() < f.half_width() + 0.8 {
                            let height = off.dot(f.up) - f.profile(x).0;
                            assert!(!(-2.0..1.0).contains(&height), "{what}: {height:.1} m over lane {n}");
                        }
                    }
                }
            }
        }
    }
    println!("up to {fastest:.0} m/s, {furthest:.0} m away and {widest:.2?} of the way to the edges");
}
