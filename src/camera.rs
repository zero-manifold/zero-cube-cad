//! Orbital 3D CAD camera with smooth view presets (ISO, Top, Front, Right).

use glam::{Mat4, Quat, Vec3};

#[derive(Debug, Clone, Copy)]
pub struct OrbitCamera {
    pub target: Vec3,
    pub distance: f32,
    pub yaw: f32,
    pub pitch: f32,
    pub roll: f32,
    pub fov_y_radians: f32,
}

impl Default for OrbitCamera {
    fn default() -> Self {
        Self::iso()
    }
}

impl OrbitCamera {
    pub fn iso() -> Self {
        Self {
            target: Vec3::ZERO,
            distance: 45.0,
            yaw: std::f32::consts::FRAC_PI_4,
            pitch: 0.55,
            roll: 0.0,
            fov_y_radians: 42.0_f32.to_radians(),
        }
    }

    pub fn set_top(&mut self) {
        self.yaw = 0.0;
        self.pitch = 1.54;
        self.roll = 0.0;
    }

    pub fn set_front(&mut self) {
        self.yaw = 0.0;
        self.pitch = 0.0;
        self.roll = 0.0;
    }

    pub fn set_right(&mut self) {
        self.yaw = std::f32::consts::FRAC_PI_2;
        self.pitch = 0.0;
        self.roll = 0.0;
    }

    pub fn set_back(&mut self) {
        self.yaw = std::f32::consts::PI;
        self.pitch = 0.0;
        self.roll = 0.0;
    }

    pub fn set_left(&mut self) {
        self.yaw = -std::f32::consts::FRAC_PI_2;
        self.pitch = 0.0;
        self.roll = 0.0;
    }

    pub fn set_iso(&mut self) {
        self.yaw = std::f32::consts::FRAC_PI_4;
        self.pitch = 0.55;
        self.roll = 0.0;
    }

    pub fn roll_by(&mut self, delta_radians: f32) {
        self.roll = (self.roll + delta_radians).rem_euclid(std::f32::consts::TAU);
    }

    pub fn reset(&mut self) {
        *self = Self::iso();
    }

    /// Projects a world-space unit axis into 2D screen offsets `(right, -up)` for the XYZ triad.
    pub fn project_axis_2d(&self, axis: Vec3) -> [f32; 2] {
        let eye = self.eye();
        let forward = (self.target - eye).normalize_or_zero();
        let right = forward.cross(Vec3::Z).normalize_or_zero();
        let up = right.cross(forward).normalize_or_zero();
        [axis.dot(right), -axis.dot(up)]
    }

    pub fn orbit(&mut self, delta_yaw: f32, delta_pitch: f32) {
        self.yaw += delta_yaw;
        self.pitch = (self.pitch + delta_pitch).clamp(-1.54, 1.54);
    }

    pub fn pan(&mut self, dx: f32, dy: f32) {
        let eye = self.eye();
        let forward = (self.target - eye).normalize_or_zero();
        let right = forward.cross(Vec3::Z).normalize_or_zero();
        let up = right.cross(forward).normalize_or_zero();
        let scale = self.distance * 0.0015;
        self.target += (-right * dx + up * dy) * scale;
    }

    pub fn zoom(&mut self, factor: f32) {
        self.distance = (self.distance * factor).clamp(2.0, 2000.0);
    }

    pub fn eye(&self) -> Vec3 {
        let cp = self.pitch.cos();
        let sp = self.pitch.sin();
        let cy = self.yaw.cos();
        let sy = self.yaw.sin();
        // Z-up right-handed CAD convention.
        let offset = Vec3::new(cp * sy, -cp * cy, sp) * self.distance;
        self.target + offset
    }

    pub fn view_proj(&self, aspect: f32) -> Mat4 {
        let eye = self.eye();
        let forward = (self.target - eye).normalize_or_zero();
        let up = if self.roll.abs() > 1e-5 {
            Quat::from_axis_angle(forward, self.roll) * Vec3::Z
        } else {
            Vec3::Z
        };
        let view = Mat4::look_at_rh(eye, self.target, up);
        let proj = Mat4::perspective_rh(self.fov_y_radians, aspect.max(0.01), 0.1, 5000.0);
        proj * view
    }

    /// Projects a 3D world point into 2D screen coordinates inside `rect`.
    pub fn project_world(
        &self,
        world: Vec3,
        rect: eframe::egui::Rect,
    ) -> Option<eframe::egui::Pos2> {
        let aspect = (rect.width() / rect.height().max(1.0)).max(0.01);
        let clip = self.view_proj(aspect) * world.extend(1.0);
        if clip.w <= 1e-4 {
            return None;
        }
        let ndc = clip.truncate() / clip.w;
        if ndc.z < -1.0 || ndc.z > 1.5 {
            return None;
        }
        let x = rect.left() + (ndc.x * 0.5 + 0.5) * rect.width();
        let y = rect.top() + (0.5 - ndc.y * 0.5) * rect.height();
        Some(eframe::egui::pos2(x, y))
    }
}
