use super::bustle::Bustle;
use super::keepout::Keepout;
use super::lagoon::Lagoon;
use super::models::{Kind, shape};
use super::thing::Thing;
use super::piece::Piece;
use super::places::{Plot, furnish};
use super::{LandMap, Theme, World};
use crate::character::Wardrobe;
use crate::course::{Course, Frame, generate::generate, hole::DEPTH};
use crate::render::{Instance, HillMesh, Library, MeshData, Meshes, Queue, View};
use glam::{Vec3, Vec3Swizzles, Vec4};
use std::f32::consts::TAU;

const BESIDE: f32 = 2.5;
const ABOVE: f32 = 12.0;
const UNDER: f32 = 3.0;
const FLIGHT_ROOM: f32 = 4.0;
// On average down a level, and in its fullest view
const TRIANGLES: usize = 40_000;
const MOST_TRIANGLES: usize = 60_000;
const MODELS: usize = 35;
const MOST_MODELS: usize = 45;

fn park(course: &Course, theme: &Theme) -> (Vec<Thing>, Vec<Piece>) {
    let mut meshes = Meshes::default();
    let (wardrobe, library) = (Wardrobe::new(&mut meshes), Library::from_disk(&mut meshes));
    let keepout = Keepout::new(course);
    let (mut things, mut pieces) = (Vec::new(), Vec::new());
    Lagoon::default().build(course, theme, &wardrobe, &library, &keepout, &mut things, &mut pieces);
    let (mut land, mut hills) = (LandMap::default(), HillMesh::default());
    land.build(course);
    furnish(&mut Plot { course, theme, keepout: &keepout, library: &library, land: &mut land, pieces: &mut pieces, hills: &mut hills, bustle: &mut Bustle::default() });
    (things, pieces)
}

#[test]
fn nothing_stands_in_the_slide() {
    for level in 1..=12 {
        let course = generate(level);
        let (things, pieces) = park(&course, &Theme::of(level));
        assert!(things.len() + pieces.len() > 100, "level {level} has only {} things", things.len() + pieces.len());
        for thing in &things {
            let body = shape(thing.kind);
            let (radius, low) = (body.radius * thing.scale, thing.pos.y + body.low * thing.scale);
            for f in course.lanes.iter().flat_map(|l| &l.frames) {
                let far = f.pos.xz().distance(thing.pos.xz()) - radius - f.half_width();
                assert!(far > BESIDE || low > f.pos.y + ABOVE, "level {level}: {:?} at {} is {far} m from the slide", thing.kind, thing.pos);
            }
        }
        for piece in &pieces {
            let print = piece.footprint();
            for f in course.lanes.iter().flat_map(|l| &l.frames) {
                let far = print.distance(f.pos) - f.half_width();
                let clear = far > BESIDE || print.low > f.pos.y + ABOVE || print.high < f.pos.y - UNDER;
                assert!(clear, "level {level}: a piece at {} is {far} m from the slide", piece.pos);
            }
        }
    }
}

#[test]
fn nothing_hangs_in_a_flight() {
    for level in 1..=12 {
        let course = generate(level);
        let things = park(&course, &Theme::of(level)).0;
        for lane in course.lanes.iter().filter(|l| l.jump) {
            let lip = lane.frame(f32::MAX);
            let floor = lane.exits.first().map_or(course.pool.y, |e| course.lanes[e.lane].frames[0].pos.y);
            for speed in [20.0, 26.0, 32.0] {
                let mut pos = lip.pos;
                let mut velocity = lip.tangent * speed;
                while pos.y > floor || velocity.y > 0.0 {
                    velocity.y -= 16.0 * 0.05;
                    pos += velocity * 0.05;
                    for thing in &things {
                        let body = shape(thing.kind);
                        let (low, high) = (thing.pos.y + body.low * thing.scale, thing.pos.y + body.high * thing.scale);
                        let out = pos.xz().distance(thing.pos.xz()) - body.radius * thing.scale;
                        let over = (low - pos.y).max(pos.y - high);
                        assert!(out.max(over) > FLIGHT_ROOM, "level {level}: {:?} at {} is in a flight at {pos}", thing.kind, thing.pos);
                    }
                }
            }
        }
    }
}

// Triangles and models that reach a wide screen, culled as the renderer does it
fn drawn(queue: &Queue, meshes: &Meshes, view: &View) -> Vec<(usize, usize, usize)> {
    let matrix = view.matrix(16.0 / 9.0);
    let planes = [0, 1].map(|i| [matrix.row(3) + matrix.row(i), matrix.row(3) - matrix.row(i)]);
    let bounds = |m: &MeshData| {
        let points = || m.verts.iter().map(|v| Vec3::from(v.pos));
        let center = points().fold(Vec3::INFINITY, Vec3::min).midpoint(points().fold(Vec3::NEG_INFINITY, Vec3::max));
        (center, points().map(|p| p.distance(center)).fold(0.0, f32::max))
    };
    let mut out = Vec::new();
    for (id, (bucket, mesh)) in queue.buckets.iter().zip(&meshes.0).enumerate() {
        if bucket.is_empty() {
            continue;
        }
        let (center, reach) = bounds(mesh);
        let seen = |i: &&Instance| {
            let [x, y, z] = i.rows.map(Vec4::from);
            let at = Vec3::new(x.dot(center.extend(1.0)), y.dot(center.extend(1.0)), z.dot(center.extend(1.0)));
            let reach = reach * x.truncate().length().max(y.truncate().length()).max(z.truncate().length());
            planes.iter().flatten().all(|p| p.dot(at.extend(1.0)) > -reach * p.truncate().length())
        };
        let count = bucket.iter().filter(seen).count();
        if count > 0 {
            out.push((id, count, mesh.indices.len() / 3));
        }
    }
    out
}

fn riding(f: &Frame) -> View {
    look(f.pos - f.tangent * 6.5 + Vec3::Y * 3.4, f.pos + f.tangent * 6.0)
}

fn look(eye: Vec3, target: Vec3) -> View {
    View { eye, target, up: Vec3::Y, fov: 1.1, focus: target, time: 0.0 }
}

// Down every lane, then round someone floating in the pool. The crowd counts too
#[test]
fn the_view_stays_in_budget() {
    let mut meshes = Meshes::default();
    let (wardrobe, library) = (Wardrobe::new(&mut meshes), Library::from_disk(&mut meshes));
    let mut world = World::new(&mut meshes, &library);
    let mut queue = Queue::new(meshes.0.len());
    for level in 1..=12 {
        let course = generate(level);
        world.build(&course, &Theme::of(level), &wardrobe, &library);
        let ride = course.lanes.iter().flat_map(|l| l.frames.iter().step_by(20)).map(riding);
        let swim = (0..48).map(|i| {
            let (turn, spot) = (i as f32 * TAU / 16.0, course.pool + Vec3::X * (i / 16) as f32 * 5.0);
            look(spot + Vec3::new(turn.sin() * 6.0, 3.0, turn.cos() * 6.0), spot)
        });
        let (mut views, mut sums, mut most) = (0, (0, 0), (0, 0));
        for view in ride.chain(swim) {
            queue.clear();
            world.draw(&view, &wardrobe, &mut queue);
            let models = drawn(&queue, &meshes, &view);
            let triangles: usize = models.iter().map(|(_, count, size)| count * size).sum();
            assert!(triangles < MOST_TRIANGLES && models.len() <= MOST_MODELS, "level {level} from {}: {triangles} triangles in {} models", view.eye, models.len());
            (views, sums) = (views + 1, (sums.0 + triangles, sums.1 + models.len()));
            most = (most.0.max(triangles), most.1.max(models.len()));
        }
        let mean = (sums.0 / views, sums.1 / views);
        println!("level {level}: {} triangles in {} models, at most {} in {}", mean.0, mean.1, most.0, most.1);
        assert!(mean.0 < TRIANGLES && mean.1 <= MODELS, "level {level} has {} triangles in {} models on average", mean.0, mean.1);
    }
}

// A world without its landmarks is only half itself
#[test]
fn landmarks_find_a_place() {
    let mut meshes = Meshes::default();
    let library = Library::from_disk(&mut meshes);
    let sights: [(u32, &[&str]); 3] = [
        (2, &["xmas_tree", "rink", "statue", "train", "sleigh", "skater"]),
        (3, &["wonder_wheel", "cyclone", "parachute_jump", "carousel"]),
        (5, &["belvedere", "carousel", "bow_bridge", "bear", "fountain"]),
    ];
    for (level, names) in sights.into_iter().flat_map(|(first, names)| (0..4).map(move |i| (first + i * 5, names))) {
        let (_, pieces) = park(&generate(level), &Theme::of(level));
        for name in names {
            assert!(pieces.iter().any(|p| p.model.high == library.get(name).high), "level {level} has no {name}");
        }
    }
}

// All the way down the middle looking at the floor, and round the cave at the restaurant. The staff counts too
#[test]
fn the_hole_stays_in_budget() {
    let mut meshes = Meshes::default();
    let (wardrobe, library) = (Wardrobe::new(&mut meshes), Library::from_disk(&mut meshes));
    let mut world = World::new(&mut meshes, &library);
    let mut queue = Queue::new(meshes.0.len());
    for level in [2, 4, 6, 8, 10] {
        let course = generate(level);
        let hole = course.hole.as_ref().expect("even levels end in a hole");
        world.build(&course, &Theme::of(level), &wardrobe, &library);
        let down = (0..12).map(|i| Vec3::new(0.0, 6.0 - 7.0 * i as f32, 3.0)).map(|at| look(hole.world(at), hole.world(at - Vec3::Y * 9.0 + Vec3::NEG_Z * 3.8)));
        let cave = [-1.4, 0.0, 1.4].map(|x| look(hole.world(Vec3::new(x, 3.0 - DEPTH, 12.8)), hole.world(Vec3::new(0.0, 3.0 - DEPTH, -5.0))));
        let mut most = (0, 0);
        for view in down.chain(cave) {
            queue.clear();
            world.draw(&view, &wardrobe, &mut queue);
            let models = drawn(&queue, &meshes, &view);
            let triangles: usize = models.iter().map(|(_, count, size)| count * size).sum();
            most = (most.0.max(triangles), most.1.max(models.len()));
        }
        println!("level {level}: the hole is at most {} triangles in {} models", most.0, most.1);
        assert!(most.0 < MOST_TRIANGLES && most.1 <= MOST_MODELS, "level {level}: {} triangles in {} models", most.0, most.1);
    }
}
