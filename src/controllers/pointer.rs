use macroquad::prelude::*;

use crate::controllers::manager::{ControlerManager, ControllerButtonState, ControllerEvent};
use crate::controllers::mapping::{ControllerAxisAction, ControllerButtonAction};

const CURSOR_SPEED: f32 = 720.0;
const CAMERA_SPEED: f32 = 520.0;
const KEYBOARD_CAMERA_SPEED: f32 = 440.0;
const BUTTON_ZOOM_STEP: f32 = 1.0;

#[derive(Debug, Clone, Copy, Default)]
pub struct PointerControls {
    pub primary_pressed: bool,
    pub secondary_down: bool,
    pub cancel_pressed: bool,
    pub next_phase_pressed: bool,
    pub zoom_delta: f32,
    pub scroll_delta: f32,
    pub camera_delta: Vec2,
    pub ui_nav: Vec2,
}

#[derive(Debug, Clone, Copy)]
pub struct PointerFrame {
    pub position: Vec2,
    pub controls: PointerControls,
}

pub struct Pointer {
    position: Vec2,
    controller_manager: ControlerManager,
    cursor_axis: Vec2,
    camera_axis: Vec2,
    queued_controls: PointerControls,
    pub mouse_enabled: bool,
    pub controller_enabled: bool,
    pub keyboard_enabled: bool,
}

impl Pointer {
    pub fn new() -> Self {
        let (mx, my) = mouse_position();
        Self {
            position: vec2(mx, my),
            controller_manager: ControlerManager::new(),
            cursor_axis: Vec2::ZERO,
            camera_axis: Vec2::ZERO,
            queued_controls: PointerControls::default(),
            mouse_enabled: true,
            controller_enabled: true,
            keyboard_enabled: true,
        }
    }

    pub fn controller_manager_mut(&mut self) -> &mut ControlerManager {
        &mut self.controller_manager
    }
    //Actualizar , actúa como listener 
    pub fn update(&mut self) -> PointerFrame {
        let mut controls = PointerControls::default();
        
        if self.controller_enabled {
            self.collect_controller_events();
            controls = self.queued_controls;
            self.queued_controls = PointerControls::default();
        }

        if self.mouse_enabled {
            self.update_from_mouse(&mut controls);
        }

        if self.keyboard_enabled {
            self.update_from_keyboard(&mut controls);
        }

        //la posición del puntero se superpone , dea del ratón o del mando
        let dt = get_frame_time();
        self.position += self.cursor_axis * CURSOR_SPEED * dt;
        self.position.x = self.position.x.clamp(0.0, screen_width());
        self.position.y = self.position.y.clamp(0.0, screen_height());

        controls.camera_delta += self.camera_axis * CAMERA_SPEED * dt;

        PointerFrame {
            position: self.position,
            controls,
        }
    }
    ///Actualizar desde el ratón 
    fn update_from_mouse(&mut self, controls: &mut PointerControls) {
        let (mx, my) = mouse_position();
        let mouse_position = vec2(mx, my);
        let mouse_delta = mouse_delta_position();
        if mouse_delta.length_squared() > 0.0 {
            self.position = mouse_position;
        }

        controls.primary_pressed |= is_mouse_button_pressed(MouseButton::Left);
        controls.secondary_down |= is_mouse_button_down(MouseButton::Right);
        if controls.secondary_down {
            controls.camera_delta += mouse_delta;
        }

        let (_, wheel_y) = mouse_wheel();
        controls.scroll_delta += wheel_y;
        controls.zoom_delta += wheel_y;
    }
    ///Actualizar controles desde el teclado igual
    fn update_from_keyboard(&self, controls: &mut PointerControls) {
        controls.primary_pressed |= is_key_pressed(KeyCode::Enter);
        controls.cancel_pressed |= is_key_pressed(KeyCode::Escape);
        controls.next_phase_pressed |= is_key_pressed(KeyCode::Space);

        let mut camera = Vec2::ZERO;
        if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) {
            camera.x += 1.0;
        }
        if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) {
            camera.x -= 1.0;
        }
        if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) {
            camera.y += 1.0;
        }
        if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) {
            camera.y -= 1.0;
        }
        if camera.length_squared() > 1.0 {
            camera = camera.normalize();
        }
        controls.camera_delta += camera * KEYBOARD_CAMERA_SPEED * get_frame_time();

        if is_key_pressed(KeyCode::Q) || is_key_pressed(KeyCode::Minus) {
            controls.zoom_delta -= BUTTON_ZOOM_STEP;
        }
        if is_key_pressed(KeyCode::E) || is_key_pressed(KeyCode::Equal) {
            controls.zoom_delta += BUTTON_ZOOM_STEP;
        }
    }

    fn collect_controller_events(&mut self) {
        while let Some(event) = self.controller_manager.listener() {
            match event {
                ControllerEvent::Button { action, state, .. } => {
                    self.apply_controller_button(action, state);
                }
                ControllerEvent::Axis { action, value, .. } => {
                    self.apply_controller_axis(action, value);
                }
                ControllerEvent::Connected(_) | ControllerEvent::Disconnected { .. } => {}
                ControllerEvent::RawButton { .. } | ControllerEvent::RawAxis { .. } => {}
            }
        }
    }
    ///Acciones de los mandos
    fn apply_controller_button(
        &mut self,
        action: ControllerButtonAction,
        state: ControllerButtonState,
    ) {
        let pressed = matches!(
            state,
            ControllerButtonState::Pressed | ControllerButtonState::Repeated
        );
        if !pressed {
            return;
        }
        //Pasar de teclado a controles , así se unifica todo en la misma clase , simplificando mucho el programa
        match action {
            ControllerButtonAction::Confirm => {
                self.queued_controls.primary_pressed = true;
            }
            ControllerButtonAction::Cancel => {
                self.queued_controls.cancel_pressed = true;
            }
            ControllerButtonAction::SelectAssetUp => {
                self.queued_controls.ui_nav.y -= 1.0;
            }
            ControllerButtonAction::SelectAssetDown => {
                self.queued_controls.ui_nav.y += 1.0;
            }
            ControllerButtonAction::SelectAssetLeft => {
                self.queued_controls.ui_nav.x -= 1.0;
            }
            ControllerButtonAction::SelectAssetRight => {
                self.queued_controls.ui_nav.x += 1.0;
            }
            ControllerButtonAction::NextPhase => {
                self.queued_controls.next_phase_pressed = true;
            }
            ControllerButtonAction::ZoomIn => {
                self.queued_controls.zoom_delta += BUTTON_ZOOM_STEP;
            }
            ControllerButtonAction::ZoomOut => {
                self.queued_controls.zoom_delta -= BUTTON_ZOOM_STEP;
            }
        }
    }

    fn apply_controller_axis(&mut self, action: ControllerAxisAction, value: f32) {
        match action {
            ControllerAxisAction::MoveCursorX => self.cursor_axis.x = value,
            ControllerAxisAction::MoveCursorY => self.cursor_axis.y = value,
            ControllerAxisAction::MoveCameraX => self.camera_axis.x = value,
            ControllerAxisAction::MoveCameraY => self.camera_axis.y = value,
        }
    }
}

impl Default for Pointer {
    fn default() -> Self {
        Self::new()
    }
}
