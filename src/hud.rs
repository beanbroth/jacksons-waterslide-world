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
    // Share of the stars this level's wings need, 0 to 1. Always 0 where a level has none and once they are used
    pub wings: f32,
    // Share of the flight on wings still left, 0 when not flying
    pub soar: f32,
    // How far into the stream the player is, 0 to 1
    pub wet: f32,
    // Take of the intro as a number, and where the top of Dash's head is on screen, 0 to 1 from the top left
    pub take: f32,
    pub head: [f32; 2],
}

pub const HUD_FLOATS: usize = size_of::<Hud>() / 4;
