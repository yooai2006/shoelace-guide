use super::camera::Camera;
use super::math::{vec3, Vec3};
use crate::band::BandMotion;
use crate::motion::Motion;

pub const FLOATS_PER_ARROW_VERTEX: usize = 5;
const BLUE: usize = 0;
const YELLOW: usize = 1;
const OUTLINE_COLOR: [f32; 3] = [0.09, 0.1, 0.12];
const LACE_ARROW_COLORS: [[f32; 3]; 2] = [[0.2, 0.48, 0.96], [1.0, 0.8, 0.12]];
const SIZE_SCALE: f32 = 1.3;
const OUTLINE_WIDTH: f32 = 2.5 * SIZE_SCALE;
const SHAFT_LENGTH: f32 = 20.0 * SIZE_SCALE;
const SHAFT_HALF_WIDTH: f32 = 4.5 * SIZE_SCALE;
const HEAD_LENGTH: f32 = 15.0 * SIZE_SCALE;
const HEAD_HALF_WIDTH: f32 = 11.0 * SIZE_SCALE;
const HIDDEN_AFTER_PROGRESS: f32 = 0.95;
const TIP_VELOCITY_WINDOW: f32 = 0.04;
const MINIMUM_TIP_SPEED_IN_PIXELS: f32 = 0.5;
const PATH_DIRECTION_STEP: f32 = 0.05;
const SAMPLES_PER_SEGMENT: usize = 16;

struct Guide {
    lace: usize,
    points: &'static [[f32; 3]],
}

const RIGHT_LOOP_MADE_STEP: usize = 6;
const YELLOW_TIGHTENING_GUIDE: Guide = Guide { lace: YELLOW, points: &[[1.3, 0.95, 0.4], [2.2, 0.6, 0.4]] };
const TIGHTENING_AFTER_RIGHT_LOOP_GUIDES: &[Guide] = &[
    Guide { lace: BLUE, points: &[[-1.35, 2.6, 0.4], [-1.95, 1.9, 0.4], [-2.15, 0.9, 0.4]] },
    YELLOW_TIGHTENING_GUIDE,
];
const TIGHTENING_AFTER_LOOP_PULLED_OUT_GUIDES: &[Guide] = &[
    Guide { lace: BLUE, points: &[[-1.3, 0.95, 0.4], [-2.2, 0.6, 0.4]] },
    YELLOW_TIGHTENING_GUIDE,
];

fn guides_of(step: usize, tightening_step: usize) -> &'static [Guide] {
    if step == tightening_step {
        return match tightening_step - 1 {
            RIGHT_LOOP_MADE_STEP => TIGHTENING_AFTER_RIGHT_LOOP_GUIDES,
            _ => TIGHTENING_AFTER_LOOP_PULLED_OUT_GUIDES,
        };
    }
    match step {
        2 => &[Guide { lace: BLUE, points: &[[1.0, 0.7, 0.3], [0.8, 2.0, 0.3], [0.8, 2.95, 0.3]] }],
        3 => &[Guide { lace: YELLOW, points: &[[-1.9, 0.9, 0.3], [-1.4, 2.3, 0.3], [0.0, 3.0, 0.3], [1.7, 2.95, 0.3]] }],
        4 => &[Guide { lace: YELLOW, points: &[[1.7, 2.6, 0.4], [1.8, 1.6, 0.8], [0.6, 1.0, 0.7], [-1.2, 0.35, 0.5]] }],
        5 => &[Guide { lace: YELLOW, points: &[[-0.5, 1.2, 0.4], [0.3, 0.85, 0.4]] }],
        6 => &[Guide { lace: YELLOW, points: &[[0.6, 0.82, 0.3], [2.2, 0.82, 0.3]] }],
        7 => &[Guide { lace: BLUE, points: &[[-1.1, 2.9, 0.3], [-1.8, 2.0, 0.3], [-1.35, 1.1, 0.3], [-0.4, 1.0, 0.3]] }],
        8 => &[Guide { lace: BLUE, points: &[[-0.3, 1.0, 0.5], [-2.2, 0.98, 0.5]] }],
        _ => &[],
    }
}

struct Screen<'a> {
    camera: &'a Camera,
    css_size: [f32; 2],
}

impl Screen<'_> {
    fn pixels(&self, point: Vec3) -> [f32; 2] {
        let [x, y] = self.camera.view_projection.project(point);
        [x * self.css_size[0] / 2.0, y * self.css_size[1] / 2.0]
    }

    fn push_arrow_between(&self, vertices: &mut Vec<f32>, lace: usize, center: Vec3, from: Vec3, to: Vec3, minimum_speed: f32) {
        let (from, to) = (self.pixels(from), self.pixels(to));
        let velocity = [to[0] - from[0], to[1] - from[1]];
        let speed = velocity[0].hypot(velocity[1]);
        if speed < minimum_speed {
            return;
        }
        let direction = [velocity[0] / speed, velocity[1] / speed];
        for (inflation, color) in [(OUTLINE_WIDTH, OUTLINE_COLOR), (0.0, LACE_ARROW_COLORS[lace])] {
            push_arrow(vertices, self.pixels(center), direction, inflation, color, self.css_size);
        }
    }
}

pub fn tie_vertices(motion: &BandMotion, step: usize, progress: f32, camera: &Camera, css_size: [f32; 2]) -> Vec<f32> {
    let mut vertices = Vec::new();
    if progress > HIDDEN_AFTER_PROGRESS {
        return vertices;
    }
    let guide = motion.guide(step, progress);
    let center = Vec3::from(guide.position);
    let ahead = center + Vec3::from(guide.direction) * PATH_DIRECTION_STEP;
    Screen { camera, css_size }.push_arrow_between(&mut vertices, guide.strand, center, center, ahead, 0.0);
    vertices
}

pub fn lace_vertices(motion: &Motion, step: usize, progress: f32, camera: &Camera, css_size: [f32; 2]) -> Vec<f32> {
    let mut vertices = Vec::new();
    if progress > HIDDEN_AFTER_PROGRESS {
        return vertices;
    }
    let screen = Screen { camera, css_size };
    if step == 1 {
        let here = motion.sample(step, progress);
        let before = motion.sample(step, progress - TIP_VELOCITY_WINDOW);
        let after = motion.sample(step, progress + TIP_VELOCITY_WINDOW);
        let tip = motion.point_count() - 1;
        for lace in [BLUE, YELLOW] {
            let [x, y, _] = here[lace][tip];
            if x.abs() <= 2.3 && (-1.2..=3.0).contains(&y) {
                let (center, from, to) = (here[lace][tip].into(), before[lace][tip].into(), after[lace][tip].into());
                screen.push_arrow_between(&mut vertices, lace, center, from, to, MINIMUM_TIP_SPEED_IN_PIXELS);
            }
        }
    }
    let eased = progress * progress * (3.0 - 2.0 * progress);
    for guide in guides_of(step, motion.step_count()) {
        let (center, tangent) = along_smooth_path(guide.points, eased);
        screen.push_arrow_between(&mut vertices, guide.lace, center, center, center + tangent * PATH_DIRECTION_STEP, 0.0);
    }
    vertices
}

fn along_smooth_path(points: &[[f32; 3]], fraction: f32) -> (Vec3, Vec3) {
    let controls: Vec<Vec3> = points.iter().map(|&p| p.into()).collect();
    let last = controls.len() - 1;
    let mut path = vec![controls[0]];
    for index in 0..last {
        let start = controls[index];
        let end = controls[index + 1];
        let before = if index == 0 { start * 2.0 - end } else { controls[index - 1] };
        let after = if index + 1 == last { end * 2.0 - start } else { controls[index + 2] };
        for sample in 1..=SAMPLES_PER_SEGMENT {
            let t = sample as f32 / SAMPLES_PER_SEGMENT as f32;
            let linear = end - before;
            let square = before * 2.0 - start * 5.0 + end * 4.0 - after;
            let cube = start * 3.0 - before - end * 3.0 + after;
            path.push((start * 2.0 + linear * t + square * (t * t) + cube * (t * t * t)) * 0.5);
        }
    }
    let total: f32 = path.windows(2).map(|pair| (pair[1] - pair[0]).length()).sum();
    let mut remaining = total * fraction.clamp(0.0, 1.0);
    for pair in path.windows(2) {
        let segment = pair[1] - pair[0];
        let length = segment.length();
        if remaining <= length && length > 0.0 {
            return (pair[0] + segment * (remaining / length), segment * (1.0 / length));
        }
        remaining -= length;
    }
    let end = path[path.len() - 1];
    (end, (end - path[path.len() - 2]).normalized_or(vec3(1.0, 0.0, 0.0)))
}

fn push_arrow(
    vertices: &mut Vec<f32>,
    center: [f32; 2],
    direction: [f32; 2],
    inflation: f32,
    color: [f32; 3],
    css_size: [f32; 2],
) {
    let half_length = (SHAFT_LENGTH + HEAD_LENGTH) / 2.0;
    let tail = -half_length - inflation;
    let neck = -half_length + SHAFT_LENGTH - inflation;
    let tip = half_length + inflation * 1.8;
    let shaft = SHAFT_HALF_WIDTH + inflation;
    let head = HEAD_HALF_WIDTH + inflation * 1.6;
    let outline = [
        [tail, -shaft], [neck + inflation, -shaft], [neck + inflation, shaft],
        [tail, -shaft], [neck + inflation, shaft], [tail, shaft],
        [neck, -head], [tip, 0.0], [neck, head],
    ];
    for [along, across] in outline {
        let x = center[0] + direction[0] * along - direction[1] * across;
        let y = center[1] + direction[1] * along + direction[0] * across;
        vertices.extend_from_slice(&[x * 2.0 / css_size[0], y * 2.0 / css_size[1]]);
        vertices.extend_from_slice(&color);
    }
}
