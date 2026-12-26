use super::flight::{Flight, GRAVITY, SPEED};
use super::generate::generate;
use super::stream::edges;
use super::{Course, Flavor, Lane, PropKind, STEP};
use glam::Vec3;

const LEVELS: std::ops::RangeInclusive<u32> = 1..=40;

fn ends(lane: &Lane) -> (super::Frame, super::Frame) {
    (lane.frames[0], lane.frames[lane.frames.len() - 1])
}

fn joins(course: &Course) -> impl Iterator<Item = (usize, usize, f32)> + '_ {
    course.lanes.iter().enumerate().filter(|(_, l)| !l.jump).flat_map(|(i, l)| l.exits.iter().map(move |e| (i, e.lane, e.offset)))
}

#[test]
fn surfaces_meet_at_every_join() {
    for level in LEVELS {
        let course = generate(level);
        for (from, to, offset) in joins(&course) {
            let (a, b) = (ends(&course.lanes[from]).1, ends(&course.lanes[to]).0);
            let narrow = a.half_width().min(b.half_width());
            let middle = if a.half_width() > b.half_width() { 0.0 } else { -offset };
            assert!(a.tangent.dot(b.tangent) > 0.99999, "level {level} lane {from} to {to} kinks {} {}", a.tangent, b.tangent);
            for i in 0..=40 {
                let x = (i as f32 / 20.0 - 1.0) * (narrow - 0.02);
                let (xa, xb) = if middle == 0.0 { (x + offset, x) } else { (x, x + middle) };
                let gap = a.point(xa).distance(b.point(xb));
                assert!(gap < 0.03, "level {level} lane {from} to {to} is {gap} m apart at {x}");
            }
        }
    }
}

#[test]
fn passes_keep_clear_of_each_other() {
    for level in LEVELS {
        let course = generate(level);
        let mut slices = Vec::new();
        for lane in &course.lanes {
            for (i, f) in lane.frames.iter().enumerate().step_by(3) {
                let rims = [f.point(-9.0), f.point(9.0)];
                let (low, high) = (f.pos.y - 0.6, rims[0].y.max(rims[1].y));
                slices.push((f.pos, f.half_width(), low, high, lane.start + i as f32 * lane.scale));
            }
        }
        for (i, a) in slices.iter().enumerate() {
            for b in &slices[..i] {
                let plan = (a.0 - b.0).with_y(0.0).length();
                let same = course.loops.iter().any(|l| {
                    let middle = course.lanes[l.lane].start + (l.from + l.to()) * 0.5;
                    [a.4, b.4].iter().all(|at| (at - middle).abs() < 88.0)
                });
                if (a.4 - b.4).abs() < 60.0 || plan > a.1 + b.1 || same {
                    continue;
                }
                let between = (a.2 - b.3).max(b.2 - a.3);
                assert!(between > 9.0, "level {level} passes itself {between} m apart at {} and {}", a.4, b.4);
            }
        }
    }
}

#[test]
fn branches_do_not_touch() {
    for level in LEVELS {
        let course = generate(level);
        for trunk in course.lanes.iter().filter(|l| l.exits.len() > 1) {
            let paths: Vec<Vec<_>> = trunk
                .exits
                .iter()
                .map(|e| {
                    let mut frames = course.lanes[e.lane].frames.clone();
                    if course.lanes[e.lane].jump {
                        frames.extend(&course.lanes[course.lanes[e.lane].exits[0].lane].frames);
                    }
                    frames
                })
                .collect();
            for pair in paths.windows(2) {
                for a in &pair[0][30..pair[0].len() - 30] {
                    for b in &pair[1][30..pair[1].len() - 30] {
                        let apart = (a.pos - b.pos).with_y(0.0).length() - a.half_width() - b.half_width();
                        assert!(apart > 0.5, "level {level} branches are {apart} m apart");
                    }
                }
            }
        }
    }
}

#[test]
fn bends_are_smooth_and_wide() {
    for level in LEVELS {
        let course = generate(level);
        for (n, lane) in course.lanes.iter().enumerate() {
            let looped = |i: usize| course.loops.iter().any(|l| l.lane == n && i as f32 > l.from - 2.0 && (i as f32) < l.to() + 1.0);
            let turns: Vec<Vec3> = lane.frames.windows(2).map(|p| (p[1].tangent - p[0].tangent) / STEP).collect();
            for (i, t) in turns.iter().enumerate() {
                let tightest = if looped(i) { 7.5 } else { 27.0 };
                assert!(1.0 / t.length().max(1e-5) > tightest, "level {level} lane {n} bends to {} m at {i}", 1.0 / t.length());
            }
            for (i, p) in turns.windows(2).enumerate() {
                assert!(p[0].distance(p[1]) < if looped(i) { 0.014 } else { 0.009 }, "level {level} lane {n} kinks at {i} of {} by {}", turns.len(), p[0].distance(p[1]));
            }
            for (i, p) in lane.frames.windows(2).enumerate() {
                assert!(p[0].right.dot(p[1].right) > 0.9955, "level {level} lane {n} twists at {i}");
                assert!((p[0].pos.distance(p[1].pos) - STEP).abs() < 0.01, "level {level} lane {n} has uneven steps at {i}");
            }
        }
    }
}

#[test]
fn water_runs_on_through_joins_and_stays_in() {
    for level in LEVELS {
        let course = generate(level);
        for (n, lane) in course.lanes.iter().enumerate() {
            assert_eq!(lane.stream.len(), lane.frames.len());
            for (i, (f, water)) in lane.frames.iter().zip(&lane.stream).enumerate() {
                let what = format!("level {level} lane {n} at {i}: {water:?} of {}", f.half_width());
                assert!(water.x.abs() + water.half < f.half_width() - 0.2, "over the rim, {what}");
                assert!((0.3..0.9).contains(&(water.half / f.half_width())), "too thin or wide, {what}");
                let edges: Vec<[f32; 2]> = edges(f, *water).collect();
                assert!(edges.iter().all(|e| e[0] < e[1]) && edges.windows(2).all(|p| p[0][1] <= p[1][0] + 0.001), "tangled, {what}");
            }
            for (i, p) in lane.stream.windows(2).enumerate() {
                let slide = (lane.frames[i + 1].half_width() - lane.frames[i].half_width()).abs();
                let (across, wider) = ((p[1].x - p[0].x).abs(), (p[1].half - p[0].half).abs());
                assert!(across < 0.25 && wider < slide + 0.15, "level {level} lane {n} jumps {across} and {wider} m at {i}");
            }
        }
        for (from, to, offset) in joins(&course) {
            let (a, b) = (&course.lanes[from], &course.lanes[to]);
            let near = |lane: &Lane, s: f32, x: f32, by: f32| {
                let edges = edges(&lane.frame(s), lane.stream(s)).map(|e| e.map(|e| e + by));
                edges.min_by(|p, q| (p[0] + p[1] - 2.0 * x).abs().total_cmp(&(q[0] + q[1] - 2.0 * x).abs())).unwrap()
            };
            let (before, after) = if a.exits.len() > 1 {
                (near(a, a.len(), offset, 0.0), near(b, 0.0, offset, offset))
            } else {
                (near(a, a.len(), 0.0, 0.0), near(b, 0.0, -offset, offset))
            };
            assert!((0..2).all(|i| (before[i] - after[i]).abs() < 0.03), "level {level} lane {from} to {to}: {before:?} meets {after:?}");
        }
    }
}

#[test]
fn water_climbs_the_outside_of_bends_and_swings_back() {
    let (mut bends, mut climbed, mut swung) = (0, 0, 0);
    for level in LEVELS {
        for lane in generate(level).lanes.iter().filter(|l| l.flavor == Flavor::Trunk) {
            let turn = |i: usize| (lane.frames[i + 1].tangent - lane.frames[i - 1].tangent).dot(lane.frames[i].right) * 0.5;
            // Well into a long tight bend, and past the end of one that runs out straight
            for i in 40..lane.frames.len() - 60 {
                let side = turn(i).signum();
                if (i - 35..=i).all(|j| turn(j) * side > 0.02) {
                    bends += 1;
                    let f = &lane.frames[i];
                    climbed += (lane.stream[i].x * -side > (f.half_width() - lane.stream[i].half) * 0.5) as usize;
                }
                if turn(i - 20) * side > 0.02 && (i..i + 40).all(|j| turn(j).abs() < 0.002) {
                    swung += lane.stream[i..i + 40].iter().any(|w| w.x * side > 0.03) as usize;
                }
            }
        }
    }
    assert!(bends > 500 && climbed as f32 > bends as f32 * 0.9, "climbed in {climbed} of {bends} slices of bends");
    assert!(swung > 0, "never swung back");
}

#[test]
fn riders_land_on_the_next_lane() {
    for level in LEVELS {
        let course = generate(level);
        for (n, lane) in course.lanes.iter().enumerate().filter(|(_, l)| l.jump) {
            let lip = ends(lane).1;
            let pitch = lip.tangent.y.asin().to_degrees();
            assert!((19.0..=28.5).contains(&pitch), "level {level} lane {n} ramp is {pitch} degrees");
            let mut pos = lip.pos + lip.up * 0.45;
            let mut vel = lip.tangent * SPEED;
            let Some(exit) = lane.exits.first() else {
                while pos.y > 0.0 {
                    vel.y -= GRAVITY * 0.01;
                    pos += vel * 0.01;
                }
                assert!((14.0..=20.0).contains(&lip.pos.y), "level {level} ends {} m up", lip.pos.y);
                assert!(pos.distance(course.pool) < 1.0, "level {level} misses its pool by {}", pos.distance(course.pool));
                continue;
            };
            if course.bounce_after(n).is_some() {
                continue;
            }
            let next = &course.lanes[exit.lane];
            let gap = (next.frames[0].pos - lip.pos).with_y(0.0).length();
            assert!((25.0..=45.0).contains(&gap) && next.frames[0].pos.y < lip.pos.y - 0.5, "level {level} gap {gap}");
            let landed = (0..400).find_map(|_| {
                vel.y -= GRAVITY * 0.01;
                pos += vel * 0.01;
                let (spot, height) = course.over(exit.lane, pos, 0.0);
                (height < 0.45 && spot.s >= 0.0).then_some(spot)
            });
            let spot = landed.expect("a rider misses the next lane");
            assert!((6.0..=15.0).contains(&spot.s) && spot.x.abs() < 0.5, "level {level} lands at {spot:?}");
        }
    }
}

#[test]
fn levels_are_the_right_size() {
    for level in LEVELS {
        let course = generate(level);
        let (jumps, forks) = (course.lanes.iter().filter(|l| l.jump).count(), course.lanes.iter().filter(|l| l.exits.len() > 1).count());
        println!(
            "{level}: {:.0} m, {} jumps, {forks} forks, top {:.0}, {} stars, {} props, {} boosts, {} leaps",
            course.length, jumps, course.lanes[0].frames[0].pos.y, course.stars.len(), course.props.len(), course.boosts.len(), course.leaps.len()
        );
        assert!(course.leaps.len() > 1, "level {level} has {} leaps", course.leaps.len());
        assert!((1250.0..=1950.0).contains(&course.length), "level {level} is {} m", course.length);
        assert!((1..=3).contains(&forks));
        assert!((90..=220).contains(&course.stars.len()), "level {level} has {} stars", course.stars.len());
        assert!((70..=160).contains(&course.props.len()), "level {level} has {} props", course.props.len());
        let lowest = course.lanes.iter().flat_map(|l| &l.frames).map(|f| f.pos.y).fold(f32::MAX, f32::min);
        assert!(lowest > 7.0, "level {level} dips to {lowest}");
        let end = Flight::off(course.lanes.last().unwrap()).at(0.0);
        assert!(course.lanes[0].frames[0].pos.y > end.y + 60.0);
    }
}

#[test]
fn props_keep_out_of_the_way() {
    for level in LEVELS {
        let course = generate(level);
        let standing: Vec<_> = course.props.iter().filter(|p| p.kind != PropKind::Balloon).collect();
        for p in &standing {
            let (lane, s) = (&course.lanes[p.spot.lane], p.spot.s);
            let f = course.frame(p.spot);
            assert!(s >= 0.0 && s <= lane.len() && p.spot.x.abs() < f.half_width() - 0.5, "level {level} {p:?} is off the slide");
            assert!(p.spot.lane > 0 || s > 60.0, "level {level} {p:?} is in the way of the start");
            let pushed = course.bounce_after(p.spot.lane).is_some();
            assert!(!lane.jump || pushed || s < lane.len() - 25.0, "level {level} {p:?} is on a ramp");
            assert!(f.ridge <= 0.0, "level {level} {p:?} is on a divider");

            let mut taken: Vec<(f32, f32)> = standing
                .iter()
                .filter(|o| o.spot.lane == p.spot.lane && (o.spot.s - s).abs() < 2.0)
                .map(|o| (o.spot.x - o.kind.size().0 * 0.5, o.spot.x + o.kind.size().0 * 0.5))
                .collect();
            taken.sort_by(|a, b| a.0.total_cmp(&b.0));
            let edge = f.half_width() - 0.6;
            let (mut open, mut from) = (0.0_f32, -edge);
            for (a, b) in taken {
                open = open.max(a - from);
                from = from.max(b);
            }
            open = open.max(edge - from);
            assert!(open > 1.7, "level {level} leaves only {open} m past {p:?}");
        }
        for star in &course.stars {
            let nearest = course.props.iter().map(|p| p.pos.distance(star.pos)).fold(f32::MAX, f32::min);
            assert!(nearest > 1.0, "level {level} has a star in a prop");
        }
    }
}

// Five seconds at racing speed is the longest wait
#[test]
fn something_is_always_coming() {
    for level in LEVELS {
        let course = generate(level);
        for choice in 0..3 {
            let mut seen = vec![0.0];
            let mut at = Some(0);
            while let Some(n) = at {
                let lane = &course.lanes[n];
                let spots = course.stars.iter().map(|s| s.spot).chain(course.props.iter().map(|p| p.spot)).chain(course.boosts.iter().copied());
                seen.extend(spots.filter(|s| s.lane == n).map(|s| course.distance(s)));
                seen.push(lane.start + lane.len() * lane.scale);
                at = lane.exits.get(choice.min(lane.exits.len().max(1) - 1)).map(|e| e.lane);
            }
            seen.sort_by(f32::total_cmp);
            let wait = seen.windows(2).map(|p| p[1] - p[0]).fold(0.0, f32::max);
            assert!(wait < 5.0 * SPEED, "level {level} has nothing for {wait} m");
        }
    }
}
