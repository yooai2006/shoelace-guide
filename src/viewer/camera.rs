use super::math::{vec3, Mat4, Vec3};

const VERTICAL_FOV_DEGREES: f32 = 30.0;
const DOWNWARD_TILT_DEGREES: f32 = 14.0;
const VIEW_TILT_DEGREES: f32 = 5.0;
const VIEW_FRONT_DEPTH: f32 = 0.4;
const FRAMING_MARGIN: f32 = 1.03;
const FRAMED_MIN: Vec3 = vec3(-2.3, -1.2, -0.2);
const FRAMED_MAX: Vec3 = vec3(2.3, 3.0, 0.25);
const KNOT_CENTER: Vec3 = vec3(0.0, 0.5, 0.0);
const TIGHTENING_ZOOM: f32 = 0.08;

pub struct Camera {
    pub view_projection: Mat4,
    pub eye: Vec3,
}

impl Camera {
    pub fn fitting_view(aspect: f32, [center_x, center_y, half_width, half_height]: [f32; 4]) -> Camera {
        let tilt = VIEW_TILT_DEGREES.to_radians();
        let backward = vec3(0.0, tilt.sin(), tilt.cos());
        let up = backward.cross(vec3(1.0, 0.0, 0.0));
        let half_fov_tangent = (VERTICAL_FOV_DEGREES.to_radians() / 2.0).tan();
        let flat_distance = (half_width / (half_fov_tangent * aspect)).max(half_height / half_fov_tangent);
        let target = vec3(center_x, center_y, 0.0);
        let eye = target + backward * (flat_distance * FRAMING_MARGIN + VIEW_FRONT_DEPTH);
        let projection = Mat4::perspective(VERTICAL_FOV_DEGREES.to_radians(), aspect, 0.5, 200.0);
        Camera { view_projection: projection * Mat4::look_at(eye, target, up), eye }
    }

    pub fn framing(aspect: f32, is_tightening: bool, progress: f32) -> Camera {
        let tilt = DOWNWARD_TILT_DEGREES.to_radians();
        let backward = vec3(0.0, tilt.sin(), tilt.cos());
        let right = vec3(1.0, 0.0, 0.0);
        let up = backward.cross(right);
        let center = (FRAMED_MIN + FRAMED_MAX) * 0.5;
        let half_fov_tangent = (VERTICAL_FOV_DEGREES.to_radians() / 2.0).tan();

        let distance = (0..8)
            .map(|corner| {
                let pick = |bit: usize, low: f32, high: f32| if corner & bit == 0 { low } else { high };
                let offset = vec3(
                    pick(1, FRAMED_MIN.x, FRAMED_MAX.x),
                    pick(2, FRAMED_MIN.y, FRAMED_MAX.y),
                    pick(4, FRAMED_MIN.z, FRAMED_MAX.z),
                ) - center;
                let across = offset.dot(right).abs() / (half_fov_tangent * aspect);
                let vertical = offset.dot(up).abs() / half_fov_tangent;
                across.max(vertical) * FRAMING_MARGIN + offset.dot(backward)
            })
            .fold(0.0, f32::max);

        let approach = if is_tightening {progress * progress * (3.0 - 2.0 * progress) } else { 0.0 };
        let target = center + (KNOT_CENTER - center) * approach;
        let eye = target + backward * (distance * (1.0 - TIGHTENING_ZOOM * approach));
        let projection = Mat4::perspective(VERTICAL_FOV_DEGREES.to_radians(), aspect, 0.5, 200.0);
        Camera { view_projection: projection * Mat4::look_at(eye, target, up), eye }
    }
}
