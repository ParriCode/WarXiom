use gilrs::Axis;
use macroquad::prelude::*;

use crate::controllers::ControlerManager;
use crate::controllers::manager::{ControllerButtonState, ControllerInput};
use crate::controllers::mapping::{
    ButtonBinding, ControllerAxisAction, ControllerButtonAction, ControllerMapping,
};
use crate::music::{MusicPlayer, SoundManager};

const CAPTURE_AXIS_THRESHOLD: f32 = 0.55;

pub enum ConfigResult {
    None,
    Back,
}

#[derive(Default)]
pub struct ConfigPanelState {
    binding: Option<BindingTarget>,
    last_input: Option<String>,
    pressed_buttons: Vec<ButtonBinding>,
    active_axes: Vec<Axis>,
}

#[derive(Clone, Copy)]
enum BindingTarget {
    Button(ControllerButtonAction),
    Axis(ControllerAxisAction),
}

pub fn draw_config_panel(
    state: &mut ConfigPanelState,
    music: &mut MusicPlayer,
    sounds: &mut SoundManager,
    controllers: &mut ControlerManager,
) -> ConfigResult {
    draw_background();
    handle_controller_capture(state, controllers);

    let panel = centered_panel();
    draw_panel(panel);

    let mut result = ConfigResult::None;
    let mut y = panel.y + 34.0;
    draw_centered_text("CONFIGURACION", panel.x + panel.w * 0.5, y, 34, WHITE);

    y += 42.0;
    draw_section_title("Audio", panel.x + 34.0, y);
    y += 20.0;

    let music_rect = Rect::new(panel.x + 34.0, y, panel.w - 68.0, 42.0);
    let mut music_volume = music.volume();
    if draw_volume_slider(music_rect, "Musica", &mut music_volume) {
        music.set_volume(music_volume);
    }

    y += 54.0;
    let sound_rect = Rect::new(panel.x + 34.0, y, panel.w - 68.0, 42.0);
    let mut sound_volume = sounds.volume();
    if draw_volume_slider(sound_rect, "Sonidos", &mut sound_volume) {
        sounds.set_volume(sound_volume);
    }

    y += 68.0;
    draw_section_title("Controles", panel.x + 34.0, y);
    y += 24.0;

    draw_controller_status(panel, y, controllers, state);
    y += 54.0;

    let mapping = controllers.mapping();
    //Construir las acciones de los botones para poder cambiar los controles y tal
    for action in ControllerMapping::BUTTON_ACTIONS {
        let row = Rect::new(panel.x + 34.0, y, panel.w - 68.0, 34.0);
        draw_button_mapping_row(
            state,
            controllers,
            row,
            action,
            mapping.button_binding_for(action),
        );
        y += 39.0;
    }

    y += 8.0;
    for action in ControllerMapping::AXIS_ACTIONS {
        let row = Rect::new(panel.x + 34.0, y, panel.w - 68.0, 34.0);
        draw_axis_mapping_row(state, controllers, row, action, mapping.axis_for(action));
        y += 39.0;
    }

    let back_rect = Rect::new(
        panel.x + panel.w - 160.0,
        panel.y + panel.h - 56.0,
        126.0,
        34.0,
    );
    if draw_button(back_rect, "Volver", Color::from_rgba(42, 48, 52, 255)) {
        state.binding = None;
        result = ConfigResult::Back;
    }

    result
}

fn handle_controller_capture(state: &mut ConfigPanelState, controllers: &mut ControlerManager) {
    while let Some(input) = controllers.capture_input() {
        state.last_input = Some(input_label(input));
        update_pressed_input(state, input);

        let Some(binding) = state.binding else {
            continue;
        };

        match (binding, input) {
            (
                BindingTarget::Button(action),
                ControllerInput::Button {
                    button,
                    code,
                    state: ControllerButtonState::Pressed,
                    ..
                },
            ) => {
                controllers.set_button(action, ButtonBinding::new(button, code));
                state.binding = None;
            }
            (BindingTarget::Axis(action), ControllerInput::Axis { axis, value, .. })
                if value.abs() >= CAPTURE_AXIS_THRESHOLD =>
            {
                controllers.set_axis(action, axis);
                state.binding = None;
            }
            _ => {}
        }
    }
}

fn update_pressed_input(state: &mut ConfigPanelState, input: ControllerInput) {
    match input {
        ControllerInput::Button {
            button,
            code,
            state: ControllerButtonState::Pressed | ControllerButtonState::Repeated,
            ..
        } => {
            let binding = ButtonBinding::new(button, code);
            if !state.pressed_buttons.contains(&binding) {
                state.pressed_buttons.push(binding);
            }
        }
        ControllerInput::Button {
            button,
            code,
            state: ControllerButtonState::Released,
            ..
        } => {
            state
                .pressed_buttons
                .retain(|pressed| !pressed.matches(button, code));
        }
        ControllerInput::Axis { axis, value, .. } if value.abs() >= CAPTURE_AXIS_THRESHOLD => {
            if !state.active_axes.contains(&axis) {
                state.active_axes.push(axis);
            }
        }
        ControllerInput::Axis { axis, .. } => {
            state.active_axes.retain(|active_axis| *active_axis != axis);
        }
    }
}

fn draw_controller_status(
    panel: Rect,
    y: f32,
    controllers: &ControlerManager,
    state: &ConfigPanelState,
) {
    let controllers_text = if controllers.is_available() {
        let connected = controllers.controllers();
        if connected.is_empty() {
            "Mando: no detectado".to_owned()
        } else {
            let names = connected
                .iter()
                .map(|controller| {
                    if controller.is_connected {
                        format!("{} conectado", controller.name)
                    } else {
                        format!("{} desconectado", controller.name)
                    }
                })
                .collect::<Vec<_>>()
                .join(", ");
            format!("Mando: {names}")
        }
    } else {
        "Mando: gilrs no disponible".to_owned()
    };

    let input_text = state
        .last_input
        .as_deref()
        .unwrap_or("Pulsa o mueve algo para ver la entrada");

    draw_text_line(&controllers_text, panel.x + 34.0, y + 16.0, 18, WHITE);
    draw_text_line(
        input_text,
        panel.x + 34.0,
        y + 40.0,
        16,
        Color::from_rgba(178, 196, 185, 255),
    );
}

fn draw_button_mapping_row(
    state: &mut ConfigPanelState,
    controllers: &mut ControlerManager,
    rect: Rect,
    action: ControllerButtonAction,
    binding: ButtonBinding,
) {
    let is_binding = state.binding_matches(BindingTarget::Button(action));
    let is_pressed = state
        .pressed_buttons
        .iter()
        .any(|pressed| binding.matches_binding(*pressed));
    draw_mapping_row_bg(rect, row_state(is_binding, is_pressed));
    draw_text_line(action.label(), rect.x + 12.0, rect.y + 23.0, 18, WHITE);
    draw_text_line(
        &binding.label(),
        rect.x + rect.w * 0.46,
        rect.y + 23.0,
        17,
        Color::from_rgba(196, 226, 255, 255),
    );

    let button_rect = Rect::new(rect.x + rect.w - 116.0, rect.y + 4.0, 104.0, 26.0);
    if draw_button(button_rect, "Cambiar", Color::from_rgba(46, 130, 255, 255)) {
        state.binding = Some(BindingTarget::Button(action));
        state.last_input = Some(format!("Asignando: {}", action.label()));
        drain_controller_input(controllers);
    }
}

fn draw_axis_mapping_row(
    state: &mut ConfigPanelState,
    controllers: &mut ControlerManager,
    rect: Rect,
    action: ControllerAxisAction,
    axis: Axis,
) {
    let is_binding = state.binding_matches(BindingTarget::Axis(action));
    let is_pressed = state.active_axes.contains(&axis);
    draw_mapping_row_bg(rect, row_state(is_binding, is_pressed));
    draw_text_line(action.label(), rect.x + 12.0, rect.y + 23.0, 18, WHITE);
    draw_text_line(
        &format!("{axis:?}"),
        rect.x + rect.w * 0.46,
        rect.y + 23.0,
        17,
        Color::from_rgba(196, 226, 255, 255),
    );

    let button_rect = Rect::new(rect.x + rect.w - 116.0, rect.y + 4.0, 104.0, 26.0);
    if draw_button(button_rect, "Cambiar", Color::from_rgba(46, 130, 255, 255)) {
        state.binding = Some(BindingTarget::Axis(action));
        state.last_input = Some(format!("Asignando: {}", action.label()));
        drain_controller_input(controllers);
    }
}

fn drain_controller_input(controllers: &mut ControlerManager) {
    while controllers.capture_input().is_some() {}
}

impl ConfigPanelState {
    fn binding_matches(&self, target: BindingTarget) -> bool {
        match (self.binding, target) {
            (Some(BindingTarget::Button(a)), BindingTarget::Button(b)) => a == b,
            (Some(BindingTarget::Axis(a)), BindingTarget::Axis(b)) => a == b,
            _ => false,
        }
    }
}

#[derive(Clone, Copy)]
enum MappingRowState {
    Idle,
    Binding,
    Pressed,
}

fn row_state(is_binding: bool, is_pressed: bool) -> MappingRowState {
    if is_pressed {
        MappingRowState::Pressed
    } else if is_binding {
        MappingRowState::Binding
    } else {
        MappingRowState::Idle
    }
}

fn draw_volume_slider(rect: Rect, label: &str, value: &mut f32) -> bool {
    let label_w = 96.0;
    let value_w = 58.0;
    let track = Rect::new(
        rect.x + label_w,
        rect.y + 15.0,
        rect.w - label_w - value_w,
        12.0,
    );

    draw_text_line(label, rect.x, rect.y + 25.0, 19, WHITE);
    draw_rectangle(
        track.x,
        track.y,
        track.w,
        track.h,
        Color::from_rgba(36, 42, 47, 255),
    );
    draw_rectangle(
        track.x,
        track.y,
        track.w * *value,
        track.h,
        Color::from_rgba(126, 210, 92, 255),
    );
    draw_rectangle_lines(
        track.x,
        track.y,
        track.w,
        track.h,
        1.5,
        Color::from_rgba(188, 230, 145, 255),
    );

    let knob_x = track.x + track.w * *value;
    draw_circle(
        knob_x,
        track.y + track.h * 0.5,
        8.0,
        Color::from_rgba(235, 246, 225, 255),
    );

    draw_text_line(
        &format!("{:>3}%", (*value * 100.0).round() as u32),
        rect.x + rect.w - value_w + 8.0,
        rect.y + 25.0,
        17,
        Color::from_rgba(216, 228, 218, 255),
    );

    let mouse = mouse_position_vec();
    let active = track.contains(mouse) && is_mouse_button_down(MouseButton::Left);
    if active {
        *value = ((mouse.x - track.x) / track.w).clamp(0.0, 1.0);
    }

    active
}

fn draw_mapping_row_bg(rect: Rect, state: MappingRowState) {
    let fill = match state {
        MappingRowState::Idle => Color::from_rgba(26, 32, 36, 242),
        MappingRowState::Binding => Color::from_rgba(61, 85, 48, 255),
        MappingRowState::Pressed => Color::from_rgba(148, 116, 18, 255),
    };
    let stroke = match state {
        MappingRowState::Idle => Color::from_rgba(78, 90, 96, 255),
        MappingRowState::Binding => Color::from_rgba(198, 244, 124, 255),
        MappingRowState::Pressed => Color::from_rgba(255, 214, 82, 255),
    };

    draw_rectangle(rect.x, rect.y, rect.w, rect.h, fill);
    draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, 1.5, stroke);
}

fn draw_button(rect: Rect, label: &str, fill: Color) -> bool {
    let hovered = rect.contains(mouse_position_vec());
    let fill = if hovered {
        Color::new(
            (fill.r + 0.08).min(1.0),
            (fill.g + 0.08).min(1.0),
            (fill.b + 0.08).min(1.0),
            fill.a,
        )
    } else {
        fill
    };

    draw_rectangle(rect.x, rect.y, rect.w, rect.h, fill);
    draw_rectangle_lines(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        1.5,
        Color::from_rgba(196, 226, 255, 255),
    );
    draw_centered_text_in_rect(label, rect, 17, WHITE);

    hovered && is_mouse_button_pressed(MouseButton::Left)
}

fn input_label(input: ControllerInput) -> String {
    match input {
        ControllerInput::Button {
            id,
            button,
            code,
            state,
        } => {
            let binding = ButtonBinding::new(button, code);
            format!("Mando {id}: {} {state:?}", binding.label())
        }
        ControllerInput::Axis { id, axis, value } => {
            format!("Mando {id}: {axis:?} {value:.2}")
        }
    }
}

fn centered_panel() -> Rect {
    let w = screen_width();
    let h = screen_height();
    let panel_w = (w * 0.72).clamp(620.0, 860.0).min(w - 28.0);
    let panel_h = (h * 0.86).clamp(700.0, 800.0).min(h - 28.0);
    Rect::new((w - panel_w) * 0.5, (h - panel_h) * 0.5, panel_w, panel_h)
}

fn draw_panel(rect: Rect) {
    draw_rectangle(
        rect.x + 8.0,
        rect.y + 10.0,
        rect.w,
        rect.h,
        Color::from_rgba(0, 0, 0, 80),
    );
    draw_rectangle(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        Color::from_rgba(18, 22, 26, 242),
    );
    draw_rectangle_lines(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        2.0,
        Color::from_rgba(126, 210, 92, 220),
    );
}

fn draw_section_title(text: &str, x: f32, y: f32) {
    draw_text_line(text, x, y, 22, Color::from_rgba(126, 210, 92, 255));
}

fn draw_text_line(text: &str, x: f32, baseline_y: f32, font_size: u16, color: Color) {
    draw_text_ex(
        text,
        x,
        baseline_y,
        TextParams {
            font_size,
            color,
            ..Default::default()
        },
    );
}

fn draw_centered_text(text: &str, center_x: f32, baseline_y: f32, font_size: u16, color: Color) {
    let dims = measure_text(text, None, font_size, 1.0);
    draw_text_line(
        text,
        center_x - dims.width * 0.5,
        baseline_y,
        font_size,
        color,
    );
}

fn draw_centered_text_in_rect(text: &str, rect: Rect, font_size: u16, color: Color) {
    let dims = measure_text(text, None, font_size, 1.0);
    let x = rect.x + (rect.w - dims.width) * 0.5;
    let y = rect.y + (rect.h + dims.height) * 0.5 - dims.offset_y * 0.35;
    draw_text_line(text, x, y, font_size, color);
}

fn mouse_position_vec() -> Vec2 {
    let (x, y) = mouse_position();
    vec2(x, y)
}

fn draw_background() {
    let w = screen_width();
    let h = screen_height();
    clear_background(Color::from_rgba(11, 15, 18, 255));
    draw_rectangle(0.0, 0.0, w, h, Color::from_rgba(17, 24, 27, 255));
    draw_rectangle(
        0.0,
        h * 0.62,
        w,
        h * 0.42,
        Color::from_rgba(35, 39, 31, 255),
    );
}
