#![allow(dead_code)]

use gilrs::{Axis, Button, EventType, GamepadId, Gilrs, ev::Code};

use crate::controllers::discover::{self, ControllerInfo};
use crate::controllers::mapping::{
    ButtonBinding, ControllerAxisAction, ControllerButtonAction, ControllerMapping,
};

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum ControllerButtonState {
    Pressed,
    Released,
    Repeated,
}

#[derive(Debug, Clone)]
pub enum ControllerEvent {
    Connected(ControllerInfo),
    Disconnected {
        id: GamepadId,
    },
    Button {
        id: GamepadId,
        action: ControllerButtonAction,
        state: ControllerButtonState,
    },
    Axis {
        id: GamepadId,
        action: ControllerAxisAction,
        value: f32,
    },
    RawButton {
        id: GamepadId,
        button: Button,
        code: Code,
        state: ControllerButtonState,
    },
    RawAxis {
        id: GamepadId,
        axis: Axis,
        value: f32,
    },
}

#[derive(Debug, Clone, Copy)]
pub enum ControllerInput {
    Button {
        id: GamepadId,
        button: Button,
        code: Code,
        state: ControllerButtonState,
    },
    Axis {
        id: GamepadId,
        axis: Axis,
        value: f32,
    },
}

pub struct ControlerManager {
    gilrs: Option<Gilrs>,
    mapping: ControllerMapping,
    active_gamepad: Option<GamepadId>,
}

pub type ControllerManager = ControlerManager;

impl ControlerManager {
    pub fn new() -> Self {
        let gilrs = Gilrs::new().ok();
        let active_gamepad = gilrs
            .as_ref()
            .and_then(discover::first_connected)
            .map(|controller| controller.id);

        Self {
            gilrs,
            mapping: ControllerMapping::default(),
            active_gamepad,
        }
    }

    pub fn is_available(&self) -> bool {
        self.gilrs.is_some()
    }

    pub fn active_gamepad(&self) -> Option<GamepadId> {
        self.active_gamepad
    }

    pub fn controllers(&self) -> Vec<ControllerInfo> {
        self.gilrs
            .as_ref()
            .map(discover::discover_connected)
            .unwrap_or_default()
    }

    pub fn mapping(&self) -> ControllerMapping {
        self.mapping
    }

    pub fn set_mapping(&mut self, mapping: ControllerMapping) {
        self.mapping = mapping;
    }

    pub fn set_button(&mut self, action: ControllerButtonAction, binding: ButtonBinding) {
        self.mapping.set_button_binding(action, binding);
    }

    pub fn set_axis(&mut self, action: ControllerAxisAction, axis: Axis) {
        self.mapping.set_axis(action, axis);
    }

    pub fn set_deadzone(&mut self, deadzone: f32) {
        self.mapping.set_deadzone(deadzone);
    }

    pub fn set_invert_left_stick_y(&mut self, inverted: bool) {
        self.mapping.set_invert_left_stick_y(inverted);
    }

    pub fn set_invert_right_stick_y(&mut self, inverted: bool) {
        self.mapping.set_invert_right_stick_y(inverted);
    }

    pub fn button_action_down(&self, action: ControllerButtonAction) -> bool {
        let Some(gilrs) = self.gilrs.as_ref() else {
            return false;
        };
        let Some(id) = self.active_gamepad else {
            return false;
        };

        let gamepad = gilrs.gamepad(id);
        let binding = self.mapping.button_binding_for(action);

        if let Some(code) = binding.code {
            return gamepad.state().is_pressed(code);
        }

        binding.button != Button::Unknown && gamepad.is_pressed(binding.button)
    }

    pub fn axis_action_active(&self, action: ControllerAxisAction, threshold: f32) -> bool {
        let Some(gilrs) = self.gilrs.as_ref() else {
            return false;
        };
        let Some(id) = self.active_gamepad else {
            return false;
        };

        let axis = self.mapping.axis_for(action);
        gilrs.gamepad(id).value(axis).abs() >= threshold
    }

    //principal capturador de eventos en el juego
    pub fn listener(&mut self) -> Option<ControllerEvent> {
        loop {
            let gilrs = self.gilrs.as_mut()?;
            let event = gilrs.next_event()?;
            let id = event.id;

            match event.event {
                EventType::Connected => {
                    let info = {
                        let gamepad = gilrs.gamepad(id);
                        ControllerInfo {
                            id,
                            name: gamepad.name().to_owned(),
                            is_connected: gamepad.is_connected(),
                        }
                    };
                    self.active_gamepad = Some(id);
                    return Some(ControllerEvent::Connected(info));
                }
                EventType::Disconnected => {
                    if self.active_gamepad == Some(id) {
                        self.active_gamepad =
                            discover::first_connected(gilrs).map(|controller| controller.id);
                    }
                    return Some(ControllerEvent::Disconnected { id });
                }
                EventType::ButtonPressed(button, code) => {
                    return Some(self.button_event(
                        id,
                        button,
                        code,
                        ControllerButtonState::Pressed,
                    ));
                }
                EventType::ButtonReleased(button, code) => {
                    return Some(self.button_event(
                        id,
                        button,
                        code,
                        ControllerButtonState::Released,
                    ));
                }
                EventType::ButtonRepeated(button, code) => {
                    return Some(self.button_event(
                        id,
                        button,
                        code,
                        ControllerButtonState::Repeated,
                    ));
                }
                EventType::ButtonChanged(button, value, code) => {
                    let state = if value > 0.5 {
                        ControllerButtonState::Pressed
                    } else {
                        ControllerButtonState::Released
                    };
                    return Some(self.button_event(id, button, code, state));
                }
                EventType::AxisChanged(axis, value, _) => {
                    if let Some(event) = self.axis_event(id, axis, value) {
                        return Some(event);
                    }
                }
                _ => {}
            }
        }
    }

    pub fn capture_input(&mut self) -> Option<ControllerInput> {
        loop {
            let gilrs = self.gilrs.as_mut()?;
            let event = gilrs.next_event()?;
            let id = event.id;

            match event.event {
                EventType::Connected => {
                    self.active_gamepad = Some(id);
                }
                EventType::Disconnected => {
                    if self.active_gamepad == Some(id) {
                        self.active_gamepad =
                            discover::first_connected(gilrs).map(|controller| controller.id);
                    }
                }
                EventType::ButtonPressed(button, code) => {
                    return Some(ControllerInput::Button {
                        id,
                        button,
                        code,
                        state: ControllerButtonState::Pressed,
                    });
                }
                EventType::ButtonReleased(button, code) => {
                    return Some(ControllerInput::Button {
                        id,
                        button,
                        code,
                        state: ControllerButtonState::Released,
                    });
                }
                EventType::ButtonRepeated(button, code) => {
                    return Some(ControllerInput::Button {
                        id,
                        button,
                        code,
                        state: ControllerButtonState::Repeated,
                    });
                }
                EventType::ButtonChanged(button, value, code) => {
                    let state = if value > 0.5 {
                        ControllerButtonState::Pressed
                    } else {
                        ControllerButtonState::Released
                    };
                    return Some(ControllerInput::Button {
                        id,
                        button,
                        code,
                        state,
                    });
                }
                EventType::AxisChanged(axis, value, _) => {
                    let value = if value.abs() < self.mapping.stick_deadzone {
                        0.0
                    } else {
                        value
                    };
                    return Some(ControllerInput::Axis { id, axis, value });
                }
                _ => {}
            }
        }
    }

    fn button_event(
        &self,
        id: GamepadId,
        button: Button,
        code: Code,
        state: ControllerButtonState,
    ) -> ControllerEvent {
        if let Some(action) = self.mapping.button_action(button, code) {
            ControllerEvent::Button { id, action, state }
        } else {
            ControllerEvent::RawButton {
                id,
                button,
                code,
                state,
            }
        }
    }

    fn axis_event(&self, id: GamepadId, axis: Axis, value: f32) -> Option<ControllerEvent> {
        let value = if value.abs() < self.mapping.stick_deadzone {
            0.0
        } else {
            value
        };

        if let Some(action) = self.mapping.axis_action(axis) {
            let value = self.mapping.apply_axis_options(action, value);
            Some(ControllerEvent::Axis { id, action, value })
        } else {
            Some(ControllerEvent::RawAxis { id, axis, value })
        }
    }
}

impl Default for ControlerManager {
    fn default() -> Self {
        Self::new()
    }
}
