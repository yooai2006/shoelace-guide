use berluti::motion::Motion;
use std::sync::OnceLock;

const SAMPLES: usize = 300;
const ALLOWED_OVERLAP_RATIO: f32 = 0.05;
const BEND_ARC_IN_DIAMETERS: f32 = 2.3;

type Point = [f32; 3];
type Laces = [Vec<Point>; 2];

fn berluti() -> &'static Motion {
    static MOTION: OnceLock<Motion> = OnceLock::new();
    MOTION.get_or_init(|| Motion::parse(include_bytes!("../assets/berluti.bin")).unwrap())
}

fn standard() -> &'static Motion {
    static MOTION: OnceLock<Motion> = OnceLock::new();
    MOTION.get_or_init(|| Motion::parse(include_bytes!("../assets/standard.bin")).unwrap())
}

fn knots() -> [(&'static str, &'static Motion); 2] {
    [("standard", standard()), ("berluti", berluti())]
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
fn along(p: Point, d: Point, t: f32) -> Point {
    [p[0] + d[0] * t, p[1] + d[1] * t, p[2] + d[2] * t]
}
fn on_screen(p: Point) -> bool {
    p[0].abs() < 3.5 && p[1] > -2.5 && p[1] < 3.5
}

fn segment_distance(p: Point, p_end: Point, q: Point, q_end: Point) -> f32 {
    let (u, v, w) = (sub(p_end, p), sub(q_end, q), sub(p, q));
    let (a, b, c, d, e) = (dot(u, u), dot(u, v), dot(v, v), dot(u, w), dot(v, w));
    let denominator = a * c - b * b;
    let mut s = if denominator > 1e-9 { ((b * e - c * d) / denominator).clamp(0.0, 1.0) } else { 0.0 };
    let t = if c > 1e-9 { ((b * s + e) / c).clamp(0.0, 1.0) } else { 0.0 };
    if a > 1e-9 {
        s = ((b * t - d) / a).clamp(0.0, 1.0);
    }
    length(sub(along(p, u, s), along(q, v, t)))
}

fn arc(lace: &[Point]) -> Vec<f32> {
    let mut total = 0.0;
    let mut result = vec![0.0];
    for pair in lace.windows(2) {
        total += length(sub(pair[1], pair[0]));
        result.push(total);
    }
    result
}

fn closest_approach(laces: &Laces, diameter: f32) -> (f32, String) {
    let arcs = [arc(&laces[0]), arc(&laces[1])];
    let mut closest = (f32::MAX, String::new());
    for (first, second) in [(0, 0), (0, 1), (1, 1)] {
        for i in 0..laces[first].len() - 1 {
            let (a, a_end) = (laces[first][i], laces[first][i + 1]);
            if !on_screen(a) {
                continue;
            }
            let start = if first == second { i + 1 } else { 0 };
            for j in start..laces[second].len() - 1 {
                let (b, b_end) = (laces[second][j], laces[second][j + 1]);
                let reach = diameter + length(sub(a_end, a)) + length(sub(b_end, b));
                if (a[0] - b[0]).abs() > reach || (a[1] - b[1]).abs() > reach {
                    continue;
                }
                if first == second && arcs[first][j] - arcs[first][i + 1] < BEND_ARC_IN_DIAMETERS * diameter {
                    continue;
                }
                let gap = segment_distance(a, a_end, b, b_end);
                if gap < closest.0 {
                    closest = (gap, format!("lace {first} point {i} / lace {second} point {j} at {a:.2?}"));
                }
            }
        }
    }
    closest
}

fn front_crossings(laces: &Laces) -> [String; 2] {
    let mut found: [Vec<(f32, &str)>; 2] = [vec![], vec![]];
    for (first, second) in [(0, 0), (0, 1), (1, 1)] {
        for i in 0..laces[first].len() - 1 {
            let start = if first == second { i + 3 } else { 0 };
            for j in start..laces[second].len() - 1 {
                let (a, b) = (laces[first][i], laces[second][j]);
                let (u, v) = (sub(laces[first][i + 1], a), sub(laces[second][j + 1], b));
                let w = sub(b, a);
                let denominator = u[0] * v[1] - u[1] * v[0];
                if denominator == 0.0 {
                    continue;
                }
                let s = (w[0] * v[1] - w[1] * v[0]) / denominator;
                let t = (w[0] * u[1] - w[1] * u[0]) / denominator;
                if !(0.0..1.0).contains(&s) || !(0.0..1.0).contains(&t) {
                    continue;
                }
                let first_is_over = a[2] + u[2] * s > b[2] + v[2] * t;
                let label = |over: bool, other: usize| match (over, first == second, other) {
                    (true, true, _) => "Os",
                    (false, true, _) => "Us",
                    (true, _, 0) => "Ob",
                    (true, _, _) => "Oy",
                    (false, _, 0) => "Ub",
                    (false, _, _) => "Uy",
                };
                found[first].push((i as f32 + s, label(first_is_over, second)));
                found[second].push((j as f32 + t, label(!first_is_over, first)));
            }
        }
    }
    found.map(|mut crossings| {
        crossings.sort_by(|a, b| a.0.total_cmp(&b.0));
        crossings.iter().map(|c| c.1).collect::<Vec<_>>().join(" ")
    })
}

#[test]
fn each_knot_has_its_own_step_count() {
    assert_eq!(standard().step_count(), 7);
    assert_eq!(berluti().step_count(), 9);
}

#[test]
fn crossings_match_reference_before_tightening() {
    let expected = [
        ["Oy Uy Oy", "Ub Ob Ub"],
        ["Oy Uy Oy", "Ub Ob Ub"],
        ["Oy Uy Oy Oy Oy", "Ub Ob Ub Ub Ub"],
        ["Oy Uy Oy Uy Oy Oy Uy", "Ub Ob Ub Us Ub Ub Ob Ob Os"],
        ["Oy Uy Oy Uy Oy Oy Uy", "Ub Ob Ub Us Ub Ub Ob Ob Os"],
        ["Oy Uy Oy Oy Oy Uy Oy Oy Uy Oy Oy", "Ub Ob Ub Us Ub Ub Ob Ob Ub Ub Ub Ub Os"],
        ["Oy Uy Oy Oy Oy Uy Oy Uy Uy Oy Uy Oy Oy", "Ub Ob Ub Us Ob Ob Ub Ub Ob Ob Ub Ub Ub Ub Os"],
        [
            "Oy Uy Oy Oy Oy Uy Oy Uy Os Oy Oy Us Uy Oy Uy Oy Oy",
            "Ub Ob Ub Us Ub Ub Ob Ob Ub Ub Ob Ob Ub Ub Ub Ub Os",
        ],
    ];
    for (index, codes) in expected.iter().enumerate() {
        for (name, motion) in knots() {
            if index + 1 < motion.step_count() {
                assert_eq!(front_crossings(&motion.sample(index + 1, 1.0)), *codes, "{name} step {}", index + 1);
            }
        }
    }
}

fn assert_no_overlap(motion: &Motion, steps: std::ops::RangeInclusive<usize>) {
    let diameter = 2.0 * motion.radius();
    let mut failures = vec![];
    for step in steps {
        let mut closest = f32::MAX;
        for sample in 0..=SAMPLES {
            let t = sample as f32 / SAMPLES as f32;
            let (gap, place) = closest_approach(&motion.sample(step, t), diameter);
            closest = closest.min(gap);
            if gap < diameter * (1.0 - ALLOWED_OVERLAP_RATIO) {
                failures.push(format!("step {step} t {t:.3} gap {:.3}d {place}", gap / diameter));
            }
        }
        println!("step {step}: closest {:.3} diameters", closest / diameter);
    }
    assert!(failures.is_empty(), "{} samples: {:?}", failures.len(), &failures[..failures.len().min(12)]);
}

#[test]
fn laces_never_overlap_in_steps_one_to_three() {
    assert_no_overlap(berluti(), 1..=3);
}
#[test]
fn laces_never_overlap_in_steps_four_to_six() {
    assert_no_overlap(berluti(), 4..=6);
}
#[test]
fn laces_never_overlap_in_steps_seven_to_nine() {
    assert_no_overlap(berluti(), 7..=9);
}
#[test]
fn laces_never_overlap_in_standard_steps_one_to_four() {
    assert_no_overlap(standard(), 1..=4);
}
#[test]
fn laces_never_overlap_in_standard_steps_five_to_seven() {
    assert_no_overlap(standard(), 5..=7);
}

#[test]
fn laces_never_jump_through_each_other() {
    for (_, motion) in knots() {
        assert_no_jump(motion);
    }
}

fn assert_no_jump(motion: &Motion) {
    let radius = motion.radius();
    let samples = 1200;
    for step in 2..=motion.step_count() {
        let mut previous = motion.sample(step, 0.0);
        for sample in 1..=samples {
            let current = motion.sample(step, sample as f32 / samples as f32);
            for lace in 0..2 {
                for (before, after) in previous[lace].iter().zip(&current[lace]) {
                    if on_screen(*before) && on_screen(*after) {
                        let moved = length(sub(*after, *before));
                        assert!(moved < radius, "step {step} sample {sample} moved {moved}");
                    }
                }
            }
            previous = current;
        }
    }
}

#[test]
fn every_step_starts_where_the_previous_step_ended() {
    for (_, motion) in knots() {
        assert_continuous(motion);
    }
}

fn assert_continuous(motion: &Motion) {
    for step in 2..=motion.step_count() {
        let end = motion.sample(step - 1, 1.0);
        let start = motion.sample(step, 0.0);
        for lace in 0..2 {
            for (a, b) in end[lace].iter().zip(&start[lace]) {
                if on_screen(*a) {
                    assert!(length(sub(*a, *b)) < 0.02, "step {step} lace {lace} gap {}", length(sub(*a, *b)));
                }
            }
        }
    }
}

fn assert_compact_bow(motion: &Motion) {
    let [blue, yellow] = motion.sample(motion.step_count(), 1.0);
    let left = blue.iter().filter(|p| p[1] > 0.0).map(|p| p[0]).fold(f32::MAX, f32::min);
    let right = yellow.iter().filter(|p| p[1] > 0.0).map(|p| p[0]).fold(f32::MIN, f32::max);
    let top = blue.iter().chain(&yellow).map(|p| p[1]).fold(f32::MIN, f32::max);
    assert!(left < -1.5, "blue loop reaches {left}");
    assert!(right > 1.5, "yellow loop reaches {right}");
    assert!(top < 1.0, "knot height {top}");
}

#[test]
fn final_knots_are_compact_with_one_loop_on_each_side() {
    assert_compact_bow(standard());
    assert_compact_bow(berluti());
}

#[test]
fn damaged_motion_files_are_rejected() {
    let bytes = include_bytes!("../assets/standard.bin");
    assert!(Motion::parse(&[]).is_err());
    assert!(Motion::parse(&bytes[..bytes.len() - 2]).is_err());
    let mut wrong_magic = bytes.to_vec();
    wrong_magic[0] = b'X';
    assert!(Motion::parse(&wrong_magic).is_err());
}
