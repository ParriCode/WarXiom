Sí. Lo que tienes ahora está demasiado acoplado a `egui`. Para pasarlo a **Macroquad puro**, lo mejor es no intentar traducir `ui.horizontal`, `ui.group`, `Window`, etc. línea por línea. Macroquad funciona más como “dibuja rectángulos/texto y procesa clicks”.

Te dejo un prompt bueno para Codex, con estructura de archivos incluida.

````text
Quiero migrar la interfaz actual hecha con `egui_macroquad` a una interfaz propia hecha con Macroquad puro.

Objetivo:
- Eliminar el uso de `egui_macroquad` en el HUD principal.
- Crear una UI modular con Macroquad.
- Mantener la misma funcionalidad actual:
  - Barra superior de recursos.
  - Dados.
  - Estado del turno/fase.
  - Banco/mercado.
  - Panel de construcción.
  - Panel de ataque.
  - Panel de refuerzo.
  - Panel de otros jugadores.
  - Menú flotante de village.
  - Botones de construir, mejorar, reclutar, comerciar, confirmar refuerzo, confirmar ocupación.
- No cambiar la lógica de `GameManager` salvo que sea estrictamente necesario.
- La UI debe llamar a los métodos ya existentes de `GameManager`.

Importante:
- Rust no tiene clases, así que usar `structs`, `impls` y módulos.
- No hacer un port 1:1 de egui. Diseñar una UI inmediata propia con Macroquad.
- Macroquad no tiene layout automático como egui, así que hay que crear utilidades de layout con `Rect`.
- Separar claramente:
  1. Componentes reutilizables de UI.
  2. Paneles concretos del juego.
  3. Estado temporal de la interfaz.
  4. Assets/fuentes/tema visual.

Estructura de archivos deseada:

src/gui/
├── mod.rs
├── game_ui.rs
├── theme.rs
├── assets.rs
├── layout.rs
├── input.rs
├── types.rs
├── components/
│   ├── mod.rs
│   ├── button.rs
│   ├── panel.rs
│   ├── label.rs
│   ├── slider.rs
│   ├── resource_chip.rs
│   ├── dice.rs
│   └── card.rs
├── panels/
│   ├── mod.rs
│   ├── top_bar.rs
│   ├── resources_panel.rs
│   ├── dice_panel.rs
│   ├── game_state_panel.rs
│   ├── bottom_bar.rs
│   ├── bank_panel.rs
│   ├── construction_panel.rs
│   ├── attack_panel.rs
│   ├── reinforce_panel.rs
│   ├── upgrade_panel.rs
│   └── players_panel.rs
└── floating/
    ├── mod.rs
    ├── village_menu.rs
    └── recruit_tooltip.rs

Responsabilidades:

1. `src/gui/game_ui.rs`

Crear un struct principal:

```rust
pub struct GameUi {
    pub bank_give_resource: Resource,
    pub bank_receive_resource: Resource,
    pub recruitment_count: u32,
    pub assets: GuiAssets,
    pub theme: GuiTheme,
}
````

Debe reemplazar al actual `GamePanel`.

Métodos esperados:

```rust
impl GameUi {
    pub async fn new() -> Self;

    pub fn draw(&mut self, state: &mut GameManager, current_hex_size: &mut f32) -> UiOutput;
}
```

`draw` debe:

* Calcular dimensiones de pantalla usando Macroquad.
* Dibujar top bar.
* Dibujar bottom bar.
* Dibujar menús flotantes si procede.
* Devolver `UiOutput`.
* Marcar `UiOutput.wants_pointer = true` si el ratón está encima de algún panel de UI.

2. `src/gui/types.rs`

Mantener o adaptar:

```rust
#[derive(Default)]
pub struct UiOutput {
    pub wants_pointer: bool,
}
```

Crear helpers para dimensiones:

```rust
pub struct ScreenMetrics;

impl ScreenMetrics {
    pub fn width(percent: f32) -> f32;
    pub fn height(percent: f32) -> f32;
}
```

Usar internamente:

```rust
macroquad::prelude::screen_width()
macroquad::prelude::screen_height()
```

3. `src/gui/theme.rs`

Crear tema visual centralizado:

```rust
pub struct GuiTheme {
    pub panel_bg: Color,
    pub panel_stroke: Color,
    pub button_enabled: Color,
    pub button_disabled: Color,
    pub button_stroke_enabled: Color,
    pub button_stroke_disabled: Color,
    pub text: Color,
    pub text_weak: Color,
    pub danger: Color,
    pub blue: Color,
}
```

Implementar:

```rust
impl Default for GuiTheme {
    fn default() -> Self { ... }
}
```

El objetivo es no repetir colores por todos lados.

4. `src/gui/assets.rs`

Gestionar fuentes:

```rust
pub struct GuiAssets {
    pub font: Option<Font>,
    pub nerd_font: Option<Font>,
}
```

Cargar la fuente Nerd Font que ahora se usa en egui:

```rust
assets/fonts/BigBlueTermPlusNerdFont-Regular.ttf
```

Usar Macroquad:

```rust
load_ttf_font("assets/fonts/BigBlueTermPlusNerdFont-Regular.ttf").await
```

o, si encaja mejor con el proyecto:

```rust
load_ttf_font_from_bytes(include_bytes!("../../assets/fonts/BigBlueTermPlusNerdFont-Regular.ttf"))
```

Centralizar funciones para dibujar texto:

```rust
pub fn draw_text_left(...)
pub fn draw_text_centered(...)
pub fn measure_text(...)
```

5. `src/gui/input.rs`

Crear funciones reutilizables:

```rust
pub fn mouse_position_vec2() -> Vec2;
pub fn rect_contains_mouse(rect: Rect) -> bool;
pub fn clicked(rect: Rect) -> bool;
pub fn scroll_delta() -> f32;
```

Usar Macroquad:

```rust
mouse_position()
is_mouse_button_pressed(MouseButton::Left)
mouse_wheel()
```

6. `src/gui/layout.rs`

Crear helpers de layout manual.

Ejemplos:

```rust
pub fn split_horizontal(rect: Rect, widths: &[f32], gap: f32) -> Vec<Rect>;
pub fn split_vertical(rect: Rect, heights: &[f32], gap: f32) -> Vec<Rect>;
pub fn inset(rect: Rect, padding: f32) -> Rect;
pub fn top_rect(height: f32) -> Rect;
pub fn bottom_rect(height: f32) -> Rect;
```

También sería útil:

```rust
pub struct RowLayout {
    pub cursor: Vec2,
    pub rect: Rect,
    pub gap: f32,
}

impl RowLayout {
    pub fn next(&mut self, width: f32) -> Rect;
}
```

y lo mismo para columnas.

7. `src/gui/components/button.rs`

Crear botón reusable:

```rust
pub struct ButtonResult {
    pub clicked: bool,
    pub hovered: bool,
}

pub fn draw_button(
    rect: Rect,
    label: &str,
    enabled: bool,
    theme: &GuiTheme,
    assets: &GuiAssets,
) -> ButtonResult;
```

Debe:

* Dibujar rectángulo.
* Dibujar borde.
* Cambiar color si está disabled.
* Detectar hover.
* Detectar click.
* Devolver `clicked`.

8. `src/gui/components/panel.rs`

Crear panel reusable:

```rust
pub fn draw_panel(rect: Rect, theme: &GuiTheme);
pub fn draw_panel_with_title(rect: Rect, title: &str, theme: &GuiTheme, assets: &GuiAssets);
```

Debe dibujar fondo, borde y opcionalmente título.

9. `src/gui/components/slider.rs`

Crear slider horizontal reusable para casos como:

* Cantidad de reclutamiento.
* Cantidad de refuerzo.
* Ocupación tras conquista.

API propuesta:

```rust
pub fn draw_u32_slider(
    rect: Rect,
    value: &mut u32,
    min: u32,
    max: u32,
    label: &str,
    theme: &GuiTheme,
    assets: &GuiAssets,
) -> bool;
```

Debe devolver `true` si cambió.

10. `src/gui/components/resource_chip.rs`

Dibujar icono + número:

```rust
pub fn draw_resource_chip(
    rect: Rect,
    icon: &str,
    name: Option<&str>,
    amount: u32,
    theme: &GuiTheme,
    assets: &GuiAssets,
);
```

11. `src/gui/components/dice.rs`

Dibujar dados:

```rust
pub fn draw_die(rect: Rect, value: u8, theme: &GuiTheme, assets: &GuiAssets);
pub fn draw_colored_die(rect: Rect, value: Option<u8>, fill: Color, theme: &GuiTheme, assets: &GuiAssets);
```

12. `src/gui/panels/top_bar.rs`

Responsable de la barra superior completa.

API:

```rust
pub fn draw_top_bar(
    rect: Rect,
    state: &mut GameManager,
    theme: &GuiTheme,
    assets: &GuiAssets,
) -> bool;
```

Debe devolver `true` si el ratón está sobre el panel.

Dentro debe llamar a:

* `resources_panel`
* `dice_panel`
* `game_state_panel`

13. `src/gui/panels/resources_panel.rs`

Migrar esta parte:

```rust
let active_resources = state
    .current_player_id()
    .and_then(|id| state.nations().get(id))
    .map(|nation| nation.all_resources())
    .unwrap_or([0; 5]);
```

Debe mostrar los 5 recursos usando `constants::Resource::all()`.

14. `src/gui/panels/dice_panel.rs`

Migrar los dados actuales:

```rust
let dice = state.dice();
```

Debe dibujar dos dados.

15. `src/gui/panels/game_state_panel.rs`

Migrar:

* Jugador activo.
* Fase actual.
* Mensaje de sistema.

Usar:

```rust
state.current_player_id()
state.turn_state_label()
state.read_message()
```

16. `src/gui/panels/bottom_bar.rs`

Responsable del panel inferior completo.

Debe:

* Dibujar banco a la izquierda.
* Según el estado del turno:

  * Si `TurnState::Attack(_)`, dibujar `attack_panel`.
  * Si `TurnState::Reinforce(_)`, dibujar `reinforce_panel`.
  * En otro caso, dibujar upgrade + construcción.
* Dibujar otros jugadores a la derecha.

API:

```rust
pub fn draw_bottom_bar(
    rect: Rect,
    ui_state: &mut GameUi,
    state: &mut GameManager,
    theme: &GuiTheme,
    assets: &GuiAssets,
) -> bool;
```

17. `src/gui/panels/bank_panel.rs`

Migrar todo lo de `bank_trade_group`.

Debe usar:

* `state.current_player_id()`
* `state.nations()`
* `state.bank_resource(...)`
* `state.bank_trade_price(...)`
* `state.can_trade_with_bank_resources(...)`
* `state.bank_trade_error(...)`
* `state.trade_with_bank(...)`

Debe mantener en `GameUi`:

* `bank_give_resource`
* `bank_receive_resource`

Como Macroquad no tiene ComboBox, crear una alternativa simple:

* Botones pequeños para cambiar recurso.
* O una fila de recursos clicables.
* No hace falta desplegable perfecto en la primera versión.

18. `src/gui/panels/construction_panel.rs`

Migrar `construcion_group`.

Debe mostrar tarjetas para:

```rust
for build in BuildKind::ALL
```

Cada tarjeta debe enseñar:

* Icono.
* Nombre.
* Descripción.
* Coste.
* Botón Construir/Colocando.

Usar:

* `state.can_start_purchase(build)`
* `state.pending_build()`
* `state.start_purchase(build)`

19. `src/gui/panels/upgrade_panel.rs`

Migrar `upgrade_group`.

Debe:

* Comprobar `state.selected_village()`.
* Mostrar botón "Mejorar".
* Usar:

  * `state.can_upgrade_selected_village()`
  * `state.upgrade_selected_village()`

20. `src/gui/panels/attack_panel.rs`

Migrar `attack_group`.

Debe mostrar:

* Instrucción de ataque.
* Dados de ataque.
* Dados de defensa.
* Bajas.
* Mensaje de conquista.
* Ocupación si existe.

Usar:

* `state.last_combat()`
* `state.attack_source()`
* `state.occupation_limits()`
* `state.occupation_target()`
* `state.occupation_amount()`
* `state.set_occupation_amount(amount)`
* `state.can_confirm_occupation()`
* `state.confirm_occupation()`

21. `src/gui/panels/reinforce_panel.rs`

Migrar `reinforce_group`.

Debe mostrar:

* Origen.
* Destino.
* Número de destinos disponibles.
* Slider de cantidad.
* Botón confirmar.

Usar:

* `state.reinforce_source()`
* `state.reinforce_target()`
* `state.reinforcement_targets()`
* `state.reinforce_limit()`
* `state.reinforce_number()`
* `state.set_reinforce_number(amount)`
* `state.can_confirm_reinforcement()`
* `state.confirm_reinforcement()`

Importante:

* Mantener la regla de UN único refuerzo por turno si ya existe en `GameManager`.
* No tocar esa lógica salvo que haya un bug evidente.

22. `src/gui/panels/players_panel.rs`

Migrar:

* `other_players_panel`
* `player_card`
* `player_resource_chip`

Debe mostrar por jugador:

* Nombre o índice.
* Color.
* Recursos.
* Número de villages.
* Número de roads.
* Número de territorios/soldiers si procede.

23. `src/gui/floating/village_menu.rs`

Migrar `village_menu`.

Debe ser una ventana flotante propia dibujada con Macroquad.

API:

```rust
pub fn draw_village_menu(
    ui_state: &mut GameUi,
    state: &mut GameManager,
    theme: &GuiTheme,
    assets: &GuiAssets,
) -> bool;
```

Debe:

* Solo mostrarse si `state.can_show_village_menu()` y `state.selected_village().is_some()`.
* Mostrar tipo de village.
* Mostrar reclutamiento.
* Mostrar coste.
* Mostrar botón Reclutar.
* Mostrar botón Mejorar.

Usar:

* `state.selected_village_recruitment_limit()`
* `state.selected_village_type()`
* `state.selected_village_recruitment_cost(...)`
* `state.can_recruit_selected_village(...)`
* `state.recruit_selected_village(...)`
* `state.selected_village_upgrade_cost()`
* `state.can_upgrade_selected_village()`
* `state.upgrade_selected_village()`

La cantidad elegida debe vivir en:

```rust
GameUi.recruitment_count
```

24. `src/gui/floating/recruit_tooltip.rs`

Preparar para el sistema nuevo de reclutamiento sobre hex.

Debe dibujar junto al ratón:

```text
actual:max
```

Ejemplo:

```text
5:10
```

API propuesta:

```rust
pub fn draw_recruit_tooltip(
    current: u32,
    max: u32,
    theme: &GuiTheme,
    assets: &GuiAssets,
);
```

Debe:

* Dibujarse cerca del ratón.
* Usar `mouse_position()`.
* Fondo oscuro.
* Texto claro.
* No bloquear clicks salvo que se quiera explícitamente.

25. Integración con el modo reclutamiento

Si ya existe un modo de compra/reclutamiento en `GameManager`, integrarlo ahí.

Debe poder:

* Obtener el `Hex` bajo el ratón.
* Calcular dinámicamente el máximo con algo como:

```rust
state.available_recruitment_from_hex(player_id, hex)
```

* Ajustar la cantidad con rueda del ratón.
* Dibujar `actual:max`.
* Al hacer click:

  * Llamar al método de reclutar en el hex actual.
  * Consumir capacidad de reclutamiento.
  * Añadir soldados reales al territorio.

Si los métodos todavía no existen, preparar stubs o TODO claros.

26. `format_build_cost`

Mover esta función a un helper reutilizable:

src/gui/components/card.rs

o

src/gui/format.rs

Ejemplo:

```rust
pub fn format_build_cost(cost: BuildCost) -> String
```

27. Requisitos técnicos

* Usar `macroquad::prelude::*`.
* No usar `egui`.
* No usar `egui_macroquad`.
* Mantener la UI responsive usando `screen_width()` y `screen_height()`.
* Evitar números mágicos repetidos: mover tamaños importantes a constantes o theme.
* No meter toda la UI en un solo archivo.
* No cambiar nombres públicos del core salvo que sea necesario.
* Compilar después de cada bloque grande de cambios.

28. Criterios de aceptación

29. El proyecto compila.

30. No queda dependencia directa de `egui_macroquad` en el HUD nuevo.

31. `GameUi::draw` reemplaza a `GamePanel::draw`.

32. La barra superior muestra recursos, dados y estado del turno.

33. La barra inferior muestra banco, construcción/ataque/refuerzo y jugadores.

34. El banco permite comerciar.

35. Las cartas de construcción funcionan.

36. El botón mejorar funciona.

37. El panel de ataque funciona.

38. El panel de refuerzo funciona.

39. El menú flotante de village funciona.

40. Los botones tienen hover/click correctamente.

41. La UI bloquea input del mapa cuando el ratón está encima de paneles.

42. La fuente Nerd Font sigue funcionando o hay fallback visual razonable.

43. El código queda modularizado en los archivos indicados.

````

Además, yo le diría explícitamente a Codex que **no meta lógica de juego en la UI**. La UI solo debería hacer esto:

```rust
if button.clicked {
    state.algun_metodo();
}
````

No debería calcular reglas complejas directamente dentro de `draw`.

Una estructura resumida del flujo quedaría así:

```rust
GameUi
 ├── draw_top_bar(...)
 │    ├── draw_resources_panel(...)
 │    ├── draw_dice_panel(...)
 │    └── draw_game_state_panel(...)
 │
 ├── draw_bottom_bar(...)
 │    ├── draw_bank_panel(...)
 │    ├── draw_construction_panel(...)
 │    ├── draw_attack_panel(...)
 │    ├── draw_reinforce_panel(...)
 │    └── draw_players_panel(...)
 │
 └── draw_floating(...)
      ├── draw_village_menu(...)
      └── draw_recruit_tooltip(...)
```

Y los componentes base serían:

```rust
button.rs
panel.rs
slider.rs
label.rs
resource_chip.rs
dice.rs
card.rs
```

Esa separación hará que Codex no te genere otro archivo monstruoso como el actual.
