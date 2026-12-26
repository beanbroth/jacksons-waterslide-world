use super::Frame;
use super::flight::GRAVITY;
use super::mesh::Slide;
use super::section::facets;
use super::stream::{edges, parted, thrown};
use crate::core::{Rgb, mix, ramp, wave};
use crate::render::{SlideChunk, SlideVertex, Stretch};
use glam::Vec3;

// Metres deep, and how much deeper a bend piles it up along the outside bank
const DEEP: f32 = 0.07;
pub const CREST: f32 = 0.13;
// Metres from the bank that the rounded lip and the piled up crest reach
const LIP: f32 = 0.3;
const CREST_WIDE: f32 = 1.5;
// The thinnest it gets, clear of the slide's paint
const FILM: f32 = 0.018;
// Metres of damp plastic beside it, and in from the bank to each row of corners
const DAMP: f32 = 0.45;
const BANK: [f32; 5] = [0.0, 0.06, 0.18, 0.4, 0.8];
const MIDDLE: usize = 5;
// Off the end of a ramp it falls in a sheet for so long, at this speed, drawing in to this share of its width
const FALL: f32 = 0.85;
const FALL_ROWS: usize = 9;
const FALL_SPEED: f32 = 13.0;
const FALL_WIDE: f32 = 0.7;
const OVERLAP: f32 = 0.4;
// Metres from the bank past which the shader cannot tell how far
const DEEPEST: f32 = 2.0;
// Metres it froths for where it starts, as at a landing
const SPLASH: f32 = 16.0;
// How much of that it does at the foot of a loop
const FOOT: f32 = 0.6;

// What the shader is told at each corner, packed into the vertex colour. Mirrored in ../render/shaders/water.vert
struct State {
    // Metres in from the bank, less than nothing on the damp plastic
    shore: f32,
    crest: f32,
    fall: f32,
    froth: f32,
}

impl State {
    fn packed(&self) -> Rgb {
        let share = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        Rgb([share((self.shore + 0.5) / 2.55), share(self.crest), share(self.fall), share(self.froth)])
    }
}

struct Corner {
    pos: Vec3,
    normal: Vec3,
    x: f32,
    state: State,
}

#[derive(Default)]
struct Sheet {
    verts: Vec<SlideVertex>,
    indices: Vec<u16>,
    far: Vec<u16>,
}

impl Sheet {
    fn row(&mut self, corners: &[Corner], s: f32) -> u16 {
        let first = self.verts.len() as u16;
        self.verts.extend(corners.iter().map(|c| SlideVertex::new(c.pos, c.normal, c.x, s, c.state.packed())));
        first
    }
}

fn bridge(indices: &mut Vec<u16>, first: u16, second: u16, count: usize) {
    for k in (0..count as u16).filter(|k| (*k as usize + 1) % RIBBON != 0) {
        let (a, b) = (first + k, second + k);
        indices.extend_from_slice(&[a, a + 1, b, b, a + 1, b + 1]);
    }
}

// Corners across one ribbon of water
const RIBBON: usize = 2 + 2 * BANK.len() + MIDDLE;

// Where the slide's own facets lie at `x`, so the water lies on them and not on the true curve under them
pub fn floor(facets: &[(f32, Vec3)], x: f32) -> Vec3 {
    let i = facets.partition_point(|p| p.0 < x).clamp(1, facets.len() - 1);
    let (a, b) = (facets[i - 1], facets[i]);
    a.1.lerp(b.1, ((x - a.0) / (b.0 - a.0).max(1e-4)).clamp(0.0, 1.0))
}

// One side of a ribbon
#[derive(Clone, Copy)]
struct Side {
    // 0 while it still touches the ribbon over a divider that is only starting to rise, 1 for a real bank
    bank: f32,
    // Metres of damp plastic beyond it
    damp: f32,
    // How far the bend has piled the water up here
    crest: f32,
}

impl Side {
    // Height over the slide `shore` metres in: the round lip's share of the depth, and the crest on top
    fn height(&self, shore: f32) -> (f32, f32) {
        if shore <= 0.0 {
            return (0.0, 0.0);
        }
        let dip = 1.0 - (shore / LIP).min(1.0);
        let lip = mix(1.0, (1.0 - dip * dip).sqrt(), self.bank);
        (lip, self.crest * CREST * wave((shore / CREST_WIDE).min(1.0).sqrt() * 0.5))
    }
}

// The corners across every ribbon at one slice, `s` metres along the lane
fn across(slide: &Slide, s: f32, f: &Frame) -> Vec<Corner> {
    let water = slide.lane.stream(s);
    let (facets, half, thrown, gap) = (facets(f), f.half_width(), thrown(f, water), parted(f));
    let start = if slide.open { ramp(SPLASH, 0.0, s) } else { 0.0 };
    let froth = slide.feet().map(|foot| FOOT * ramp(SPLASH, 0.0, (s - foot).abs())).fold(start, f32::max);
    let mut corners = Vec::new();
    let ribbons: Vec<[f32; 2]> = edges(f, water).collect();
    for (i, &[left, right]) in ribbons.iter().enumerate() {
        let side = |outer: bool, crest: f32| {
            if outer { Side { bank: 1.0, damp: DAMP, crest } } else { Side { bank: ramp(0.0, 0.5, gap), damp: DAMP.min(gap), crest: 0.0 } }
        };
        let sides = [side(i == 0, (-thrown).max(0.0)), side(i + 1 == ribbons.len(), thrown.max(0.0))];
        let wide = right - left;
        let height = |from: f32| {
            let ((a, b), (c, d)) = (sides[0].height(from), sides[1].height(wide - from));
            DEEP * a.min(c) + b + d
        };
        let [first, last] = [BANK[BANK.len() - 1], wide - BANK[BANK.len() - 1]];
        let ins = [-sides[0].damp]
            .into_iter()
            .chain(BANK)
            .chain((1..=MIDDLE).map(|k| mix(first, last, k as f32 / (MIDDLE + 1) as f32)))
            .chain(BANK.iter().rev().map(|b| wide - b))
            .chain([wide + sides[1].damp]);
        for from in ins {
            let x = (left + from).clamp(0.02 - half, half - 0.02);
            let (surface, slope) = (f.normal(x), (height(from + 0.05) - height(from - 0.05)) / 0.1);
            let (side, shore) = if from < wide * 0.5 { (sides[0], from) } else { (sides[1], wide - from) };
            corners.push(Corner {
                pos: floor(&facets, x) + surface * (FILM + height(from)),
                normal: (surface - f.across(x) * slope.clamp(-1.5, 1.5)).normalize_or(surface),
                x: slide.shift + x - water.x,
                state: State {
                    // Far from any bank where ribbons still touch
                    shore: if shore < 0.0 { shore } else { mix(DEEPEST, shore, side.bank) },
                    crest: side.crest * ramp(CREST_WIDE * 1.6, 0.4, shore),
                    fall: 0.0,
                    froth,
                },
            });
        }
    }
    corners
}

pub fn chunk(slide: &Slide, from: usize, to: usize) -> SlideChunk {
    let mut sheet = Sheet::default();
    let stretch = Stretch { start: slide.along(from as f32), end: slide.along(to as f32) };
    for (i, run) in slide.rows(from, to).into_iter().enumerate() {
        let mut before = None;
        // The rows a far piece keeps, by the same rule as the slide's own in ../render/thin.rs
        let mut kept: Vec<(u16, i32, f32)> = Vec::new();
        for (k, (at, f)) in run.into_iter().enumerate() {
            let mut along = slide.along(at as f32);
            let mut corners = across(slide, at as f32, &f);
            if i > 0 && k == 0 {
                // Runs have their corners in different places, so one starts under the end of the last to leave no crack
                corners.iter_mut().for_each(|c| c.pos -= f.tangent * OVERLAP);
                along -= OVERLAP * slide.lane.scale;
            }
            let row = sheet.row(&corners, along);
            if let Some(before) = before.replace(row) {
                bridge(&mut sheet.indices, before, row, corners.len());
            }
            let section = stretch.section(along);
            if !kept.iter().any(|k| k.1 == section && (k.2 - f.flat).abs() < 0.005) {
                if let Some(k) = kept.last() {
                    bridge(&mut sheet.far, k.0, row, corners.len());
                }
                kept.push((row, section, f.flat));
            }
        }
    }
    let last = slide.lane.frames.len() - 1;
    if to == last && slide.lane.jump {
        fall(slide, last, &mut sheet);
    }
    SlideChunk::new(sheet.verts, sheet.indices, sheet.far)
}

// The sheet of water that shoots off a ramp and drops
fn fall(slide: &Slide, last: usize, sheet: &mut Sheet) {
    let f = &slide.lane.frames[last];
    let mut before = None;
    for i in 0..=FALL_ROWS {
        let time = FALL * i as f32 / FALL_ROWS as f32;
        let way = f.tangent * FALL_SPEED - Vec3::Y * GRAVITY * time;
        let shift = f.tangent * FALL_SPEED * time - Vec3::Y * GRAVITY * time * time * 0.5;
        let mut corners = across(slide, last as f32, f);
        for c in &mut corners {
            let aside = (c.pos - f.pos).dot(f.right);
            c.pos += shift + f.right * aside * (mix(1.0, FALL_WIDE, time / FALL) - 1.0);
            c.normal = c.normal.reject_from(way.normalize()).normalize_or(f.up);
            c.state.fall = time / FALL;
        }
        let row = sheet.row(&corners, slide.along(last as f32) + FALL_SPEED * time);
        if let Some(before) = before.replace(row) {
            bridge(&mut sheet.indices, before, row, corners.len());
            bridge(&mut sheet.far, before, row, corners.len());
        }
    }
}
