use super::kit::Kit;
use glam::{Affine3A, Vec2, Vec3};
use std::f32::consts::PI;

// Gap between letters and between words, for capitals 1.4 high
const GAP: f32 = 0.24;
const SPACE: f32 = 0.6;
const ROUNDS: usize = 5;
const CAP: usize = 4;

// (points, whether they are joined by a curve or by straight lines)
type Stroke = (&'static [(f32, f32)], bool);

const BOWL: Stroke = (&[(0.0, 1.4), (0.55, 1.36), (0.8, 1.03), (0.55, 0.68), (0.0, 0.62)], true);
const STEM: Stroke = (&[(0.0, 1.4), (0.0, 0.0)], false);

fn glyph(letter: char) -> &'static [Stroke] {
    match letter {
        'A' => &[(&[(0.0, 0.0), (0.48, 1.4), (0.96, 0.0)], false), (&[(0.2, 0.48), (0.76, 0.48)], false)],
        'B' => &[STEM, (&[(0.0, 1.4), (0.5, 1.34), (0.68, 1.06), (0.5, 0.78), (0.0, 0.74)], true), (&[(0.3, 0.75), (0.66, 0.66), (0.8, 0.38), (0.56, 0.06), (0.0, 0.0)], true)],
        'C' => &[(&[(0.9, 1.14), (0.55, 1.4), (0.16, 1.2), (0.0, 0.7), (0.16, 0.2), (0.55, 0.0), (0.9, 0.26)], true)],
        'D' => &[STEM, (&[(0.0, 1.4), (0.55, 1.3), (0.88, 0.7), (0.55, 0.1), (0.0, 0.0)], true)],
        'E' => &[(&[(0.76, 1.4), (0.0, 1.4), (0.0, 0.0), (0.78, 0.0)], false), (&[(0.0, 0.72), (0.62, 0.72)], false)],
        'G' => &[(&[(0.88, 1.14), (0.55, 1.4), (0.16, 1.2), (0.0, 0.7), (0.16, 0.2), (0.55, 0.0), (0.9, 0.24)], true), (&[(0.56, 0.62), (0.9, 0.62), (0.9, 0.2)], false)],
        'H' => &[STEM, (&[(0.86, 1.4), (0.86, 0.0)], false), (&[(0.0, 0.7), (0.86, 0.7)], false)],
        'I' => &[STEM],
        'J' => &[(&[(0.66, 1.4), (0.66, 0.7), (0.62, 0.2), (0.3, 0.0), (0.0, 0.26)], true), (&[(0.34, 1.4), (0.9, 1.4)], false)],
        'M' => &[(&[(0.0, 0.0), (0.08, 1.4), (0.56, 0.4), (1.04, 1.4), (1.12, 0.0)], false)],
        'N' => &[(&[(0.0, 0.0), (0.0, 1.4), (0.84, 0.0), (0.84, 1.4)], false)],
        'O' => &[(&[(0.5, 1.4), (0.14, 1.18), (0.0, 0.7), (0.14, 0.22), (0.5, 0.0), (0.86, 0.22), (1.0, 0.7), (0.86, 1.18), (0.5, 1.4)], true)],
        'P' => &[STEM, BOWL],
        'R' => &[STEM, BOWL, (&[(0.4, 0.66), (0.84, 0.0)], false)],
        'S' => &[(&[(0.78, 1.18), (0.44, 1.4), (0.06, 1.12), (0.36, 0.76), (0.76, 0.44), (0.42, 0.0), (0.0, 0.22)], true)],
        'T' => &[(&[(0.0, 1.4), (0.96, 1.4)], false), (&[(0.48, 1.4), (0.48, 0.0)], false)],
        'U' => &[(&[(0.0, 1.4), (0.0, 0.5), (0.14, 0.1), (0.44, 0.0), (0.74, 0.1), (0.88, 0.5), (0.88, 1.4)], true)],
        'W' => &[(&[(-0.06, 1.4), (0.3, 0.0), (0.66, 1.15), (1.02, 0.0), (1.4, 1.46)], false)],
        'd' => &[(&[(0.62, 0.68), (0.36, 0.92), (0.05, 0.68), (0.06, 0.2), (0.34, 0.0), (0.64, 0.3)], true), (&[(0.68, 1.5), (0.66, 0.4), (0.78, 0.0)], false)],
        'e' => &[(&[(0.06, 0.4), (0.44, 0.44), (0.66, 0.66), (0.42, 0.92), (0.08, 0.68), (0.08, 0.2), (0.4, 0.0), (0.74, 0.2)], true)],
        'n' => &[(&[(0.0, 0.92), (0.03, 0.0)], false), (&[(0.02, 0.5), (0.22, 0.84), (0.5, 0.84), (0.6, 0.5), (0.62, 0.0)], true)],
        's' => &[(&[(0.6, 0.74), (0.34, 0.92), (0.08, 0.7), (0.34, 0.46), (0.58, 0.22), (0.3, 0.0), (0.0, 0.14)], true)],
        'y' => &[(&[(0.0, 0.92), (0.06, 0.36), (0.34, 0.14), (0.64, 0.42)], true), (&[(0.68, 0.92), (0.62, 0.1), (0.42, -0.5), (0.08, -0.5), (0.1, -0.2)], true)],
        '\'' => &[(&[(0.14, 1.52), (0.04, 1.12)], false)],
        '!' => &[(&[(0.08, 1.4), (0.08, 0.44)], false), (&[(0.08, 0.04), (0.08, 0.0)], false)],
        _ => &[],
    }
}

fn width(letter: char) -> f32 {
    if letter == ' ' {
        return SPACE - GAP;
    }
    glyph(letter).iter().flat_map(|s| s.0).fold(0.0, |far, p| far.max(p.0))
}

fn smooth(points: &[(f32, f32)]) -> Vec<Vec2> {
    let at = |i: isize| Vec2::from(points[i.clamp(0, points.len() as isize - 1) as usize]);
    let mut out = vec![at(0)];
    for i in 0..points.len() as isize - 1 {
        let [a, b, c, d] = [at(i - 1), at(i), at(i + 1), at(i + 2)];
        for step in 1..=ROUNDS {
            let t = step as f32 / ROUNDS as f32;
            out.push(b + ((c - a) * t + (a * 2.0 - b * 5.0 + c * 4.0 - d) * t * t + (b * 3.0 - a - c * 3.0 + d) * t * t * t) * 0.5);
        }
    }
    out
}

// A line as thick as `pen` each way with round ends, standing `depth` out from the wall behind it
fn ribbon(b: &mut Kit, at: Affine3A, path: &[Vec2], pen: f32, depth: f32) {
    let last = path.len() - 1;
    let along = |i: usize| (path[(i + 1).min(last)] - path[i.saturating_sub(1)]).normalize_or(Vec2::X);
    let mut left = Vec::new();
    let mut right = Vec::new();
    for (i, p) in path.iter().enumerate() {
        // Corners are as thick as the lines that meet there
        let way = along(i);
        let square = if i > 0 { way.dot((path[i] - path[i - 1]).normalize_or(way)).max(0.5) } else { 1.0 };
        let side = way.perp() * pen / square;
        left.push(*p + side);
        right.push(*p - side);
    }
    let cap = |middle: Vec2, from: Vec2| (1..CAP).map(move |i| middle + Vec2::from_angle(-PI * i as f32 / CAP as f32).rotate(from)).collect::<Vec<_>>();
    let end = cap(path[last], left[last] - path[last]);
    let start = cap(path[0], right[0] - path[0]);

    b.at(at);
    let face = |p: Vec2| p.extend(depth);
    for i in 0..last {
        b.flat_polygon(&[face(right[i]), face(right[i + 1]), face(left[i + 1]), face(left[i])]);
    }
    for (ends, from, to) in [(&end, left[last], right[last]), (&start, right[0], left[0])] {
        let fan: Vec<Vec3> = [to].into_iter().chain(ends.iter().rev().copied()).chain([from]).map(face).collect();
        b.flat_polygon(&fan);
    }
    let edge: Vec<Vec2> = left.iter().copied().chain(end).chain(right.iter().rev().copied()).chain(start).collect();
    for i in 0..edge.len() {
        let (p, q) = (edge[i], edge[(i + 1) % edge.len()]);
        b.flat_polygon(&[q.extend(0.0), p.extend(0.0), p.extend(depth), q.extend(depth)]);
    }
}

// Standing letters `size` metres high in the current paint, centred, that face +z
pub fn write(b: &mut Kit, at: Affine3A, text: &str, size: f32, pen: f32, depth: f32) {
    let scale = size / 1.4;
    let wide: f32 = text.chars().map(|c| width(c) + GAP).sum::<f32>() - GAP;
    let mut x = -wide * 0.5;
    for letter in text.chars() {
        for (points, curved) in glyph(letter) {
            let place = |p: &Vec2| (*p + Vec2::new(x, 0.0)) * scale;
            if *curved {
                let path: Vec<Vec2> = smooth(points).iter().map(place).collect();
                ribbon(b, at, &path, pen * scale, depth);
                continue;
            }
            // Straight lines overlap at their round ends, which makes a clean corner however sharp it is
            for pair in points.windows(2) {
                let path = [pair[0], pair[1]].map(|p| place(&Vec2::from(p)));
                ribbon(b, at, &path, pen * scale, depth);
            }
        }
        x += width(letter) + GAP;
    }
}
