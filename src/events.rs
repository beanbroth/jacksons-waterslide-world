use glam::Vec3;

// Mirrored by EVENT in web/js/events.js
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Event {
    // a: 3, 2, 1
    Count,
    Go,
    // a: stars so far, b: combo
    Star,
    // a: strength 0 to 1
    Bump,
    // Close pass of another rider. a: streak
    Dodge,
    Boost,
    // Off a ramp. a: speed
    Fly,
    // Back on the slide. a: strength 0 to 1
    Land,
    // a: PropKind, b: strength 0 to 1
    Smash,
    // Paths coming up. a: how many
    Fork,
    // a: Flavor of the path taken
    Path,
    // a: new place in the race
    Place,
    // Into the pool. a: strength 0 to 1
    Splash,
    // a: place, b: stars, c: score
    Finish,
    // A character on the title or wardrobe stage was poked
    Poke,
    // Enough stars for the wings
    Wings,
    // The wings are out and the player flies
    Soar,
    // Shot up off the edge of the slide. a: speed
    Rim,
    // Bonked on a rock down the hole. a: strength 0 to 1
    Ouch,
    // Hit the ground at the bottom of the hole. a: strength 0 to 1
    Thud,
    // Every star of a row caught
    Row,
    // Coming up to a loop. a: how many of its row came before it
    Loop,
    // On a giant trampoline. a: 0 and 1 as the first and second landing, 2 thrown up, b: strength 0 to 1, c: 1 for another rider
    Bounce,
}

pub const EVENT_FLOATS: usize = 6;

// Flat floats the page reads straight from memory: kind, a, b, c, then where it happened on screen, 0 to 1
#[derive(Default)]
pub struct Events {
    pub floats: Vec<f32>,
    // World positions, projected once the frame's camera is known
    pub places: Vec<Vec3>,
}

impl Events {
    pub fn say(&mut self, event: Event, at: Vec3, a: f32, b: f32, c: f32) {
        self.floats.extend_from_slice(&[event as u32 as f32, a, b, c, 0.5, 0.5]);
        self.places.push(at);
    }

    pub fn clear(&mut self) {
        self.floats.clear();
        self.places.clear();
    }
}
