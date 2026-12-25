// Read straight from memory by web/js/bridge.js, so the order there has to match
#[repr(C)]
#[derive(Default)]
pub struct Hud {
    // Phase as a number
    pub phase: f32,
    pub progress: f32,
    pub speed: f32,
    pub stars: f32,
    pub place: f32,
    pub racers: f32,
    pub airborne: f32,
    // Seconds since the race began
    pub time: f32,
    // Steering, -1 to 1
    pub steer: f32,
    // Of the course's length, in metres
    pub length: f32,
}

pub const HUD_FLOATS: usize = size_of::<Hud>() / 4;
