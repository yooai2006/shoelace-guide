mod arrow;
mod camera;
mod cloth;
mod collar;
mod gl;
mod math;
mod player;
mod quality;
mod renderer;
mod scene;
mod scenery;
mod tube;

use wasm_bindgen::prelude::*;
use web_sys::HtmlCanvasElement;

use player::Player;
use quality::{AdaptiveQuality, FULL_QUALITY};
use renderer::Renderer;
use scene::Scene;

const MAX_PIXEL_RATIO: f64 = 2.0;

#[wasm_bindgen]
pub struct Viewer {
    canvas: HtmlCanvasElement,
    scene: Scene,
    player: Player,
    quality: AdaptiveQuality,
    renderer: Renderer,
    css_size: [f32; 2],
    full_size: [f64; 2],
    built_pose: Option<(usize, f32)>,
}

#[wasm_bindgen]
impl Viewer {
    #[wasm_bindgen(constructor)]
    pub fn new(canvas: HtmlCanvasElement, motion_bytes: &[u8]) -> Result<Viewer, JsValue> {
        let scene = Scene::parse(motion_bytes).map_err(|message| JsValue::from_str(&message))?;
        let renderer = Renderer::new(&canvas, &scene)?;
        Ok(Viewer {
            canvas,
            scene,
            player: Player::new(),
            quality: AdaptiveQuality::default(),
            renderer,
            css_size: [1.0, 1.0],
            full_size: [1.0, 1.0],
            built_pose: None,
        })
    }

    pub fn replace_motion(&mut self, motion_bytes: &[u8]) -> Result<(), JsValue> {
        let scene = Scene::parse(motion_bytes).map_err(|message| JsValue::from_str(&message))?;
        self.renderer.replace_geometry(&scene)?;
        self.scene = scene;
        self.player = Player::new();
        self.built_pose = None;
        Ok(())
    }

    pub fn resize(&mut self, css_width: f64, css_height: f64, pixel_ratio: f64) {
        let scale = pixel_ratio.min(MAX_PIXEL_RATIO);
        self.css_size = [css_width.max(1.0) as f32, css_height.max(1.0) as f32];
        self.full_size = [css_width * scale, css_height * scale];
    }

    pub fn quality_level(&self) -> usize {
        self.quality.level_index()
    }

    pub fn restore_quality_level(&mut self, level: usize) {
        self.quality.restore(level);
    }

    pub fn play(&mut self, step: usize, duration_ms: f64) {
        self.player.play(step, duration_ms);
        self.quality.start_playback();
    }

    pub fn show(&mut self, step: usize, progress: f32) {
        self.player.show(step, progress);
    }

    pub fn advance(&mut self, now_ms: f64) -> bool {
        if self.player.is_playing() {
            self.quality.record_frame(now_ms);
        }
        self.player.advance(now_ms);
        self.draw();
        self.player.is_playing()
    }

    pub fn draw(&mut self) {
        let pose = (self.player.step(), self.player.progress());
        if self.built_pose != Some(pose) {
            self.scene.rebuild(pose.0, pose.1);
            self.renderer.upload(&self.scene);
            self.built_pose = Some(pose);
        }
        let level = if self.player.is_playing() { self.quality.playback_level() } else { FULL_QUALITY };
        let size = self.fit_canvas(level.resolution_scale);
        let aspect = self.css_size[0] / self.css_size[1];
        let camera = self.scene.camera(aspect, pose.0, pose.1);
        let arrows = if self.player.is_playing() {
            self.scene.arrows(pose.0, pose.1, &camera, self.css_size)
        } else {
            Vec::new()
        };
        self.renderer.draw(&camera, size, level, &arrows);
    }

    fn fit_canvas(&self, resolution_scale: f64) -> [i32; 2] {
        let [width, height] = self.full_size.map(|side| (side * resolution_scale).round().max(1.0) as u32);
        if self.canvas.width() != width || self.canvas.height() != height {
            self.canvas.set_width(width);
            self.canvas.set_height(height);
        }
        [width as i32, height as i32]
    }
}
