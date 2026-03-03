# WarXiom — Documento Técnico
Autor: `Jose Luis Parrilla Fuentes`  
Correo: `jlpf0006@red.ujaen.es`  
Fecha: `26-02-2026`

---

## 0. Propósito del documento
Este documento describe la **arquitectura técnica** del proyecto **WarXiom**, explicando:
- La **estructura de carpetas**
- La **responsabilidad de cada módulo**
- Qué contiene y qué debe contener **cada archivo**
- Flujo de ejecución (`main → gui/core/render`)
- Convenciones y reglas de dependencia entre módulos

Este documento **no** define reglas del juego (eso está en *Normas de WarXiom*), sino cómo está organizado el **software**.

---

## 1. Stack técnico
- **Lenguaje:** Rust (Edition 2021)
- **Motor 2D / loop / input:** Macroquad
- **UI:** egui (vía egui_macroquad)
- **Sistema de hexágonos:** hexx
- **Objetivo de plataforma:** Escritorio (Linux/Windows), con posible extensión a móvil

---

## 2. Arquitectura general
La arquitectura sigue una separación clásica en 3 capas:

1. **core/**  
   Contiene la lógica del dominio: mundo, tablero, territorios, terrenos, naciones, estado.  
   Idealmente minimiza dependencias de render/UI (aunque puede usar tipos de `hexx`).

2. **render/**  
   Se encarga de **dibujar** el estado del juego usando Macroquad.  
   No decide reglas, solo representa lo que existe en `core`.

3. **gui/**  
   Paneles y controles con egui.  
   Modifica parámetros del estado (debug/inspección/config), y controla cuándo la UI “captura” el input.

`main.rs` actúa como **orquestador**, ejecutando el game loop y coordinando los 3 módulos.

---
## Diagrama de Estructuras



## 3. Estructura de carpetas



---

## 4. Reglas de dependencia entre módulos (importante)
Para mantener el proyecto escalable y ordenado, se siguen estas reglas:

- `core` **NO** debe depender de `render` ni `gui`
- `render` puede depender de `core`
- `gui` puede depender de `core`
- `main` puede depender de `core`, `render`, `gui`

Resumen:




---

## 5. Flujo principal del programa (game loop)
El loop principal sigue este orden conceptual:

1. **Limpieza del frame** (`clear_background`)
2. **Construcción del layout hexagonal** (según tamaño de pantalla)
3. **GUI** (egui): sliders, debug, etc.
4. **Input del mundo** (mouse/teclado) solo si la GUI no lo captura
5. **Actualización del estado** (selección, cambios, simulación)
6. **Render del mundo**
7. **Presentación** (`egui_macroquad::draw()` y `next_frame().await`)

---

## 6. Descripción de archivos (por módulo)

# 6.1 `src/main.rs`
**Responsabilidad:** Entrada del programa y orquestación del loop.

Contiene:
- Inicialización de `WorldState`
- Construcción del `HexLayout` con el tamaño de pantalla
- Llamadas a:
  - `gui::*` para dibujar UI y obtener flags (ej. `wants_pointer`)
  - `core::*` para cálculos del mundo (ej. seleccionar hex)
  - `render::*` para dibujar el estado
- Sin lógica de negocio compleja (eso va en `core`)

Funciones típicas:
- `main()` (async con macroquad)
- Estructura base del loop

---

# 6.2 Módulo `src/core/`

## 6.2.1 `src/core/mod.rs`
**Responsabilidad:** Exportar submódulos del core.

Normalmente declara:
- `pub mod state;`
- `pub mod world;`
- `pub mod territory;`
- etc.

---

## 6.2.2 `src/core/constants.rs`
**Responsabilidad:** Constantes compartidas por el juego.

Ejemplos:
- Tamaño del hex (`HEX_SIZE`)
- Límites por defecto (radio, max jugadores, etc.)
- Configuración base de balance (si se decide)

---

## 6.2.3 `src/core/state.rs`
**Responsabilidad:** Definición del **estado global** de ejecución.

Contiene:
- `WorldState`: la fuente de verdad del juego
- Parámetros dinámicos usados por UI y render

Ejemplos de campos habituales:
- `grid_radius: u32`
- `selected_hex: Hex`
- `turn: u32`, `current_player_id: PlayerId`
- caches de selección/hover
- flags de debug

Notas:
- No debería dibujar ni usar macroquad
- Puede almacenar identificadores a estructuras del mundo (world, map, etc.)

---

## 6.2.4 `src/core/world.rs`
**Responsabilidad:** Modelo principal del mundo.

Contiene:
- Estructura `World` / `GameWorld` (si se usa separada de `WorldState`)
- Representación del mapa (hexágonos → tipo de terreno, propietario, producción, etc.)
- Colecciones de:
  - `Nation`
  - `Territory`
  - `Tiles` (hexes)

Posibles responsabilidades:
- Inicialización del mapa
- Acceso/consulta a datos (getters)
- Reglas de alto nivel (si se centraliza aquí)

---

## 6.2.5 `src/core/hexgrid.rs`
**Responsabilidad:** Funciones de geometría hexagonal y conversiones.

Contiene:
- Alias de vectores (p.ej. `type HexVec2 = hexx::Vec2`)
- Creación del `HexLayout` (pointy/flat, origin, scale)
- Conversión:
  - world → hex (`world_pos_to_hex`)
  - hex → world (`hex_to_world_pos`)
- Helpers para rangos y vecinos (si aplica)

Notas:
- Suele ser el “puente” entre coordenadas de pantalla y lógica hexagonal.

---

## 6.2.6 `src/core/terrain.rs`
**Responsabilidad:** Tipos de terreno y sus propiedades.

Contiene:
- Enum o struct para `TerrainType`
- Atributos por terreno:
  - si es agua/tierra
  - recurso asociado (oro/hierro/etc.)
  - si permite edificios
  - coste de movimiento (si hay)

Ejemplo conceptual:
- `TerrainType::Water`, `TerrainType::Forest`, etc.

---

## 6.2.7 `src/core/terrains/` (carpeta)
**Responsabilidad:** Implementaciones separadas por terreno (opcional).

Se usa cuando `terrain.rs` crece demasiado.  
Ejemplo:
- `forest.rs` define comportamiento o propiedades del bosque
- `mountain.rs` para montaña
- etc.

Nota:
- Puede mantenerse vacío al principio y crecer con el tiempo.

---

## 6.2.8 `src/core/territory.rs`
**Responsabilidad:** Modelo de “territorio” (hex terrestre con metadatos).

Contiene:
- Identidad del territorio (hex coordinate)
- Propietario actual (nation/player)
- Tipo de terreno/recurso
- Número de producción
- Estructuras en vértices/aristas asociadas (si se modela)
- Tropas estacionadas (si se decide a nivel de territorio)

Se usa para:
- Conquista
- Producción
- Reglas de combate (a nivel de tile)
- Ownership de infraestructura

---

## 6.2.9 `src/core/nation.rs`
**Responsabilidad:** Modelo de jugador/facción (nación).

Contiene:
- id/nombre/color
- recursos disponibles (oro, hierro, piedra, alimento, madera)
- lista de territorios controlados
- edificios disponibles (capital, ciudades, etc.)
- reglas de victoria (si se lleva aquí)

Notas:
- No contiene UI, solo datos y métodos de dominio.

---

# 6.3 Módulo `src/gui/`

## 6.3.1 `src/gui/mod.rs`
**Responsabilidad:** Exportar paneles y tipos de gui.

Contiene:
- `pub mod panel;`
- `pub mod types;`

---

## 6.3.2 `src/gui/types.rs`
**Responsabilidad:** Tipos auxiliares de la UI.

Ejemplos:
- `UiOutput { wants_pointer: bool }`
- flags adicionales:
  - `wants_keyboard`
  - `show_debug`
  - `selected_tool`
  - etc.

---

## 6.3.3 `src/gui/panel.rs`
**Responsabilidad:** Definir y dibujar ventanas egui.

Contiene:
- Ventana principal (“Hexx Control” u otras)
- Sliders y controles que modifican `WorldState`
- Panel de debug:
  - hex seleccionado
  - info del terreno
  - propietario
  - recursos
- Devuelve `UiOutput` para comunicar al `main` si la UI captura input

Regla:
- La GUI puede **leer/modificar** el estado
- La GUI no dibuja el mundo (eso es render)

---

# 6.4 Módulo `src/render/`

## 6.4.1 `src/render/mod.rs`
**Responsabilidad:** Exportar submódulos de render.

Contiene:
- `pub mod primitives;`
- `pub mod world;`

---

## 6.4.2 `src/render/primitives.rs`
**Responsabilidad:** Funciones de dibujo reusables.

Ejemplos:
- `draw_hexagon(x, y, size, thickness, ...)`
- `draw_outline(...)`
- `draw_icon(...)` (si se añade)
- helpers de debug (coordenadas, rejillas, etc.)

Reglas:
- No altera estado
- Solo dibuja

---

## 6.4.3 `src/render/world.rs`
**Responsabilidad:** Dibujar el mundo completo usando el estado del core.

Contiene:
- Iteración por hexes visibles / rango
- Coloración en base a:
  - selección (`selected_hex`)
  - tipo de terreno
  - ownership (nación)
  - agua/tierra
- Dibujo de overlays:
  - borde territorio
  - edificios (si se visualizan)
  - tropas (si se visualizan)

Interfaz recomendada:
- `pub fn draw_world(layout: &HexLayout, state: &WorldState, world: &World)`  
  (dependiendo de si el mundo vive dentro de `WorldState` o separado)

---

## 7. Convenciones del código

### 7.1 Nombres
- Módulos/archivos: `snake_case`
- Struct/Enum: `PascalCase`
- Constantes: `UPPER_SNAKE_CASE`

### 7.2 Organización recomendada por archivo
- `use` al inicio
- Tipos (struct/enum)
- Implementaciones (`impl`)
- Funciones libres al final

### 7.3 Estilo de dependencias
- Los tipos del dominio (territorio, nación, terreno) viven en `core`
- Los colores y estética viven en `render`
- La interacción de UI en `gui`

---

## 8. Puntos de extensión (futuro)
Se planea añadir módulos (cuando toque):

- `core/pathfinding.rs`  
- `core/combat.rs`  
- `core/economy.rs`  
- `core/mapgen.rs` (generación procedural)  
- `net/` (multijugador: protocolo, servidor/cliente)  
- `ai/` (heurísticas y agentes)  

---

## 9. Checklist de mantenimiento
- [ ] `core` no importa `macroquad` ni `egui`
- [ ] `render` no modifica estado
- [ ] `gui` solo toca estado y expone flags al loop
- [ ] Los cambios de reglas se documentan en *Normas de WarXiom*
- [ ] Cada archivo tiene comentario de cabecera con su rol

---

## 10. Cabecera recomendada para cada archivo (plantilla)
Se recomienda añadir al inicio de cada archivo:

```rust
//! WarXiom — <Nombre del módulo/archivo>
//!
//! Propósito:
//! - ...
//!
//! Contiene:
//! - ...
//!
//! Notas:
//! - ...