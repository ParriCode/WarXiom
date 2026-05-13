#![allow(dead_code)]

use gilrs::{Axis, Button, ev::Code};

pub const MOVE_CURSOR_X: Axis = Axis::LeftStickX;
pub const MOVE_CURSOR_Y: Axis = Axis::LeftStickY;

pub const MOVE_CAMERA_X: Axis = Axis::RightStickX;
pub const MOVE_CAMERA_Y: Axis = Axis::RightStickY;

pub const SELECT_ASSET_UP: Button = Button::DPadUp;
pub const SELECT_ASSET_DOWN: Button = Button::DPadDown;
pub const SELECT_ASSET_LEFT: Button = Button::DPadLeft;
pub const SELECT_ASSET_RIGHT: Button = Button::DPadRight;

pub const CONFIRM: Button = Button::East;
pub const CANCEL: Button = Button::South;
pub const NEXT_PHASE: Button = Button::Start;
pub const RADIAL_MENU: Button = Button::West;

pub const ZOOM_IN: Button = Button::RightTrigger;
pub const ZOOM_OUT: Button = Button::LeftTrigger;

pub const STICK_DEADZONE: f32 = 0.20;

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
pub struct ButtonBinding {
    pub button: Button,
    pub code: Option<Code>,
}

impl ButtonBinding {
    pub fn new(button: Button, code: Code) -> Self {
        Self {
            button,
            code: Some(code),
        }
    }

    pub fn from_button(button: Button) -> Self {
        Self {
            button,
            code: button.to_nec(),
        }
    }

    pub fn matches(self, button: Button, code: Code) -> bool {
        if let Some(binding_code) = self.code {
            return binding_code == code;
        }

        self.button != Button::Unknown && self.button == button
    }

    pub fn matches_binding(self, other: Self) -> bool {
        if let Some(other_code) = other.code {
            return self.matches(other.button, other_code);
        }

        self.button != Button::Unknown && self.button == other.button
    }

    pub fn label(self) -> String {
        match self.code {
            Some(code) if self.button == Button::Unknown => {
                format!("Unknown code {}", code.into_u32())
            }
            Some(code) => format!("{:?} code {}", self.button, code.into_u32()),
            None => format!("{:?}", self.button),
        }
    }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
pub enum ControllerButtonAction {
    Confirm,
    Cancel,
    SelectAssetUp,
    SelectAssetDown,
    SelectAssetLeft,
    SelectAssetRight,
    NextPhase,
    RadialMenu,
    ZoomIn,
    ZoomOut,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
pub enum ControllerAxisAction {
    MoveCursorX,
    MoveCursorY,
    MoveCameraX,
    MoveCameraY,
}

#[derive(Debug, Clone, Copy)]
pub struct ControllerMapping {
    pub move_cursor_x: Axis,
    pub move_cursor_y: Axis,
    pub move_camera_x: Axis,
    pub move_camera_y: Axis,
    pub select_asset_up: ButtonBinding,
    pub select_asset_down: ButtonBinding,
    pub select_asset_left: ButtonBinding,
    pub select_asset_right: ButtonBinding,
    pub confirm: ButtonBinding,
    pub cancel: ButtonBinding,
    pub next_phase: ButtonBinding,
    pub radial_menu: ButtonBinding,
    pub zoom_in: ButtonBinding,
    pub zoom_out: ButtonBinding,
    pub stick_deadzone: f32,
    pub invert_left_stick_y: bool,
    pub invert_right_stick_y: bool,
}

impl Default for ControllerMapping {
    fn default() -> Self {
        Self {
            move_cursor_x: MOVE_CURSOR_X,
            move_cursor_y: MOVE_CURSOR_Y,
            move_camera_x: MOVE_CAMERA_X,
            move_camera_y: MOVE_CAMERA_Y,
            select_asset_up: ButtonBinding::from_button(SELECT_ASSET_UP),
            select_asset_down: ButtonBinding::from_button(SELECT_ASSET_DOWN),
            select_asset_left: ButtonBinding::from_button(SELECT_ASSET_LEFT),
            select_asset_right: ButtonBinding::from_button(SELECT_ASSET_RIGHT),
            confirm: ButtonBinding::from_button(CONFIRM),
            cancel: ButtonBinding::from_button(CANCEL),
            next_phase: ButtonBinding::from_button(NEXT_PHASE),
            radial_menu: ButtonBinding::from_button(RADIAL_MENU),
            zoom_in: ButtonBinding::from_button(ZOOM_IN),
            zoom_out: ButtonBinding::from_button(ZOOM_OUT),
            stick_deadzone: STICK_DEADZONE,
            invert_left_stick_y: false,
            invert_right_stick_y: false,
        }
    }
}

impl ControllerMapping {
    pub const BUTTON_ACTIONS: [ControllerButtonAction; 10] = [
        ControllerButtonAction::Confirm,
        ControllerButtonAction::Cancel,
        ControllerButtonAction::SelectAssetUp,
        ControllerButtonAction::SelectAssetDown,
        ControllerButtonAction::SelectAssetLeft,
        ControllerButtonAction::SelectAssetRight,
        ControllerButtonAction::NextPhase,
        ControllerButtonAction::RadialMenu,
        ControllerButtonAction::ZoomIn,
        ControllerButtonAction::ZoomOut,
    ];

    pub const AXIS_ACTIONS: [ControllerAxisAction; 4] = [
        ControllerAxisAction::MoveCursorX,
        ControllerAxisAction::MoveCursorY,
        ControllerAxisAction::MoveCameraX,
        ControllerAxisAction::MoveCameraY,
    ];

    pub fn button_for(&self, action: ControllerButtonAction) -> Button {
        self.button_binding_for(action).button
    }

    pub fn button_binding_for(&self, action: ControllerButtonAction) -> ButtonBinding {
        match action {
            ControllerButtonAction::Confirm => self.confirm,
            ControllerButtonAction::Cancel => self.cancel,
            ControllerButtonAction::SelectAssetUp => self.select_asset_up,
            ControllerButtonAction::SelectAssetDown => self.select_asset_down,
            ControllerButtonAction::SelectAssetLeft => self.select_asset_left,
            ControllerButtonAction::SelectAssetRight => self.select_asset_right,
            ControllerButtonAction::NextPhase => self.next_phase,
            ControllerButtonAction::RadialMenu => self.radial_menu,
            ControllerButtonAction::ZoomIn => self.zoom_in,
            ControllerButtonAction::ZoomOut => self.zoom_out,
        }
    }

    pub fn axis_for(&self, action: ControllerAxisAction) -> Axis {
        match action {
            ControllerAxisAction::MoveCursorX => self.move_cursor_x,
            ControllerAxisAction::MoveCursorY => self.move_cursor_y,
            ControllerAxisAction::MoveCameraX => self.move_camera_x,
            ControllerAxisAction::MoveCameraY => self.move_camera_y,
        }
    }

    pub fn set_button(&mut self, action: ControllerButtonAction, button: Button) {
        self.set_button_binding(action, ButtonBinding::from_button(button));
    }

    pub fn set_button_binding(&mut self, action: ControllerButtonAction, binding: ButtonBinding) {
        match action {
            ControllerButtonAction::Confirm => self.confirm = binding,
            ControllerButtonAction::Cancel => self.cancel = binding,
            ControllerButtonAction::SelectAssetUp => self.select_asset_up = binding,
            ControllerButtonAction::SelectAssetDown => self.select_asset_down = binding,
            ControllerButtonAction::SelectAssetLeft => self.select_asset_left = binding,
            ControllerButtonAction::SelectAssetRight => self.select_asset_right = binding,
            ControllerButtonAction::NextPhase => self.next_phase = binding,
            ControllerButtonAction::RadialMenu => self.radial_menu = binding,
            ControllerButtonAction::ZoomIn => self.zoom_in = binding,
            ControllerButtonAction::ZoomOut => self.zoom_out = binding,
        }
    }

    pub fn set_axis(&mut self, action: ControllerAxisAction, axis: Axis) {
        match action {
            ControllerAxisAction::MoveCursorX => self.move_cursor_x = axis,
            ControllerAxisAction::MoveCursorY => self.move_cursor_y = axis,
            ControllerAxisAction::MoveCameraX => self.move_camera_x = axis,
            ControllerAxisAction::MoveCameraY => self.move_camera_y = axis,
        }
    }

    pub fn set_deadzone(&mut self, deadzone: f32) {
        self.stick_deadzone = deadzone.clamp(0.0, 1.0);
    }

    pub fn set_invert_left_stick_y(&mut self, inverted: bool) {
        self.invert_left_stick_y = inverted;
    }

    pub fn set_invert_right_stick_y(&mut self, inverted: bool) {
        self.invert_right_stick_y = inverted;
    }

    pub fn button_action(&self, button: Button, code: Code) -> Option<ControllerButtonAction> {
        if self.confirm.matches(button, code) {
            Some(ControllerButtonAction::Confirm)
        } else if self.cancel.matches(button, code) {
            Some(ControllerButtonAction::Cancel)
        } else if self.select_asset_up.matches(button, code) {
            Some(ControllerButtonAction::SelectAssetUp)
        } else if self.select_asset_down.matches(button, code) {
            Some(ControllerButtonAction::SelectAssetDown)
        } else if self.select_asset_left.matches(button, code) {
            Some(ControllerButtonAction::SelectAssetLeft)
        } else if self.select_asset_right.matches(button, code) {
            Some(ControllerButtonAction::SelectAssetRight)
        } else if self.next_phase.matches(button, code) {
            Some(ControllerButtonAction::NextPhase)
        } else if self.radial_menu.matches(button, code) {
            Some(ControllerButtonAction::RadialMenu)
        } else if self.zoom_in.matches(button, code) {
            Some(ControllerButtonAction::ZoomIn)
        } else if self.zoom_out.matches(button, code) {
            Some(ControllerButtonAction::ZoomOut)
        } else {
            None
        }
    }

    pub fn axis_action(&self, axis: Axis) -> Option<ControllerAxisAction> {
        if axis == self.move_cursor_x {
            Some(ControllerAxisAction::MoveCursorX)
        } else if axis == self.move_cursor_y {
            Some(ControllerAxisAction::MoveCursorY)
        } else if axis == self.move_camera_x {
            Some(ControllerAxisAction::MoveCameraX)
        } else if axis == self.move_camera_y {
            Some(ControllerAxisAction::MoveCameraY)
        } else {
            None
        }
    }

    pub fn apply_axis_options(&self, action: ControllerAxisAction, value: f32) -> f32 {
        match action {
            ControllerAxisAction::MoveCursorY if self.invert_left_stick_y => -value,
            ControllerAxisAction::MoveCameraY if self.invert_right_stick_y => -value,
            _ => value,
        }
    }
}

impl ControllerButtonAction {
    pub fn label(self) -> &'static str {
        match self {
            Self::Confirm => "Confirmar",
            Self::Cancel => "Cancelar",
            Self::SelectAssetUp => "Seleccionar pieza arriba",
            Self::SelectAssetDown => "Seleccionar pieza abajo",
            Self::SelectAssetLeft => "Seleccionar pieza izquierda",
            Self::SelectAssetRight => "Seleccionar pieza derecha",
            Self::NextPhase => "Avanzar fase",
            Self::RadialMenu => "Menu radial",
            Self::ZoomIn => "Acercar camara",
            Self::ZoomOut => "Alejar camara",
        }
    }
}

impl ControllerAxisAction {
    pub fn label(self) -> &'static str {
        match self {
            Self::MoveCursorX => "Mover cursor X",
            Self::MoveCursorY => "Mover cursor Y",
            Self::MoveCameraX => "Mover camara X",
            Self::MoveCameraY => "Mover camara Y",
        }
    }
}
