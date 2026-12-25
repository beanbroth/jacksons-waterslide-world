use super::{Course, Stream};

const SHARE: f32 = 0.6;

// Runs the water down every lane
pub fn pour(course: &mut Course) {
    for lane in &mut course.lanes {
        lane.stream = lane.frames.iter().map(|f| Stream { x: 0.0, half: f.half_width() * SHARE }).collect();
    }
}
