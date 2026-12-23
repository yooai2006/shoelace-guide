use berluti::band::{BandMotion, BandPoint};
use std::sync::OnceLock;

const SAMPLES: usize = 360;
const MINIMUM_GAP_IN_THICKNESSES: f32 = 0.95;
const FOLD_ARC: f32 = 0.75;
const WIDE: usize = 0;
const NARROW: usize = 1;

type Point = [f32; 3];
type Strands = [Vec<BandPoint>; 2];

fn tie() -> &'static BandMotion {
    static MOTION: OnceLock<BandMotion> = OnceLock::new();
    MOTION.get_or_init(|| BandMotion::parse(include_bytes!("../assets/four-in-hand.bin")).unwrap())
}

fn sub(a: Point, b: Point) -> Point {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn dot(a: Point, b: Point) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn length(a: Point) -> f32 {
    dot(a, a).sqrt()
}
fn cross(a: Point, b: Point) -> Point {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn scaled(a: Point, s: f32) -> Point {
    [a[0] * s, a[1] * s, a[2] * s]
}
fn on_screen(p: Point) -> bool {
    p[1] > -8.0 && p[1] < 5.0
}

fn arcs(strand: &[BandPoint]) -> Vec<f32> {
    let mut total = 0.0;
    let mut result = vec![0.0];
    for pair in strand.windows(2) {
        total += length(sub(pair[1].center, pair[0].center));
        result.push(total);
    }
    result
}

fn closest_layers(strands: &Strands) -> (f32, String) {
    let arcs = [arcs(&strands[0]), arcs(&strands[1])];
    let mut closest = (f32::MAX, String::new());
    for (sheet_index, sheet) in strands.iter().enumerate() {
        for (j, pair) in sheet.windows(2).enumerate() {
            let origin = pair[0].center;
            let step = sub(pair[1].center, origin);
            let spacing = length(step);
            let half_width = length(pair[0].half_across);
            if !on_screen(origin) || spacing < 1e-4 || half_width < 0.02 {
                continue;
            }
            let tangent = scaled(step, 1.0 / spacing);
            let across = scaled(pair[0].half_across, 1.0 / half_width);
            let normal = cross(tangent, across);
            for (other_index, other) in strands.iter().enumerate() {
                for (i, point) in other.iter().enumerate() {
                    if other_index == sheet_index && (arcs[sheet_index][i] - arcs[sheet_index][j]).abs() < FOLD_ARC {
                        continue;
                    }
                    let offset = sub(point.center, origin);
                    if offset.iter().any(|value| value.abs() > 1.2) {
                        continue;
                    }
                    for side in [-1.0, -0.5, 0.0, 0.5, 1.0] {
                        let half = scaled(point.half_across, side);
                        let probe = [offset[0] + half[0], offset[1] + half[1], offset[2] + half[2]];
                        let along = dot(probe, tangent);
                        if along < -0.02 || along > spacing + 0.02 || dot(probe, across).abs() > half_width {
                            continue;
                        }
                        let gap = dot(probe, normal).abs();
                        if gap < closest.0 {
                            closest = (gap, format!("strand {other_index} point {i} / strand {sheet_index} point {j}"));
                        }
                    }
                }
            }
        }
    }
    closest
}

fn assert_no_contact(step: usize) {
    let motion = tie();
    let mut tightest = f32::MAX;
    for sample in 0..=SAMPLES {
        let t = sample as f32 / SAMPLES as f32;
        let (gap, place) = closest_layers(&motion.sample(step, t));
        let gap = gap / motion.thickness();
        tightest = tightest.min(gap);
        assert!(gap >= MINIMUM_GAP_IN_THICKNESSES, "step {step} t {t:.3} gap {gap:.2} thicknesses {place}");
    }
    println!("step {step}: closest {tightest:.2} thicknesses");
}

#[test]
fn cloth_never_touches_itself_while_crossing_and_wrapping() {
    (1..=4).for_each(assert_no_contact);
}
#[test]
fn cloth_never_touches_itself_while_going_up_through_the_neck_loop() {
    assert_no_contact(5);
}
#[test]
fn cloth_never_touches_itself_while_going_down_through_the_front_loop() {
    assert_no_contact(6);
}
#[test]
fn cloth_never_touches_itself_while_tightening() {
    assert_no_contact(7);
}

const COLLAR_FRONT: f32 = 0.17;
const FIRST_POINT_PAST_THE_NECK: usize = 80;

#[test]
fn raised_cloth_stays_in_front_of_the_collar() {
    let motion = tie();
    for step in [5, 6] {
        for sample in 0..=SAMPLES {
            let t = sample as f32 / SAMPLES as f32;
            for (index, point) in motion.sample(step, t)[WIDE].iter().enumerate().skip(FIRST_POINT_PAST_THE_NECK) {
                let [_, y, z] = point.center;
                assert!(!(2.9..4.3).contains(&y) || z > COLLAR_FRONT + motion.thickness(), "step {step} t {t:.3} point {index} y {y} z {z}");
            }
        }
    }
}

fn layers_from_front(strands: &Strands, x: f32, y: f32) -> String {
    let mut layers: Vec<(f32, char)> = vec![];
    for (strand, points) in strands.iter().enumerate() {
        let mut hits: Vec<f32> = vec![];
        for pair in points.windows(2) {
            let corner = |p: &BandPoint, side: f32| {
                let half = scaled(p.half_across, side);
                [p.center[0] + half[0], p.center[1] + half[1], p.center[2] + half[2]]
            };
            let quad = [corner(&pair[0], -1.0), corner(&pair[0], 1.0), corner(&pair[1], 1.0), corner(&pair[1], -1.0)];
            for [a, b, c] in [[quad[0], quad[1], quad[2]], [quad[0], quad[2], quad[3]]] {
                let (u, v) = (sub(b, a), sub(c, a));
                let area = u[0] * v[1] - u[1] * v[0];
                if area.abs() < 1e-9 {
                    continue;
                }
                let (dx, dy) = (x - a[0], y - a[1]);
                let s = (dx * v[1] - dy * v[0]) / area;
                let t = (u[0] * dy - u[1] * dx) / area;
                if s >= 0.0 && t >= 0.0 && s + t <= 1.0 {
                    hits.push(a[2] + u[2] * s + v[2] * t);
                }
            }
        }
        hits.sort_by(f32::total_cmp);
        hits.dedup_by(|a, b| (*a - *b).abs() < 0.02);
        layers.extend(hits.into_iter().map(|z| (z, if strand == WIDE { 'W' } else { 'n' })));
    }
    layers.sort_by(|a, b| b.0.total_cmp(&a.0));
    layers.into_iter().map(|(_, name)| name).collect()
}

#[test]
fn layers_follow_the_four_in_hand_order() {
    let motion = tie();
    let end = |step| motion.sample(step, 1.0);
    assert_eq!(layers_from_front(&end(1), 0.0, 1.0), "", "both ends hang apart");
    assert_eq!(layers_from_front(&end(2), 0.0, 1.0), "Wn", "wide end crosses in front");
    assert_eq!(layers_from_front(&end(3), 0.0, 0.65), "nW", "wide end passes behind");
    assert_eq!(layers_from_front(&end(4), 0.0, 0.65), "WnW", "wide end crosses the front again");
    assert_eq!(layers_from_front(&end(5), 0.0, 1.55), "W", "wide end rises behind the neck opening");
    assert_eq!(layers_from_front(&end(6), 0.0, 0.65), "WWnW", "wide end goes down under the front loop");
    assert_eq!(layers_from_front(&end(7), 0.0, 2.45), "WWnW", "the tight knot keeps the same order");
    assert_eq!(layers_from_front(&end(7), 0.0, 0.5), "Wn", "narrow end hides behind the wide end");
}

#[test]
fn every_step_starts_where_the_previous_step_ended() {
    let motion = tie();
    for step in 2..=motion.step_count() {
        let (end, start) = (motion.sample(step - 1, 1.0), motion.sample(step, 0.0));
        for strand in [WIDE, NARROW] {
            for (a, b) in end[strand].iter().zip(&start[strand]) {
                let moved = length(sub(a.center, b.center)).max(length(sub(a.half_across, b.half_across)));
                assert!(!on_screen(a.center) || moved < 0.05, "step {step} strand {strand} jumps {moved}");
            }
        }
        for (a, b) in motion.view(step - 1, 1.0).iter().zip(motion.view(step, 0.0)) {
            assert!((a - b).abs() < 1e-4, "step {step} view jumps");
        }
    }
}

#[test]
fn finished_tie_has_a_wedge_knot_and_covers_the_narrow_end() {
    let end = tie().sample(tie().step_count(), 1.0);
    let lowest = |strand: usize| end[strand].iter().map(|p| p.center[1]).fold(f32::MAX, f32::min);
    assert!(lowest(WIDE) < lowest(NARROW), "wide {} narrow {}", lowest(WIDE), lowest(NARROW));
    let half_width_at = |y: f32| {
        end[WIDE]
            .iter()
            .flat_map(|p| [-1.0f32, 1.0].map(|side| [p.center[0] + side * p.half_across[0], p.center[1] + side * p.half_across[1]]))
            .filter(|p| (p[1] - y).abs() < 0.08 && p[0].abs() < 0.8)
            .map(|p| p[0].abs())
            .fold(0.0, f32::max)
    };
    let (top, bottom) = (half_width_at(2.88), half_width_at(2.32));
    assert!(top > bottom + 0.05, "knot top {top} bottom {bottom}");
}

#[test]
fn damaged_band_files_are_rejected() {
    let bytes = include_bytes!("../assets/four-in-hand.bin");
    assert!(BandMotion::parse(&[]).is_err());
    assert!(BandMotion::parse(&bytes[..bytes.len() - 2]).is_err());
    assert!(BandMotion::parse(include_bytes!("../assets/standard.bin")).is_err());
}
