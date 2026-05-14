use macroquad::prelude::*;

use crate::controllers::manager::{ControlerManager, ControllerButtonState, ControllerEvent};
use crate::controllers::mapping::{ControllerAxisAction, ControllerButtonAction};

const CURSOR_SPEED: f32 = 720.0;
const CAMERA_SPEED: f32 = 4.0;
const KEYBOARD_CAMERA_SPEED: f32 = 440.0;
const BUTTON_ZOOM_STEP: f32 = 0.3;
const HELD_BUTTON_ZOOM_SPEED: f32 = 8.0;
const HELD_SELECTOR_INITIAL_DELAY: f32 = 0.26;
const HELD_SELECTOR_REPEAT_DELAY: f32 = 0.12;

#[derive(Debug, Clone, Copy, Default)]
pub struct PointerControls {
    pub primary_pressed: bool,
    pub ui_confirm_pressed: bool,
    pub secondary_down: bool,
    pub cancel_pressed: bool,
    pub next_phase_pressed: bool,
    pub zoom_delta: f32,
    pub scroll_delta: f32,
    pub camera_delta: Vec2,
    pub ui_nav: Vec2,
    pub selector_nav: Vec2,
    pub radial_menu_pressed: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct PointerFrame {
    pub position: Vec2,
    pub controls: PointerControls,
    pub is_free: bool,
    pub radial_menu_open: bool,
    pub radial_selection_index: usize,
}

pub struct Pointer {
    position: Vec2,
    controller_manager: ControlerManager,
    cursor_axis: Vec2,
    camera_axis: Vec2,
    cursor_nav_axis: Vec2,
    active_button_actions: Vec<ControllerButtonAction>,
    queued_controls: PointerControls,
    held_selector_nav: Vec2,
    held_selector_repeat_timer: f32,
    pub is_free: bool,
    pub radial_menu_open: bool,
    radial_selection_index: usize,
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
            cursor_nav_axis: Vec2::ZERO,
            active_button_actions: Vec::new(),
            queued_controls: PointerControls::default(),
            held_selector_nav: Vec2::ZERO,
            held_selector_repeat_timer: 0.0,
            is_free: true,
            radial_menu_open: false,
            radial_selection_index: 0,
            mouse_enabled: true,
            controller_enabled: true,
            keyboard_enabled: true,
        }
    }

    pub fn controller_manager_mut(&mut self) -> &mut ControlerManager {
        &mut self.controller_manager
    }

    pub fn set_position(&mut self, position: Vec2) {
        self.position = vec2(
            position.x.clamp(0.0, screen_width()),
            position.y.clamp(0.0, screen_height()),
        );
    }

    pub fn radial_selection_index(&self) -> usize {
        self.radial_selection_index
    }

    pub fn set_radial_selection_index(&mut self, index: usize, len: usize) {
        self.radial_selection_index = if len == 0 { 0 } else { index.min(len - 1) };
    }

    pub fn close_radial_menu(&mut self) {
        self.radial_menu_open = false;
        self.radial_selection_index = 0;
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
        if self.controller_enabled {
            self.update_held_controller_buttons(&mut controls, dt);
        }

        if self.cursor_axis.length_squared() > 0.0 {
            self.is_free = true;
            self.radial_menu_open = false;
        }
        if controls.ui_nav == Vec2::ZERO {
            self.update_stick_ui_nav(&mut controls);
        }
        self.set_position(self.position + self.cursor_axis * CURSOR_SPEED * dt);

        controls.camera_delta += self.camera_axis * CAMERA_SPEED * dt;

        PointerFrame {
            position: self.position,
            controls,
            is_free: self.is_free,
            radial_menu_open: self.radial_menu_open,
            radial_selection_index: self.radial_selection_index,
        }
    }
    ///Actualizar desde el ratón
    fn update_from_mouse(&mut self, controls: &mut PointerControls) {
        let (mx, my) = mouse_position();
        let mouse_position = vec2(mx, my);
        let mouse_delta = mouse_delta_position();
        if mouse_delta.length_squared() > 0.0 {
            self.position = mouse_position;
            self.is_free = true;
            self.radial_menu_open = false;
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
        if is_key_pressed(KeyCode::Enter) {
            controls.primary_pressed = true;
            controls.ui_confirm_pressed = true;
        }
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
        match state {
            ControllerButtonState::Released => {
                self.active_button_actions
                    .retain(|active_action| *active_action != action);
                if Self::selector_nav_direction(action).is_some() {
                    self.reset_held_selector_repeat();
                }
                return;
            }
            ControllerButtonState::Pressed | ControllerButtonState::Repeated => {
                if self.active_button_actions.contains(&action) {
                    return;
                }
                self.active_button_actions.push(action);
            }
        }

        //Pasar de teclado a controles , así se unifica todo en la misma clase , simplificando mucho el programa
        match action {
            ControllerButtonAction::Confirm => {
                self.queued_controls.primary_pressed = true;
                self.queued_controls.ui_confirm_pressed = true;
            }
            ControllerButtonAction::Cancel => {
                self.queued_controls.cancel_pressed = true;
            }
            ControllerButtonAction::SelectAssetUp => {
                self.queue_selector_nav(vec2(0.0, -1.0));
            }
            ControllerButtonAction::SelectAssetDown => {
                self.queue_selector_nav(vec2(0.0, 1.0));
            }
            ControllerButtonAction::SelectAssetLeft => {
                self.queue_selector_nav(vec2(-1.0, 0.0));
            }
            ControllerButtonAction::SelectAssetRight => {
                self.queue_selector_nav(vec2(1.0, 0.0));
            }
            ControllerButtonAction::NextPhase => {
                self.queued_controls.next_phase_pressed = true;
            }
            ControllerButtonAction::RadialMenu => {
                self.radial_menu_open = !self.radial_menu_open;
                self.radial_selection_index = 0;
                self.queued_controls.radial_menu_pressed = true;
            }
            ControllerButtonAction::ZoomIn => {
                self.queued_controls.zoom_delta += BUTTON_ZOOM_STEP;
            }
            ControllerButtonAction::ZoomOut => {
                self.queued_controls.zoom_delta -= BUTTON_ZOOM_STEP;
            }
        }
    }

    fn update_held_controller_buttons(&mut self, controls: &mut PointerControls, dt: f32) {
        let mut selector_nav = Vec2::ZERO;

        for action in self.active_button_actions.iter().copied() {
            match action {
                ControllerButtonAction::ZoomIn => {
                    controls.zoom_delta += HELD_BUTTON_ZOOM_SPEED * dt;
                }
                ControllerButtonAction::ZoomOut => {
                    controls.zoom_delta -= HELD_BUTTON_ZOOM_SPEED * dt;
                }
                _ => {
                    if let Some(direction) = Self::selector_nav_direction(action) {
                        selector_nav += direction;
                    }
                }
            }
        }

        if selector_nav.length_squared() > 1.0 {
            selector_nav = selector_nav.normalize();
        }

        if selector_nav == Vec2::ZERO || self.radial_menu_open {
            self.reset_held_selector_repeat();
            return;
        }

        if selector_nav != self.held_selector_nav {
            self.held_selector_nav = selector_nav;
            self.held_selector_repeat_timer = HELD_SELECTOR_INITIAL_DELAY;
            return;
        }

        self.held_selector_repeat_timer -= dt;
        if self.held_selector_repeat_timer > 0.0 {
            return;
        }

        self.held_selector_repeat_timer = HELD_SELECTOR_REPEAT_DELAY;
        self.is_free = false;
        controls.ui_nav += selector_nav;
        controls.selector_nav += selector_nav;
    }

    fn selector_nav_direction(action: ControllerButtonAction) -> Option<Vec2> {
        match action {
            ControllerButtonAction::SelectAssetUp => Some(vec2(0.0, -1.0)),
            ControllerButtonAction::SelectAssetDown => Some(vec2(0.0, 1.0)),
            ControllerButtonAction::SelectAssetLeft => Some(vec2(-1.0, 0.0)),
            ControllerButtonAction::SelectAssetRight => Some(vec2(1.0, 0.0)),
            _ => None,
        }
    }

    fn reset_held_selector_repeat(&mut self) {
        self.held_selector_nav = Vec2::ZERO;
        self.held_selector_repeat_timer = 0.0;
    }

    fn queue_selector_nav(&mut self, direction: Vec2) {
        self.queued_controls.ui_nav += direction;

        if self.radial_menu_open {
            return;
        }

        self.is_free = false;
        self.queued_controls.selector_nav += direction;
    }

    fn apply_controller_axis(&mut self, action: ControllerAxisAction, value: f32) {
        match action {
            ControllerAxisAction::MoveCursorX => self.cursor_axis.x = value,
            ControllerAxisAction::MoveCursorY => self.cursor_axis.y = value,
            ControllerAxisAction::MoveCameraX => self.camera_axis.x = value,
            ControllerAxisAction::MoveCameraY => self.camera_axis.y = value,
        }
    }

    fn update_stick_ui_nav(&mut self, controls: &mut PointerControls) {
        let threshold = 0.58;
        let mut nav = Vec2::ZERO;

        if self.cursor_axis.x.abs() > self.cursor_axis.y.abs()
            && self.cursor_axis.x.abs() >= threshold
        {
            nav.x = self.cursor_axis.x.signum();
        } else if self.cursor_axis.y.abs() >= threshold {
            nav.y = self.cursor_axis.y.signum();
        }

        if nav == Vec2::ZERO {
            self.cursor_nav_axis = Vec2::ZERO;
            return;
        }

        if self.cursor_nav_axis == Vec2::ZERO || self.cursor_nav_axis != nav {
            controls.ui_nav += nav;
            self.cursor_nav_axis = nav;
        }
    }
}

impl Default for Pointer {
    fn default() -> Self {
        Self::new()
    }
}
