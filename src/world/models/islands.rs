use super::beach::{hut, lighthouse, lounger, umbrella};
use super::kit::{Kit, cloth, land, rock, shore, sized, spot};
use super::look::{Look, glowing};
use super::nature::{bead, candy_cane, gingerbread_house, present, snowman, star, tree};
use crate::core::{Rgb, Rng, mix};
use crate::render::Paint;
use crate::world::Scene;
use glam::{Affine3A, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const WATERFALL: Paint = glowing(0xbdf3ff, 0.25);
const FOAM: Paint = glowing(0xffffff, 0.2);

// The bright water round a beach, painted with the instance's second colour, and the foam at its edge
fn shallows(b: &mut Kit, at: Affine3A, radius: f32, seed: u32, sides: usize) {
    let sides = if b.far { sides * 4 / 5 } else { sides };
    for (paint, near, far, high, low) in [(Paint::B.gloss(0.6).glow(0.15), 0.85, 1.32, 0.3, -0.25), (FOAM, 0.9, 1.05, 0.42, 0.18)] {
        b.at(at).paint(paint).surface(sides, 1, |u, v| {
            let r = radius * shore(seed, u) * mix(far, near, v);
            (Vec3::new((u * TAU).sin() * r, mix(low, high, v), (u * TAU).cos() * r), Vec3::Y)
        });
    }
}

fn boulders(b: &mut Kit, at: Affine3A, look: &Look, places: &[(f32, f32, f32, f32)], seed: u32) {
    b.paint(look.rock);
    for (i, (x, y, z, size)) in places.iter().enumerate() {
        rock(b, at * spot(*x, *y, *z), [*size, size * 0.8, size * 0.9], 6, 2, seed + i as u32);
    }
}

fn trees(b: &mut Kit, at: Affine3A, look: &Look, places: &[(f32, f32, f32)], scale: f32) {
    for (i, (x, y, z)) in places.iter().enumerate() {
        tree(b, at * sized(*x, *y, *z, i as f32, scale * (1.0 + 0.12 * (i % 3) as f32)), look, i as u32 * 7 + 1, false);
    }
}

pub fn small(b: &mut Kit, look: &Look) {
    let at = Affine3A::IDENTITY;
    shallows(b, at, 13.0, 3, 18);
    b.paint(look.sand);
    land(b, at, 13.0, 2.2, 1.5, 3, 18);
    b.paint(look.turf);
    land(b, at * spot(-2.0, 1.2, -1.5), 6.5, 2.2, 0.45, 5, 14);
    trees(b, at, look, &[(-4.0, 3.2, -2.0), (0.4, 3.2, -3.6)], 1.5);
    boulders(b, at, look, &[(-7.5, 0.8, 3.5, 2.4), (8.0, 0.2, -5.0, 1.8)], 11);
    if look.scene == Scene::Christmas {
        snowman(b, at * sized(4.5, 1.7, 3.5, 0.7, 1.7), look, look.accents[2]);
        present(b, at * sized(-1.0, 1.9, 6.0, 0.4, 2.6), 1.0, look.accents[3], look.accents[1]);
    } else {
        umbrella(b, at * sized(4.8, 1.5, 3.0, 0.0, 1.8), look.accents[0], 8);
        lounger(b, at * sized(2.0, 1.7, 5.5, 0.6, 1.7), look.accents[1]);
    }
}

pub fn beach(b: &mut Kit, look: &Look) {
    let at = Affine3A::IDENTITY;
    shallows(b, at, 28.0, 8, 24);
    b.paint(look.sand);
    land(b, at, 28.0, 3.0, 1.5, 8, 24);
    b.paint(look.turf);
    land(b, at * spot(-5.0, 1.6, -5.0), 16.5, 3.2, 0.45, 9, 20);
    b.paint(look.bush);
    land(b, at * spot(-9.0, 4.4, -8.0), 8.0, 3.6, 0.6, 12, 14);
    trees(b, at, look, &[(-15.0, 4.6, -1.0), (-9.0, 7.7, -9.0), (-1.0, 4.6, -15.0), (5.0, 4.6, -3.0), (-10.0, 4.6, 5.0)], 1.7);
    boulders(b, at, look, &[(-19.0, 1.2, 8.0, 3.6), (17.0, 0.6, -13.0, 3.0), (-22.0, 0.3, 4.0, 2.2)], 21);
    let a = look.accents;
    if look.scene == Scene::Christmas {
        gingerbread_house(b, at * sized(-1.0, 4.4, 1.0, 0.5, 2.0), look);
        snowman(b, at * sized(11.0, 2.0, 8.0, 0.8, 2.1), look, a[2]);
        for (i, (x, z, size)) in [(14.0, 0.0, 4.4), (17.5, 4.0, 3.2), (2.0, 15.0, 3.6)].into_iter().enumerate() {
            present(b, at * sized(x, 1.6, z, i as f32 * 0.5, size), 1.0, a[(i + 2) % 4], a[(i + 1) % 4]);
        }
        candy_cane(b, at * sized(-8.0, 1.4, 14.5, 0.4, 1.0), 10.0, a[2]);
        candy_cane(b, at * sized(8.0, 1.8, 14.0, 2.8, 1.0), 8.0, a[0]);
    } else {
        hut(b, at * sized(-3.0, 4.4, 2.5, 0.4, 1.7), look, a[0]);
        hut(b, at * sized(7.0, 2.2, -11.0, 1.4, 1.5), look, a[2]);
        for (i, (x, z)) in [(10.0, 9.0), (17.0, 1.0), (1.0, 17.0)].into_iter().enumerate() {
            umbrella(b, at * sized(x, 1.4, z, 0.0, 2.0), a[(i + 1) % 4], 8);
            lounger(b, at * sized(x + 2.6, 1.5, z + 2.0, 0.7 + i as f32 * 0.3, 1.8), a[i]);
        }
    }
}

fn mesa(b: &mut Kit, at: Affine3A, look: &Look, radius: f32, height: f32, seed: u32) {
    b.paint(look.rock);
    land(b, at, radius, height, 0.22, seed, 16);
    b.paint(look.turf);
    land(b, at * spot(0.0, height * 0.88, 0.0), radius * 1.06, height * 0.28, 0.4, seed, 16);
}

pub fn hill(b: &mut Kit, look: &Look) {
    let at = Affine3A::IDENTITY;
    shallows(b, at, 36.0, 14, 26);
    b.paint(look.sand);
    land(b, at, 36.0, 3.4, 1.5, 14, 26);
    mesa(b, at * spot(-2.0, 1.0, -4.0), look, 22.0, 9.0, 15);
    mesa(b, at * spot(-6.0, 10.5, -7.0), look, 13.0, 8.5, 17);
    mesa(b, at * spot(-9.0, 20.0, -9.0), look, 6.5, 6.0, 19);
    b.paint(WATERFALL);
    for (x, z, top, low, wide) in [(-3.0, 6.0, 20.3, 11.0, 2.6), (-1.0, 18.0, 11.4, 0.4, 3.4)] {
        cloth(b, at, 2, 5, |u, v| {
            let fall = (v * FRAC_PI_2).sin();
            Vec3::new(x + (u - 0.5) * wide * (1.0 + 0.5 * v), mix(top, low, (v * v).min(1.0)), z + 1.6 * fall + if (u - 0.5).abs() < 0.1 { 0.5 } else { 0.0 })
        });
    }
    trees(b, at, look, &[(9.0, 12.0, -6.0), (12.0, 12.0, 2.0), (-14.0, 11.8, 6.0), (0.0, 20.6, -12.0), (-9.0, 27.0, -9.0)], 1.8);
    boulders(b, at, look, &[(20.0, 1.2, 12.0, 4.0), (-22.0, 1.0, 14.0, 3.4), (24.0, 0.6, -6.0, 2.8)], 31);
    let a = look.accents;
    if look.scene == Scene::Christmas {
        candy_cane(b, at * spot(14.0, 1.6, 18.0), 11.0, a[2]);
        present(b, at * sized(6.0, 1.8, 22.0, 0.5, 4.5), 1.0, a[0], a[1]);
        snowman(b, at * sized(4.0, 11.8, 9.0, 0.4, 2.0), look, a[3]);
    } else {
        hut(b, at * sized(6.0, 11.7, 6.0, 0.7, 1.6), look, a[3]);
        umbrella(b, at * sized(14.0, 1.7, 19.0, 0.0, 2.2), a[0], 8);
        umbrella(b, at * sized(5.0, 1.8, 23.0, 0.0, 2.2), a[2], 8);
    }
}

pub fn beacon(b: &mut Kit, look: &Look) {
    let at = Affine3A::IDENTITY;
    shallows(b, at, 16.0, 23, 18);
    b.paint(look.sand);
    land(b, at, 16.0, 2.0, 1.5, 23, 18);
    mesa(b, at * spot(0.0, 0.4, 0.0), look, 9.5, 4.0, 25);
    lighthouse(b, at * sized(-1.0, 4.8, -1.0, 0.0, 1.7), look, look.accents[if look.scene == Scene::Christmas { 2 } else { 0 }]);
    tree(b, at * sized(5.0, 5.0, 2.0, 0.0, 1.3), look, 4, false);
    boulders(b, at, look, &[(10.0, 0.6, 5.0, 3.0), (-9.0, 0.4, 8.0, 3.6), (-11.0, 0.3, -5.0, 2.6)], 41);
}

pub fn rocks(b: &mut Kit, look: &Look) {
    let at = Affine3A::IDENTITY;
    let winter = look.scene == Scene::Christmas;
    shallows(b, at, if winter { 9.0 } else { 6.0 }, 33, 14);
    if winter {
        b.paint(glowing(0xeaf6ff, 0.12));
        rock(b, at, [7.5, 11.0, 6.0], 7, 3, 5);
        b.paint(glowing(0xa9dcff, 0.12));
        rock(b, at * spot(5.0, 0.0, 3.0), [4.5, 5.5, 4.0], 6, 2, 6);
        b.paint(glowing(0xd2edff, 0.12));
        rock(b, at * spot(-6.0, 0.0, 2.5), [3.5, 3.6, 3.0], 6, 2, 8);
    } else {
        boulders(b, at, look, &[(0.0, 0.0, 0.0, 4.6), (4.0, 0.0, 2.0, 2.8), (-3.6, 0.0, 2.6, 2.2)], 51);
        b.paint(look.turf);
        land(b, at * spot(0.0, 2.7, 0.0), 2.9, 1.5, 0.5, 2, 9);
    }
}

// A scrap of island that floats at the slide's height
pub fn islet(b: &mut Kit, look: &Look) {
    let at = Affine3A::IDENTITY;
    b.paint(look.turf);
    land(b, at * spot(0.0, -0.3, 0.0), 3.6, 1.1, 0.4, 44, 14);
    b.paint(look.rock);
    rock(b, at * spot(0.0, 0.1, 0.0) * Affine3A::from_rotation_x(PI), [3.5, 5.6, 3.5], 9, 3, 45);
    tree(b, at * sized(-0.9, 0.7, -0.6, 0.0, 0.8), look, 6, true);
    b.paint(WATERFALL);
    cloth(b, at, 2, 5, |u, v| {
        Vec3::new((u - 0.5) * 1.3 * (1.0 + 0.4 * v), 0.82 - 5.5 * v * v, 1.4 + 2.6 * (v * 2.0).min(1.0) + 0.3 * v)
    });
    let a = look.accents;
    match look.scene {
        Scene::Christmas => {
            present(b, at * sized(1.9, 0.7, -0.4, 0.4, 1.2), 1.0, a[2], a[1]);
            candy_cane(b, at * sized(-2.2, 0.6, 1.4, 0.3, 1.0), 2.4, a[0]);
        }
        Scene::Broadway => {
            for (x, z, i) in [(2.0, 0.6, 1), (-1.9, 1.7, 2), (1.4, -2.0, 0)] {
                b.paint(a[i].glow(1.0));
                bead(b, at, [x, 1.5, z], 0.42);
            }
        }
        _ => {
            umbrella(b, at * sized(1.7, 0.6, -0.6, 0.0, 0.8), a[2], 8);
            b.paint(a[1].glow(0.2));
            star(b, at * spot(-2.0, 1.5, 1.5), 0.5);
        }
    }
}

// A bar of land bent round the pool, open towards +z. Its ends taper into the water
pub fn crescent(b: &mut Kit, look: &Look) {
    let at = Affine3A::IDENTITY;
    let bar = |b: &mut Kit, paint: Paint, middle: f32, half: f32, low: f32, high: f32, edge: f32, span: f32, cols: usize| {
        let point = |u: f32, v: f32| {
            let turn = (u - 0.5) * 2.0 * span;
            let taper = (1.0 - ((u - 0.5) * 2.0).powi(4)).max(0.0).sqrt();
            let (up, out) = (v.clamp(0.0, 1.0) * PI).sin_cos();
            let wide = half * (0.15 + 0.85 * taper) * (1.0 + 0.1 * (turn * 7.0).sin());
            let r = middle - out.signum() * out.abs().powf(edge) * wide;
            Vec3::new(turn.sin() * r, low + high * taper * up.max(0.0).powf(edge), -turn.cos() * r)
        };
        let (cols, rows) = if b.far { (cols * 5 / 8, 4) } else { (cols, 6) };
        b.at(at).paint(paint).surface(cols, rows, |u, v| {
            const E: f32 = 0.01;
            let (u0, v0) = (u.clamp(E, 1.0 - E), v.clamp(E, 1.0 - E));
            let n = (point(u0 + E, v0) - point(u0 - E, v0)).cross(point(u0, v0 + E) - point(u0, v0 - E));
            (point(u, v), n.normalize_or(Vec3::Y))
        });
    };
    bar(b, Paint::B.gloss(0.6).glow(0.15), 50.0, 21.0, -0.3, 0.7, 1.0, 1.95, 32);
    bar(b, look.sand, 50.0, 15.0, -0.2, 2.8, 1.3, 1.85, 32);
    bar(b, look.turf, 53.0, 8.5, 1.4, 2.6, 0.5, 1.6, 28);
    let around = |turn: f32, r: f32, y: f32, scale: f32| {
        let (x, z) = turn.sin_cos();
        at * Affine3A::from_translation(Vec3::new(x * r, y, -z * r)) * Affine3A::from_scale(Vec3::splat(scale)) * Affine3A::from_rotation_y(-turn)
    };
    let mut rng = Rng::new(9);
    for i in 0..13 {
        let turn = (i as f32 - 6.0) * 0.24 + rng.range(-0.06, 0.06);
        tree(b, around(turn, 53.0 + rng.range(-4.0, 4.5), 3.7, rng.range(1.2, 1.7)), look, i * 3 + 2, false);
    }
    let a = look.accents;
    if look.scene == Scene::Christmas {
        gingerbread_house(b, around(-0.62, 49.0, 3.6, 1.8), look);
        gingerbread_house(b, around(0.86, 50.0, 3.6, 1.6), look);
        for (i, turn) in [-1.25, -0.3, 0.38, 1.3].into_iter().enumerate() {
            snowman(b, around(turn, 42.5, 1.9, 1.5), look, a[i]);
            present(b, around(turn + 0.12, 41.5, 1.5, 2.6), 1.0, a[(i + 1) % 4], a[(i + 2) % 4]);
            candy_cane(b, around(turn - 0.12, 41.0, 1.4, 1.0), 6.5, a[(i * 2) % 4]);
        }
    } else {
        for (i, turn) in [-0.78, 0.62, 1.12].into_iter().enumerate() {
            hut(b, around(turn, 50.0, 3.6, 1.6), look, a[i]);
        }
        for (i, turn) in [-1.4, -1.1, -0.45, 0.3, 0.9, 1.4].into_iter().enumerate() {
            umbrella(b, around(turn, 41.5, 1.5, 1.5), a[i % 4], 8);
            lounger(b, around(turn + 0.07, 40.0, 1.3, 1.5), a[(i + 1) % 4]);
        }
    }
    b.paint(look.rock.shade(Rgb::hex(0xffffff).mix(look.rock.color, 0.8)));
    for (turn, r, size) in [(-1.66, 45.0, 3.0), (1.62, 46.0, 3.4), (-0.95, 63.0, 3.6), (0.2, 64.0, 3.0)] {
        rock(b, around(turn, r, 0.0, 1.0), [size, size * 0.8, size], 6, 2, r as u32);
    }
}
