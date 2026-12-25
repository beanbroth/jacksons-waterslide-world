use glam::{Affine3A, Quat, Vec3};

// Metres per stud. A character stands five studs tall
pub const STUD: f32 = 0.36;
// From the soles to the middle of the torso, where the root is, in metres
pub const STAND: f32 = 3.0 * STUD;

// The character faces +z with y up, so its right hand is on -x
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Part {
    Torso,
    Head,
    RightArm,
    LeftArm,
    RightLeg,
    LeftLeg,
    COUNT,
}

pub const PARTS: usize = Part::COUNT as usize;

// World transforms of the six parts. A part's own space is in studs, centred on the part
pub type Parts = [Affine3A; PARTS];

// Box sizes in studs
pub const SIZE: [Vec3; PARTS] = [
    Vec3::new(2.0, 2.0, 1.0),
    Vec3::new(1.2, 1.2, 1.2),
    Vec3::new(1.0, 2.0, 1.0),
    Vec3::new(1.0, 2.0, 1.0),
    Vec3::new(1.0, 2.0, 1.0),
    Vec3::new(1.0, 2.0, 1.0),
];

// Where a part hinges, in the torso's space, and its middle seen from that hinge
pub const HINGE: [(Vec3, Vec3); PARTS] = [
    (Vec3::ZERO, Vec3::ZERO),
    (Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, 0.6, 0.0)),
    (Vec3::new(-1.5, 0.5, 0.0), Vec3::new(0.0, -0.5, 0.0)),
    (Vec3::new(1.5, 0.5, 0.0), Vec3::new(0.0, -0.5, 0.0)),
    (Vec3::new(-0.5, -1.0, 0.0), Vec3::new(0.0, -1.0, 0.0)),
    (Vec3::new(0.5, -1.0, 0.0), Vec3::new(0.0, -1.0, 0.0)),
];

#[derive(Clone, Copy)]
pub struct Pose {
    // Moves the torso from the root, in studs
    pub shift: Vec3,
    pub joints: [Quat; PARTS],
}

impl Default for Pose {
    fn default() -> Self {
        Self { shift: Vec3::ZERO, joints: [Quat::IDENTITY; PARTS] }
    }
}

impl Pose {
    // `root` has no scale
    pub fn solve(&self, root: Affine3A) -> Parts {
        let torso = root * Affine3A::from_scale_rotation_translation(Vec3::splat(STUD), self.joints[0], self.shift * STUD);
        let mut parts = [torso; PARTS];
        for i in 1..PARTS {
            let (hinge, middle) = HINGE[i];
            parts[i] = torso * Affine3A::from_rotation_translation(self.joints[i], hinge) * Affine3A::from_translation(middle);
        }
        parts
    }
}
