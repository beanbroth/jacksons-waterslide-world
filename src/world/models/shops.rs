use super::kit::{Kit, ball, rod, slab, spot, turned};
use super::look::{glowing, shiny};
use super::script::write;
use super::treats;
use crate::core::{Rgb, Rng};
use crate::render::{Paint, Stuff};
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, TAU};

const HERE: Affine3A = Affine3A::IDENTITY;
const RED: Paint = shiny(0xe2203a).glow(0.3);
const WHITE: Paint = shiny(0xfffaf2).glow(0.3);
const GLASS: Paint = glowing(0xffdf9a, 0.75);
const STEEL: Paint = shiny(0x4a4f5c);
const WOOD: Paint = Paint::fixed(Rgb::hex(0xc98a4b)).gloss(0.1).glow(0.15).of(Stuff::Wood);
const PLANK: Paint = Paint::fixed(Rgb::hex(0xe0a967)).gloss(0.1).glow(0.15).of(Stuff::Wood);
const DARK: Paint = Paint::fixed(Rgb::hex(0x8a5530)).gloss(0.1).glow(0.1).of(Stuff::Wood);

// Metres each front is wide and deep, and how high the big sign's middle is
pub const WIDE: f32 = 11.0;
pub const DEEP: f32 = 4.0;

// A lit window with a frame, `x` to the middle of its foot
fn window(b: &mut Kit, x: f32, foot: f32, size: Vec2, panes: usize, frame: Paint) {
    b.paint(GLASS);
    slab(b, HERE, [x, foot + size.y * 0.5, 0.02], [size.x, size.y, 0.06]);
    b.paint(frame);
    for y in [foot, foot + size.y] {
        slab(b, HERE, [x, y, 0.06], [size.x + 0.2, 0.16, 0.16]);
    }
    for i in 0..=panes {
        slab(b, HERE, [x + (i as f32 / panes as f32 - 0.5) * size.x, foot + size.y * 0.5, 0.06], [0.12, size.y, 0.14]);
    }
}

fn doors(b: &mut Kit, frame: Paint, handle: Paint) {
    for side in [-1.0, 1.0] {
        b.paint(frame);
        slab(b, HERE, [side * 0.62, 1.35, 0.06], [1.2, 2.7, 0.12]);
        b.paint(GLASS);
        slab(b, HERE, [side * 0.62, 1.45, 0.09], [0.9, 2.2, 0.12]);
        b.paint(handle);
        rod(b, HERE, [side * 0.2, 1.0, 0.24], [side * 0.2, 1.7, 0.24], (0.05, 0.05), 6);
    }
}

// Red and white with a slanted red roof, the name on a big white board
pub fn wendys(b: &mut Kit) {
    let (half, brick) = (WIDE * 0.5, shiny(0xb8503c).glow(0.15).of(Stuff::Brick));
    b.paint(WHITE);
    slab(b, HERE, [0.0, 2.2, -DEEP * 0.5], [WIDE, 4.4, DEEP]);
    b.paint(brick);
    slab(b, HERE, [0.0, 0.4, 0.05], [WIDE + 0.16, 0.8, 0.2]);
    for x in [-half + 0.25, half - 0.25] {
        slab(b, HERE, [x, 2.1, 0.08], [0.7, 4.2, 0.3]);
    }
    for x in [-3.1, 3.1] {
        window(b, x, 0.95, Vec2::new(3.4, 2.3), 3, STEEL);
        inside(b, x);
    }
    doors(b, RED, WHITE);
    roof(b, half);

    b.paint(RED);
    b.at(spot(0.0, 6.1, 0.5)).block(Vec3::new(8.6, 2.7, 0.34), 0.16);
    b.paint(WHITE.glow(0.45));
    b.at(spot(0.0, 6.1, 0.56)).block(Vec3::new(8.2, 2.3, 0.34), 0.14);
    b.paint(RED);
    write(b, spot(0.0, 5.42, 0.73), "Wendy's", 1.55, 0.15, 0.1);
    for x in [-3.2, 3.2] {
        b.paint(STEEL);
        rod(b, HERE, [x, 4.2, 0.1], [x, 5.0, 0.45], (0.1, 0.1), 6);
    }
    neon(b, spot(-3.1, 2.5, 0.14), "OPEN", 0xff3f6a);
}

// Red seats, a table and lamps behind the glass
fn inside(b: &mut Kit, x: f32) {
    for side in [-1.0, 1.0] {
        b.paint(glowing(0xd9304a, 0.35));
        slab(b, HERE, [x + side * 1.05, 1.45, 0.075], [0.55, 0.9, 0.04]);
        b.paint(glowing(0xff9f3f, 0.9));
        ball(b, HERE, [x + side * 0.55, 2.85, 0.1], [0.2, 0.14, 0.05], 7);
    }
    b.paint(glowing(0x9a5a34, 0.3));
    slab(b, HERE, [x, 1.5, 0.075], [1.1, 0.12, 0.05]);
    slab(b, HERE, [x, 1.2, 0.075], [0.14, 0.5, 0.05]);
}

fn roof(b: &mut Kit, half: f32) {
    let (low, high) = (4.0, 5.7);
    let at = |x: f32, y: f32| {
        let t = (y - low) / (high - low);
        Vec3::new(x * (half + 0.55 - 0.8 * t) / half, y, 0.75 - 1.1 * t)
    };
    b.paint(RED);
    b.at(HERE);
    b.flat_polygon(&[at(-half, low), at(half, low), at(half, high), at(-half, high)]);
    for side in [-1.0, 1.0] {
        let (a, c) = (at(side * half, low), at(side * half, high));
        let (d, e) = (a.with_z(-DEEP), c.with_z(-DEEP));
        b.flat_polygon(&if side > 0.0 { [a, d, e, c] } else { [d, a, c, e] });
    }
    let top = [at(-half, high), at(half, high), at(half, high).with_z(-DEEP), at(-half, high).with_z(-DEEP)];
    b.flat_polygon(&top);
    b.paint(shiny(0xb5142c).glow(0.25));
    for i in 0..=16 {
        let x = (i as f32 / 8.0 - 1.0) * half;
        let (a, c) = (at(x, low), at(x, high));
        rod(b, HERE, a.to_array(), c.to_array(), (0.06, 0.06), 4);
    }
    b.paint(WHITE);
    slab(b, HERE, [0.0, low - 0.02, 0.34], [WIDE + 1.1, 0.16, 0.9]);
    b.paint(glowing(0xfff3c4, 1.0));
    for i in 0..8 {
        slab(b, HERE, [(i as f32 - 3.5) * 1.4, low - 0.12, 0.45], [0.5, 0.05, 0.3]);
    }
}

fn neon(b: &mut Kit, at: Affine3A, text: &str, color: u32) {
    b.paint(glowing(color, 1.0));
    write(b, at, text, 0.36, 0.1, 0.05);
}

// The red-haired girl over the sign: a round badge with her blocky head, bunches out to the sides
pub fn girl(b: &mut Kit) {
    let (hair, skin, blue) = (shiny(0xe2502a).glow(0.25), shiny(0xffd9b8).glow(0.3), shiny(0x4aa3ef).glow(0.3));
    let face = Affine3A::from_quat(Quat::from_rotation_x(FRAC_PI_2));
    b.paint(RED).at(spot(0.0, 0.0, -0.25) * face).lathe(&[(1.75, -0.1), (1.75, 0.08), (1.6, 0.14), (0.0, 0.14)], 26);
    b.paint(WHITE).at(spot(0.0, 0.0, -0.09) * face).lathe(&[(1.5, 0.0), (0.0, 0.0)], 26);

    b.paint(blue).at(spot(0.0, -0.98, 0.1)).block(Vec3::new(1.5, 0.55, 0.6), 0.16);
    b.paint(WHITE);
    for side in [-1.0, 1.0] {
        b.at(Affine3A::from_rotation_translation(Quat::from_rotation_z(side * 0.35), Vec3::new(side * 0.36, -0.78, 0.36))).block(Vec3::new(0.66, 0.26, 0.24), 0.1);
    }
    b.paint(skin).at(spot(0.0, 0.02, 0.32)).block(Vec3::new(1.3, 1.24, 1.0), 0.26);
    b.paint(hair).at(spot(0.0, 0.5, 0.24)).block(Vec3::new(1.46, 0.6, 1.16), 0.24);
    b.at(spot(0.0, 0.12, -0.02)).block(Vec3::new(1.46, 1.2, 0.72), 0.24);
    for x in [-0.42, 0.0, 0.42] {
        b.at(Affine3A::from_rotation_translation(Quat::from_rotation_z(x * 0.5), Vec3::new(x, 0.36, 0.8))).block(Vec3::new(0.46, 0.34, 0.16), 0.07);
    }
    for side in [-1.0, 1.0] {
        b.paint(hair);
        for (x, y, r) in [(1.0, 0.12, 0.3), (1.3, 0.02, 0.34), (1.52, 0.2, 0.26), (1.62, 0.44, 0.17)] {
            ball(b, HERE, [side * x, y, 0.22], [r, r * 0.92, r * 0.85], 7);
        }
        b.paint(blue);
        for lean in [-0.5, 0.5] {
            let turn = Quat::from_rotation_z(side * lean);
            b.at(Affine3A::from_rotation_translation(turn, Vec3::new(side * 0.86, 0.2 + lean * 0.34, 0.42))).block(Vec3::new(0.2, 0.36, 0.14), 0.06);
        }
        b.paint(shiny(0x23262f));
        b.at(spot(side * 0.3, 0.06, 0.83)).ellipsoid(Vec3::new(0.095, 0.14, 0.04), 9);
        b.paint(glowing(0xffffff, 0.8));
        b.at(spot(side * 0.3 + 0.035, 0.12, 0.865)).ellipsoid(Vec3::new(0.035, 0.045, 0.02), 6);
        b.paint(glowing(0xff9a8a, 0.35));
        b.at(spot(side * 0.46, -0.17, 0.8)).ellipsoid(Vec3::new(0.12, 0.08, 0.04), 8);
        b.paint(shiny(0xc9713d));
        for (x, y) in [(0.36, -0.08), (0.44, -0.1), (0.4, -0.02)] {
            b.at(spot(side * x * 0.9, y, 0.825)).ellipsoid(Vec3::new(0.022, 0.022, 0.02), 5);
        }
    }
    b.paint(shiny(0xb5203a));
    let smile = |t: f32| Vec3::new(0.27 * t, -0.24 - 0.13 * (1.0 - t * t), 0.84);
    let path: Vec<Vec3> = (0..=6).map(|i| smile(i as f32 / 3.0 - 1.0)).collect();
    super::kit::tube(b, HERE, &path, &[shiny(0xb5203a)], 5, |_| 0.035);
}

// Timber walls, a striped awning and the name in red on a board with flowers
pub fn joes(b: &mut Kit) {
    let half = WIDE * 0.5;
    b.paint(PLANK);
    slab(b, HERE, [0.0, 2.3, -DEEP * 0.5], [WIDE, 4.6, DEEP]);
    let mut rng = Rng::new(31);
    for i in 0..11 {
        let shade = Rgb::hex(0xe0a967).mix(Rgb::hex(0xb97840), rng.unit());
        b.paint(PLANK.shade(shade));
        slab(b, HERE, [0.0, 0.22 + i as f32 * 0.42, 0.02], [WIDE + 0.04, 0.38, 0.08]);
    }
    b.paint(DARK);
    for x in [-half, -1.6, 1.6, half] {
        slab(b, HERE, [x, 2.3, 0.1], [0.36, 4.6, 0.36]);
    }
    for x in [-3.55, 3.55] {
        window(b, x, 1.1, Vec2::new(2.9, 1.7), 3, RED);
        shelf(b, x);
    }
    doors(b, DARK, shiny(0xffcf3f));
    awning(b);

    b.paint(DARK);
    b.at(spot(0.0, 5.95, 0.42)).block(Vec3::new(11.2, 2.25, 0.3), 0.12);
    b.paint(shiny(0xfff0cf).glow(0.4));
    b.at(spot(0.0, 5.95, 0.5)).block(Vec3::new(10.8, 1.85, 0.3), 0.1);
    b.paint(RED);
    write(b, spot(0.0, 5.42, 0.65), "TRADER JOE'S", 1.08, 0.15, 0.1);
    for x in [-3.6, 3.6] {
        b.paint(DARK);
        rod(b, HERE, [x, 4.4, 0.1], [x, 5.1, 0.42], (0.1, 0.1), 6);
    }
    for (x, y, r, color) in [(-5.3, 6.9, 0.85, 0xff3f5e), (-4.5, 7.2, 0.55, 0xff8fb0), (5.3, 5.0, 0.8, 0xff3f5e), (4.6, 4.75, 0.5, 0xffb12e), (5.35, 6.95, 0.6, 0xff8fb0)] {
        hibiscus(b, Affine3A::from_scale_rotation_translation(Vec3::splat(r), Quat::from_rotation_z(x + y), Vec3::new(x, y, 0.75)), color);
    }
    bell(b, spot(2.1, 3.55, 0.75));
    for (x, lean, a, c) in [(-5.05, 0.1, 0x2fb8c9, 0xffffff), (5.0, -0.12, 0xffc62e, 0xe2203a)] {
        surfboard(b, Affine3A::from_rotation_translation(Quat::from_rotation_z(lean) * Quat::from_rotation_x(-0.16), Vec3::new(x, 1.5, 0.75)), a, c);
    }
}

fn shelf(b: &mut Kit, x: f32) {
    let colors = [0xe8412f, 0x57b947, 0xffb12e, 0x3f8fd9, 0xff7a3c, 0x9a5ac9];
    for row in 0..2 {
        let y = 1.32 + row as f32 * 0.78;
        b.paint(glowing(0x9a5a34, 0.3));
        slab(b, HERE, [x, y - 0.05, 0.08], [2.7, 0.08, 0.04]);
        for i in 0..6 {
            let high = 0.3 + 0.12 * ((i * 7 + row * 3) % 3) as f32;
            b.paint(glowing(colors[(i + row * 2) % 6], 0.45));
            slab(b, HERE, [x + (i as f32 - 2.5) * 0.43, y + high * 0.5, 0.075], [0.3, high, 0.05]);
        }
    }
}

fn awning(b: &mut Kit) {
    const STRIPES: usize = 14;
    let wide = WIDE + 0.6;
    let (back, front, hem) = ((4.35, 0.1), (3.65, 1.5), 3.35);
    for i in 0..STRIPES {
        let [x0, x1] = [i, i + 1].map(|i| (i as f32 / STRIPES as f32 - 0.5) * wide);
        b.paint(if i % 2 == 0 { RED } else { WHITE }).at(HERE);
        let quad = |b: &mut Kit, (ya, za): (f32, f32), (yc, zc): (f32, f32)| {
            super::kit::sheet(b, HERE, &[Vec3::new(x0, ya, za), Vec3::new(x1, ya, za), Vec3::new(x1, yc, zc), Vec3::new(x0, yc, zc)]);
        };
        quad(b, front, back);
        quad(b, (hem, front.1), front);
        let middle = (x0 + x1) * 0.5;
        super::kit::sheet(b, HERE, &[Vec3::new(x0, hem, front.1), Vec3::new(middle, hem - 0.16, front.1), Vec3::new(x1, hem, front.1)]);
    }
}

// Five petals and a yellow middle, a metre across, facing +z
fn hibiscus(b: &mut Kit, at: Affine3A, color: u32) {
    for i in 0..5 {
        let turn = Affine3A::from_rotation_z(i as f32 / 5.0 * TAU);
        b.paint(shiny(color).glow(0.3));
        b.at(at * turn * Affine3A::from_rotation_translation(Quat::from_rotation_x(-0.25), Vec3::new(0.0, 0.31, 0.05)));
        b.ellipsoid(Vec3::new(0.24, 0.3, 0.05), 7);
        b.paint(shiny(0x3fae49).glow(0.15));
        if i % 2 == 0 {
            b.at(at * Affine3A::from_rotation_z(i as f32 / 5.0 * TAU + 0.6) * spot(0.0, 0.52, -0.06)).ellipsoid(Vec3::new(0.14, 0.3, 0.03), 5);
        }
    }
    b.paint(shiny(0xffd23f).glow(0.4));
    rod(b, at, [0.0, 0.0, 0.05], [0.06, 0.1, 0.42], (0.07, 0.04), 5);
    ball(b, at, [0.07, 0.11, 0.44], [0.07, 0.07, 0.07], 5);
}

fn bell(b: &mut Kit, at: Affine3A) {
    b.paint(shiny(0xffc62e).glow(0.2));
    b.at(at).lathe(&[(0.34, -0.42), (0.26, -0.3), (0.2, 0.0), (0.12, 0.12), (0.0, 0.14)], 12);
    b.paint(shiny(0xa86a1c));
    b.at(at * spot(0.0, -0.42, 0.0)).ellipsoid(Vec3::splat(0.1), 7);
    b.paint(DARK);
    rod(b, at, [0.0, 0.12, 0.0], [0.0, 0.34, 0.0], (0.03, 0.03), 5);
    rod(b, at, [0.0, 0.34, 0.1], [0.0, 0.34, -0.8], (0.05, 0.05), 5);
    b.paint(RED);
    rod(b, at, [0.0, -0.45, 0.0], [0.05, -1.1, 0.0], (0.025, 0.035), 5);
}

fn surfboard(b: &mut Kit, at: Affine3A, color: u32, stripe: u32) {
    b.paint(shiny(color).glow(0.25)).at(at).ellipsoid(Vec3::new(0.42, 1.55, 0.07), 14);
    b.paint(shiny(stripe).glow(0.25)).at(at * spot(0.0, 0.0, 0.03)).ellipsoid(Vec3::new(0.1, 1.45, 0.055), 10);
}

// What stands about in front of the burger place: the board to order at, a table with burgers and a giant one
pub fn wendys_yard(b: &mut Kit) {
    let board = turned(-6.6, 0.0, 2.2, 0.55);
    b.paint(STEEL);
    for x in [-0.95, 0.95] {
        slab(b, board, [x, 1.2, 0.0], [0.16, 2.4, 0.16]);
    }
    b.paint(RED).at(board * spot(0.0, 2.1, 0.0)).block(Vec3::new(2.7, 2.2, 0.36), 0.12);
    b.paint(glowing(0x2b2633, 0.05)).at(board * spot(0.0, 1.88, 0.07)).block(Vec3::new(2.4, 1.5, 0.32), 0.08);
    b.paint(WHITE);
    write(b, board * spot(0.0, 2.76, 0.17), "MENU", 0.3, 0.14, 0.03);
    for (i, (x, y)) in [(-0.78, 2.2), (0.0, 2.2), (0.78, 2.2), (-0.78, 1.5), (0.0, 1.5), (0.78, 1.5)].into_iter().enumerate() {
        let at = board * Affine3A::from_scale_rotation_translation(Vec3::splat(0.3), Quat::from_rotation_x(0.25), Vec3::new(x, y - 0.06, 0.28));
        match i % 3 {
            0 => treats::burger(b, at),
            1 => treats::fries(b, at),
            _ => treats::shake(b, at),
        }
        b.paint(glowing(0xffd23f, 0.6));
        slab(b, board, [x, y - 0.27, 0.24], [0.5, 0.07, 0.03]);
    }
    treats::burger(b, Affine3A::from_scale_rotation_translation(Vec3::splat(1.15), Quat::from_rotation_y(-0.4), Vec3::new(6.7, 1.75, 0.9)));
    b.paint(RED).at(spot(6.7, 0.45, 0.9)).cylinder(1.0, 0.8, 0.9, 0.1, 16);
    b.paint(WHITE).at(spot(6.7, 0.95, 0.9)).cylinder(0.75, 0.75, 0.16, 0.03, 16);

    let table = turned(7.4, 0.0, 4.6, 0.5);
    b.paint(RED).at(table * spot(0.0, 0.8, 0.0)).cylinder(0.85, 0.85, 0.1, 0.03, 16);
    b.paint(STEEL);
    rod(b, table, [0.0, 0.0, 0.0], [0.0, 0.8, 0.0], (0.09, 0.09), 6);
    treats::burger(b, table * Affine3A::from_scale_rotation_translation(Vec3::splat(0.26), Quat::IDENTITY, Vec3::new(-0.35, 1.02, 0.2)));
    treats::fries(b, table * Affine3A::from_scale_rotation_translation(Vec3::splat(0.34), Quat::IDENTITY, Vec3::new(0.3, 1.0, 0.25)));
    treats::shake(b, table * Affine3A::from_scale_rotation_translation(Vec3::splat(0.34), Quat::IDENTITY, Vec3::new(0.05, 1.0, -0.35)));
    for side in [-1.0, 1.0] {
        b.paint(WHITE).at(table * spot(side * 1.35, 0.45, 0.0)).cylinder(0.32, 0.36, 0.1, 0.03, 10);
        b.paint(STEEL);
        rod(b, table, [side * 1.35, 0.0, 0.0], [side * 1.35, 0.42, 0.0], (0.06, 0.06), 6);
    }
}

// Crates of fruit, a chalk board and a red trolley
pub fn joes_yard(b: &mut Kit) {
    use treats::Fruit::{Apple, Banana, Lime, Orange, Pineapple};
    for (x, z, yaw, stack, fruit) in [
        (-3.9, 1.7, 0.1, 0, Orange),
        (-2.6, 1.7, -0.06, 0, Apple),
        (-3.3, 0.95, 0.0, 1, Banana),
        (3.1, 1.7, 0.08, 0, Lime),
        (4.4, 1.7, -0.1, 0, Pineapple),
        (3.7, 0.95, 0.03, 1, Orange),
        (6.9, 2.6, -0.7, 0, Apple),
        (-6.9, 2.4, 0.6, 0, Pineapple),
    ] {
        let base = turned(x, 0.0, z, yaw);
        for i in 0..stack {
            treats::crate_box(b, base * spot(0.0, i as f32 * 0.62, 0.0));
        }
        let top = base * spot(0.0, stack as f32 * 0.62, 0.0);
        treats::crate_box(b, top);
        treats::pile(b, top * spot(0.0, 0.5, 0.0), fruit);
    }
    let easel = turned(-5.4, 0.0, 3.4, 0.4);
    b.paint(WOOD);
    for x in [-0.55, 0.55] {
        rod(b, easel, [x, 0.0, 0.15], [x * 0.8, 1.9, -0.2], (0.05, 0.05), 5);
    }
    rod(b, easel, [0.0, 0.0, -0.8], [0.0, 1.8, -0.2], (0.05, 0.05), 5);
    b.at(easel * Affine3A::from_rotation_translation(Quat::from_rotation_x(-0.18), Vec3::new(0.0, 1.15, 0.02))).block(Vec3::new(1.4, 1.3, 0.1), 0.04);
    b.paint(shiny(0x2c3a35).glow(0.1));
    b.at(easel * Affine3A::from_rotation_translation(Quat::from_rotation_x(-0.18), Vec3::new(0.0, 1.15, 0.05))).block(Vec3::new(1.2, 1.1, 0.1), 0.02);
    let chalk = easel * Affine3A::from_rotation_translation(Quat::from_rotation_x(-0.18), Vec3::new(0.0, 1.15, 0.105));
    b.paint(glowing(0xffffff, 0.6));
    write(b, chalk * spot(0.0, 0.12, 0.0), "OUCH?", 0.24, 0.1, 0.01);
    b.paint(glowing(0xffd23f, 0.6));
    write(b, chalk * spot(0.0, -0.32, 0.0), "SNACKS", 0.2, 0.1, 0.01);
    trolley(b, turned(6.0, 0.0, 4.4, -0.9));
}

fn trolley(b: &mut Kit, at: Affine3A) {
    b.paint(RED);
    let rim = [(-0.45, 0.6), (0.45, 0.6), (0.38, -0.5), (-0.38, -0.5)];
    for i in 0..4 {
        let ((ax, az), (cx, cz)) = (rim[i], rim[(i + 1) % 4]);
        rod(b, at, [ax, 1.05, az], [cx, 1.05, cz], (0.045, 0.045), 5);
        rod(b, at, [ax * 0.8, 0.55, az * 0.8], [cx * 0.8, 0.55, cz * 0.8], (0.035, 0.035), 5);
        rod(b, at, [ax * 0.8, 0.55, az * 0.8], [ax, 1.05, az], (0.035, 0.035), 5);
        let (mx, mz) = ((ax + cx) * 0.5, (az + cz) * 0.5);
        rod(b, at, [mx * 0.8, 0.55, mz * 0.8], [mx, 1.05, mz], (0.025, 0.025), 4);
        rod(b, at, [ax * 0.8, 0.55, az * 0.8], [ax * 0.85, 0.14, az * 0.85], (0.03, 0.03), 5);
    }
    rod(b, at, [-0.45, 1.05, 0.6], [-0.42, 1.25, 0.85], (0.04, 0.04), 5);
    rod(b, at, [0.45, 1.05, 0.6], [0.42, 1.25, 0.85], (0.04, 0.04), 5);
    rod(b, at, [-0.42, 1.25, 0.85], [0.42, 1.25, 0.85], (0.06, 0.06), 6);
    b.paint(shiny(0x23262f));
    for (x, z) in rim {
        b.at(at * spot(x * 0.85, 0.1, z * 0.85) * Affine3A::from_rotation_z(FRAC_PI_2)).cylinder(0.1, 0.1, 0.06, 0.02, 8);
    }
    treats::pile(b, at * Affine3A::from_scale_rotation_translation(Vec3::splat(0.75), Quat::IDENTITY, Vec3::new(0.0, 0.6, 0.0)), treats::Fruit::Apple);
}
