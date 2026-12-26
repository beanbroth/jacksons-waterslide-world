use crate::character::{Act, LANDED};
use crate::core::{Spring, SpringVec3, Tune, mix, ramp};
use crate::course::{Course, Lane, Spot};
use crate::fx::Shake;
use crate::render::View;
use crate::sim::{Mode, Rider, aim};
use glam::Vec3;

// Mirrored by TAKE in web/js/bridge.js
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Take {
    // Dash waves on the stage
    Hello,
    Bend,
    Jump,
    Smash,
    Stars,
    Wings,
    // Dash is back on the stage and points at the start button
    Ready,
}

// The level the scenes come from
pub const SHOW: u32 = 1;
const HELLO_SECONDS: f32 = 10.6;
const READY_SECONDS: f32 = 7.0;
const POINT_SECONDS: f32 = 4.6;
// Metres of slide the sharpest bend is measured over
const BEND: f32 = 24.0;
// How far along the slide stars are counted as one line
const LINE: f32 = 40.0;
// Clear of the start's arch and of a lane's joins
const CLEAR: f32 = 40.0;
// The most metres a scene goes on for
const SCENE: f32 = 130.0;

const FOLLOW: Tune = Tune::new(2.2, 1.0);
const SWING: Tune = Tune::new(2.6, 1.0);
const PUNCH: Tune = Tune::new(1.6, 0.8);
// Tall screens see less to each side, so the camera stands back
const NARROW: f32 = 1.4;
const FOV: f32 = 0.95;
// Share of the way to the rim the camera may go
const INSIDE: f32 = 0.7;

// Where the camera is from the rider over a scene: metres along the slide, across it to the right and up from it, each from
// its first value to its second
struct Move {
    seconds: f32,
    along: [f32; 2],
    across: [f32; 2],
    high: [f32; 2],
}

const fn film(seconds: f32, along: [f32; 2], across: [f32; 2], high: [f32; 2]) -> Move {
    Move { seconds, along, across, high }
}

fn movement(take: Take) -> Move {
    match take {
        Take::Bend => film(2.2, [6.5, 5.0], [1.2, -1.6], [2.2, 3.0]),
        Take::Jump => film(2.6, [-7.0, -3.5], [1.5, 5.0], [3.2, 3.8]),
        Take::Smash => film(2.0, [-5.0, -6.5], [1.6, -0.6], [2.0, 3.0]),
        Take::Stars => film(2.2, [-4.5, -7.0], [-1.8, 0.8], [2.4, 3.2]),
        Take::Wings => film(2.6, [-7.0, -4.0], [2.0, -4.5], [1.6, 2.6]),
        Take::Hello => film(HELLO_SECONDS, [0.0; 2], [0.0; 2], [0.0; 2]),
        Take::Ready => film(READY_SECONDS, [0.0; 2], [0.0; 2], [0.0; 2]),
    }
}

// What Dash shows on the loading screen, scene after scene and round again
pub struct Intro {
    pub take: Take,
    // Where each scene starts on the slide
    cuts: Vec<(Take, Spot)>,
    next: usize,
    t: f32,
    anchor: SpringVec3,
    offset: SpringVec3,
    fresh: bool,
    zoom: Spring,
    last: Vec3,
}

impl Default for Intro {
    fn default() -> Self {
        Self {
            take: Take::Hello,
            cuts: Vec::new(),
            next: 0,
            t: 0.0,
            anchor: SpringVec3::default(),
            offset: SpringVec3::default(),
            fresh: true,
            zoom: Spring::default(),
            last: Vec3::ZERO,
        }
    }
}

impl Intro {
    pub fn new(course: &Course) -> Self {
        let scenes = [
            (Take::Bend, bend(course)),
            (Take::Jump, jump(course)),
            (Take::Smash, smash(course)),
            (Take::Stars, stars(course)),
            (Take::Wings, wings(course)),
        ];
        Self { cuts: scenes.into_iter().filter_map(|(take, spot)| Some((take, spot?))).collect(), ..Self::default() }
    }

    // Whether Dash is on the stage rather than on the slide
    pub fn staged(&self) -> bool {
        matches!(self.take, Take::Hello | Take::Ready)
    }

    pub fn act(&self) -> Act {
        match self.take {
            Take::Hello => Act::Welcome,
            _ if self.t > POINT_SECONDS => Act::Hail,
            _ => Act::Point,
        }
    }

    // Starts `at` seconds into the greeting, where the page's own Dash is
    pub fn join(&mut self, at: f32) {
        self.t = at;
    }

    // Whether Dash came down from the big jump in the last `dt` seconds
    pub fn landed(&self, dt: f32) -> bool {
        self.take == Take::Hello && (LANDED..LANDED + dt).contains(&self.t)
    }

    // Metres across the slide to keep to, when the scene needs a straight line
    pub fn hold(&self) -> Option<f32> {
        self.cuts.iter().find(|c| c.0 == self.take && self.take == Take::Smash).map(|c| c.1.x)
    }

    // How far ahead the rivals are, clear of the camera and of what the rider is about to knock over
    pub fn lead(&self) -> f32 {
        match self.take {
            Take::Smash | Take::Stars => -14.0,
            Take::Bend => -6.0,
            Take::Jump => 5.0,
            Take::Wings => 12.0,
            _ => 0.0,
        }
    }

    // Moves on once the scene is over. Returns where the next one starts if it is on the slide
    pub fn step(&mut self, dt: f32) -> Option<Spot> {
        self.t += dt;
        if self.t < movement(self.take).seconds {
            return None;
        }
        self.t = 0.0;
        if let Some(&(take, spot)) = self.cuts.get(self.next) {
            self.next += 1;
            self.take = take;
            return Some(spot);
        }
        self.next = 0;
        self.take = Take::Ready;
        None
    }

    // Straight to the rider, with nothing carried over from the last scene
    pub fn cut(&mut self, rider: &Rider) {
        self.anchor = SpringVec3::at(rider.pos);
        self.fresh = true;
        self.zoom = Spring::at(-0.12);
        self.last = rider.pos;
    }

    pub fn film(&mut self, course: &Course, rider: &Rider, aspect: f32, time: f32, shake: &Shake, dt: f32) -> View {
        let Move { seconds, along, across, high } = movement(self.take);
        let u = ramp(0.0, 1.0, self.t / seconds);
        let far = if aspect < 1.0 { NARROW } else { 1.0 };
        let [along, across, high] = [along, across, high].map(|[from, to]| mix(from, to, u) * far);
        let eye = if rider.mode == Mode::Slide {
            // Goes by the slide itself, so that it never ends up under it
            let lane = &course.lanes[rider.spot.lane];
            let f = lane.frame((rider.spot.s + along).clamp(0.0, lane.len()));
            let x = across.clamp(-f.half_width() * INSIDE, f.half_width() * INSIDE);
            f.point(x) + Vec3::Y * high
        } else {
            let ahead = rider.vel.with_y(0.0).normalize_or(Vec3::NEG_Z);
            rider.pos + ahead * along + ahead.cross(Vec3::Y) * across + Vec3::Y * high
        };
        if self.fresh {
            self.fresh = false;
            self.offset = SpringVec3::at(eye - rider.pos);
        }
        self.anchor.value += rider.pos - self.last;
        self.last = rider.pos;
        self.anchor.step(rider.pos, FOLLOW, dt);
        self.offset.step(eye - rider.pos, SWING, dt);
        let zoom = self.zoom.step(0.0, PUNCH, dt);
        aim(self.anchor.value + self.offset.value, self.anchor.value + Vec3::Y * 0.5, FOV + zoom, rider.pos, time, shake)
    }
}

// Whether a scene that starts here is over before a loop, where the camera would need a way of its own
fn upright(course: &Course, lane: usize, s: f32) -> bool {
    !course.loops.iter().any(|l| l.lane == lane && s < l.to() && s + SCENE > l.from)
}

// Into the slide's sharpest bend
fn bend(course: &Course) -> Option<Spot> {
    let lanes = course.lanes.iter().enumerate().filter(|(_, l)| l.len() > CLEAR * 2.0 + BEND);
    let sharp = lanes.flat_map(|(lane, l)| {
        let steps = ((l.len() - CLEAR * 2.0 - BEND) / 4.0) as usize;
        let starts = (0..steps).map(|i| CLEAR + i as f32 * 4.0).filter(move |s| upright(course, lane, s - 10.0));
        starts.map(move |s| {
            (l.frame(s).tangent.dot(l.frame(s + BEND).tangent), Spot { lane, s: s - 10.0, x: l.stream(s - 10.0).x })
        })
    });
    sharp.min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, spot)| spot)
}

// Off the first big ramp
fn jump(course: &Course) -> Option<Spot> {
    let (lane, l) = course.lanes.iter().enumerate().find(|(_, l)| l.jump && l.len() > CLEAR)?;
    Some(Spot { lane, s: l.len() - 16.0, x: 0.0 })
}

// Straight at the biggest heap of things to knock over
fn smash(course: &Course) -> Option<Spot> {
    let near = |a: Spot, b: Spot| a.lane == b.lane && (a.s - b.s).abs() < 4.0 && (a.x - b.x).abs() < 2.0;
    let heap = |spot: Spot| course.props.iter().filter(|p| near(p.spot, spot)).count();
    let best = course.props.iter().filter(|p| p.spot.s > CLEAR && upright(course, p.spot.lane, p.spot.s - 18.0)).max_by_key(|p| heap(p.spot))?;
    Some(Spot { s: best.spot.s - 18.0, ..best.spot })
}

// Along the longest line of stars
fn stars(course: &Course) -> Option<Spot> {
    let line = |from: Spot| course.stars.iter().filter(|s| s.spot.lane == from.lane && (0.0..LINE).contains(&(s.spot.s - from.s))).count();
    let first = course.stars.iter().filter(|s| s.spot.s > CLEAR && upright(course, s.spot.lane, s.spot.s - 14.0)).max_by_key(|s| line(s.spot))?;
    Some(Spot { s: first.spot.s - 14.0, ..first.spot })
}

// Up from the middle of the longest lane, with room to fly on
fn wings(course: &Course) -> Option<Spot> {
    let at = |l: &Lane| l.len() * 0.4;
    let open = course.lanes.iter().enumerate().filter(|(lane, l)| upright(course, *lane, at(l)));
    let (lane, l) = open.max_by(|a, b| a.1.len().total_cmp(&b.1.len()))?;
    Some(Spot { lane, s: at(l), x: 0.0 })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{Game, Phase};
    use crate::render::{Library, Meshes, Queue};

    #[test]
    fn dash_goes_round_the_scenes_and_leaves_no_trace() {
        let mut meshes = Meshes::default();
        let library = Library::from_disk(&mut meshes);
        let mut game = Game::new(&mut meshes, library);
        let mut queue = Queue::new(meshes.0.len());
        game.intro();
        let mut seen = Vec::new();
        for _ in 0..60 * 50 {
            let view = game.step(1.0 / 60.0, 1.6);
            game.draw(&view, &mut queue);
            queue.clear();
            assert!(view.eye.is_finite() && view.target.is_finite());
            assert!(game.phase != Phase::Pool && game.phase != Phase::Done);
            assert!(game.fx.events.floats.is_empty());
            if seen.last() != Some(&game.hud.take) {
                seen.push(game.hud.take);
            }
        }
        let round = [Take::Bend, Take::Jump, Take::Smash, Take::Stars, Take::Wings, Take::Ready].map(|t| t as u32 as f32);
        assert_eq!(seen[..7], [&[Take::Hello as u32 as f32], &round[..]].concat());
        assert_eq!(seen[7..13], round);
        game.start(2);
        assert!(game.phase == Phase::Count && game.hud.time == 0.0);
        game.step(1.0 / 60.0, 1.6);
        assert!(game.hud.stars == 0.0 && game.hud.progress < 0.05);
    }
}
