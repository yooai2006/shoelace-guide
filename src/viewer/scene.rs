use super::arrow;
use super::camera::Camera;
use super::cloth::ClothMeshes;
use super::tube::LaceMeshes;
use crate::band::BandMotion;
use crate::motion::Motion;

pub enum Scene {
    Laces { motion: Motion, meshes: LaceMeshes },
    Tie { motion: BandMotion, meshes: ClothMeshes },
}

impl Scene {
    pub fn parse(bytes: &[u8]) -> Result<Scene, String> {
        if bytes.starts_with(b"BAND") {
            let motion = BandMotion::parse(bytes)?;
            let meshes = ClothMeshes::new(motion.point_count(), motion.thickness());
            Ok(Scene::Tie { motion, meshes })
        } else {
            let motion = Motion::parse(bytes)?;
            let meshes = LaceMeshes::new(motion.point_count(), motion.radius());
            Ok(Scene::Laces { motion, meshes })
        }
    }

    pub fn rebuild(&mut self, step: usize, progress: f32) {
        match self {
            Scene::Laces { motion, meshes } => meshes.rebuild(&motion.sample(step, progress)),
            Scene::Tie { motion, meshes } => meshes.rebuild(&motion.sample(step, progress)),
        }
    }

    pub fn camera(&self, aspect: f32, step: usize, progress: f32) -> Camera {
        match self {
            Scene::Laces { motion, .. } => Camera::framing(aspect, step == motion.step_count(), progress),
            Scene::Tie { motion, .. } => Camera::fitting_view(aspect, motion.view(step, progress)),
        }
    }

    pub fn arrows(&self, step: usize, progress: f32, camera: &Camera, css_size: [f32; 2]) -> Vec<f32> {
        match self {
            Scene::Laces { motion, .. } => arrow::lace_vertices(motion, step, progress, camera, css_size),
            Scene::Tie { motion, .. } => arrow::tie_vertices(motion, step, progress, camera, css_size),
        }
    }
}
