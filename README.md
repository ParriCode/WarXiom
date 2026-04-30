# WarXiom
Autor: `Jose Luis Parrilla Fuentes`  
Correo: `jlpf0006@red.ujaen.es`
Fecha: 26-02-2026

---

# Normas de WarXiom
## Índice
1. [Visión general](#1-vision-general)  
2. [Componentes](#2-componentes)  
3. [Tablero](#3-tablero)  
   - [Generación de mapa](#31-generacion-de-mapa)  
   - [Territorios](#32-territorios)  
4. [Recursos](#4-recursos)  
   - [Oro](#recurso-oro) · [Hierro](#recurso-hierro) · [Piedra](#recurso-piedra) · [Alimento](#recurso-alimento) · [Madera](#recurso-madera)  
5. [Edificios](#5-edificios)  
   - [Castillo (Capital)](#edificio-castillo-capital) · [Poblado](#edificio-poblado) · [Ciudad](#edificio-ciudad) · [Puerto](#edificio-puerto) · [Carretera/Puente](#edificio-carretera-puente)  
6. [Tropas](#6-tropas)  
   - [Soldado](#unidad-soldado) · [Reclutamiento](#62-reclutamiento) · [Límites por turno](#63-limite-de-reclutamiento-por-turno) · [Movimiento/Refuerzo](#64-movimiento-de-tropas)  
7. [Turno de juego](#7-turno-de-juego)  
8. [Producción de recursos](#8-produccion-de-recursos)  
   - [Números de producción](#81-numeros-de-produccion)  
9. [Comercio](#9-comercio)  
   - [Entre jugadores](#91-comercio-entre-jugadores) · [Puertos](#92-puertos-maritimos)  
10. [El Banquero](#10-el-banquero)  
11. [Mercado internacional](#11-mercado-internacional)  
12. [Combate](#12-combate)  
   - [Ataque](#121-cuando-se-puede-atacar) · [Dados](#122-dados-de-combate) · [Fortalecer/Refuerzo](#123-movimiento-de-tropas) · [Conquista](#124-conquista-de-territorios)  
13. [Victoria](#13-victoria)

---

<a id="1-vision-general"></a>
# 1. Visión general
**WarXiom** es un juego **multijugador**  de estrategia y conquista con gestión de recursos sobre un tablero **hexagonal 2D**.  
Los territorios producen recursos según una **tirada de dados** (ver [Producción](#8-produccion-de-recursos)).  
Los jugadores construyen [poblados](#edificio-poblado), [ciudades](#edificio-ciudad) e infraestructura ([carreteras/puentes](#edificio-carretera-puente), [puertos](#edificio-puerto)) para expandir su imperio, apoyándose en sus [tropas](#6-tropas) para dominar el mapa frente al resto de jugadores.

Es un software hecho para los amantes de los juegos de mesa estratégicos.

---

<a id="2-componentes"></a>
# 2. Componentes
- **Hexágonos** de **tierra** (con un tipo de [recurso](#4-recursos)) y hexágonos de **agua**.
- **Números de producción** (ver [Números de producción](#81-numeros-de-produccion)).
- **Tarjetas/Marcadores de recursos:** [Oro](#recurso-oro), [Hierro](#recurso-hierro), [Piedra](#recurso-piedra), [Alimento](#recurso-alimento), [Madera](#recurso-madera).
- **Piezas de edificios:** [Castillo (Capital)](#edificio-castillo-capital), [Poblado](#edificio-poblado), [Ciudad](#edificio-ciudad), [Puerto](#edificio-puerto), [Carretera/Puente](#edificio-carretera-puente).
- Figuras de [tropas (soldados)](#unidad-soldado).
- Figura del [Banquero](#10-el-banquero) (marcador que bloquea la producción de un territorio y alimenta al banco).
- Monedas de [Oro](#recurso-oro).

---

<a id="3-tablero"></a>
## 3. Tablero

<a id="31-generacion-de-mapa"></a>
### 3.1 Generación de mapa
- El tablero se construye con **hexágonos** dispuestos de forma **pseudoaleatoria**.
- El mapa debe estar **rodeado por agua**.
- Puede haber **hexágonos de agua internos**, formando accidentes geográficos (islas, bahías, etc.).

<a id="32-territorios"></a>
### 3.2 Territorios
Son los hexágonos **terrestres** tienen:
- Un **[tipo de recurso](#4-recursos)**.
- Un **[número de producción](#81-numeros-de-produccion)**.

---

<a id="4-recursos"></a>
## 4. Recursos
Los territorios de tierra pueden producir:

<a id="recurso-oro"></a>
- **Oro**: moneda para pagos generales (tropas, comercio, etc.). (Ver [Mercado internacional](#11-mercado-internacional))

<a id="recurso-hierro"></a>
- **Hierro**: armamento y mejoras militares/estructuras (p. ej. reclutar [Soldados](#unidad-soldado)).

<a id="recurso-piedra"></a>
- **Piedra**: edificios, [carreteras/puentes](#edificio-carretera-puente), murallas (si se añaden).

<a id="recurso-alimento"></a>
- **Alimento**: sustento de tropas y crecimiento urbano (ver [Reclutamiento](#62-reclutamiento)).

<a id="recurso-madera"></a>
- **Madera**: construcción y logística (infraestructura como [carreteras/puentes](#edificio-carretera-puente)).

---

<a id="5-edificios"></a>
## 5. Edificios
### 5.1 Colocación
 - Los eficios se deben coloclar en las esquina de los terrenos, produciendo recursos de los terrenos los cuales compartan la esquina en la que se sitúa.
 - Las carreteras se deben colocar en las aristas de los exágonos
<a id="edificio-castillo-capital"></a>
### Castillo (Capital)
- Núcleo principal. **Solo puede haber uno por jugador**.
- Producción territorial: **x3** (ver [Producción](#8-produccion-de-recursos)).
- Capacidad de reclutamiento: **3** (ver [Límite de reclutamiento](#63-limite-de-reclutamiento-por-turno)).
- **Bonus defensivo:** +1 al dado defensor de mayor valor cuando se defiende la capital (ver [Dados de combate](#122-dados-de-combate)).

<a id="edificio-poblado"></a>
### Poblado
- Asentamiento básico.
- Capacidad de reclutamiento: **1** (ver [Límite de reclutamiento](#63-limite-de-reclutamiento-por-turno)).
- Producción: se aplica según [Producción](#8-produccion-de-recursos).

<a id="edificio-ciudad"></a>
### Ciudad
- Asentamiento avanzado.
- Capacidad de reclutamiento: **2** (ver [Límite de reclutamiento](#63-limite-de-reclutamiento-por-turno)).
- Producción: se aplica según [Producción](#8-produccion-de-recursos).

<a id="edificio-puerto"></a>
### Puerto
- Habilita el acceso al [Mercado internacional](#11-mercado-internacional).
- Puede considerarse parte de una red de conexión para despliegue/refuerzo (ver [Movimiento/Refuerzo](#64-movimiento-de-tropas)).

<a id="edificio-carretera-puente"></a>
### Carretera / Puente
- Conecta territorios para **comercio terrestre** (ver [Comercio entre jugadores](#91-comercio-entre-jugadores)).
- Permite **conexiones logísticas** para reclutar/reforzar en red (ver [Movimiento/Refuerzo](#64-movimiento-de-tropas)).
- Para conquistar la carretera sería necesaria la conquista de ambos lados de la misma (territorios que compartan arista)
- *(Si usas “puente” como caso especial: especifica que permite cruzar agua; si no, mantenlo como “carretera” estándar.)*

---

<a id="6-tropas"></a>
## 6. Tropas

<a id="unidad-soldado"></a>
### 6.1 Unidad disponible
- **Soldado**: tropa regular.

<a id="62-reclutamiento"></a>
### 6.2 Reclutamiento
- Coste de reclutar 1 [Soldado](#unidad-soldado): **1 [Hierro](#recurso-hierro) + 1 [Alimento](#recurso-alimento) + 1 [Oro](#recurso-oro)**.
- El reclutamiento se realiza desde un [Poblado](#edificio-poblado), [Ciudad](#edificio-ciudad) o [Castillo (Capital)](#edificio-castillo-capital) (ver límites).

<a id="63-limite-de-reclutamiento-por-turno"></a>
### 6.3 Límite de reclutamiento por turno
En cada turno, puedes reclutar como máximo:
- **1** [Soldado](#unidad-soldado) por [Poblado](#edificio-poblado)
- **2** [Soldados](#unidad-soldado) por [Ciudad](#edificio-ciudad)
- **3** [Soldados](#unidad-soldado) por [Castillo (Capital)](#edificio-castillo-capital)

→ Reclutamiento extra: puedes superar ese límite, pero cada soldado adicional cuesta el doble:  
**2 [Hierro](#recurso-hierro) + 2 [Alimento](#recurso-alimento) + 2 [Oro](#recurso-oro)**.

<a id="64-movimiento-de-tropas"></a>
### 6.4 Movimiento de tropas (Refuerzo / Fortalecer)
- El flujo general del turno está en [Turno de juego](#7-turno-de-juego).
- Las reglas detalladas de **Fortalecer/Refuerzo** están en [Combate → Fortalecer/Refuerzo](#123-movimiento-de-tropas).
- Las conexiones logísticas pueden depender de:
  - **[Carreteras/Puentes](#edificio-carretera-puente)** continuos
  - **[Puertos](#edificio-puerto)** (si decides que también conectan redes)

---

<a id="7-turno-de-juego"></a>
## 7. Turno de juego
Cada turno de un jugador sigue este orden:

1. **Producción**  
   - Se tiran los dados y se producen recursos según los [Números de producción](#81-numeros-de-produccion).  
   - Si el [Banquero](#10-el-banquero) está en un territorio, se aplica su efecto (ver [El Banquero](#10-el-banquero)).

2. **Fase económica**  
   - Construir [Edificios](#5-edificios) (poblados, ciudades, carreteras/puentes, puertos, etc.).  
   - Reclutar [Tropas](#6-tropas) (ver [Reclutamiento](#62-reclutamiento) y [Límites](#63-limite-de-reclutamiento-por-turno)).  
   - Comerciar con jugadores (ver [Comercio](#9-comercio)) y/o con el [Mercado internacional](#11-mercado-internacional) (si tienes [Puerto](#edificio-puerto)).  
   - Negociación: se permite negociar libremente, pero los intercambios se formalizan aquí.

3. **Ataque (opcional)**  
   - Puedes realizar ataques a territorios adyacentes (ver [Combate](#12-combate)).

4. **Fortalecer / Refuerzo**  
   - Se ejecuta el refuerzo según las reglas de [Fortalecer/Refuerzo](#123-movimiento-de-tropas).

5. **Fin de turno**  
   - Se comprueba victoria (ver [Victoria](#13-victoria)).

---

<a id="8-produccion-de-recursos"></a>
## 8. Producción de recursos

<a id="81-numeros-de-produccion"></a>
### 8.1 Números de producción
- Cada territorio tiene un **número** que determina la probabilidad de producir.
- Ese número corresponde a la suma de una tirada con **dos dados de 6** (2d6), por lo que algunos números serán más probables que otros.
- En la fase de **producción**, se tiran los dados y los **edificios productores** que sean **limítrofes** al territorio producen ese recurso:
  - Si hay [Poblado](#edificio-poblado): **x1**
  - Si hay [Ciudad](#edificio-ciudad): **x2**
  - Si hay [Castillo](#edificio-castillo-capital): **x3**

→ Si no hay edificio, **no se produce**.

---

<a id="9-comercio"></a>
## 9. Comercio

<a id="91-comercio-entre-jugadores"></a>
### 9.1 Comercio entre jugadores
- Para comerciar con otro jugador es necesaria una conexión por [Carreteras/Puentes](#edificio-carretera-puente) entre **al menos un asentamiento** de cada jugador:
  - [Poblado](#edificio-poblado) / [Ciudad](#edificio-ciudad) / [Castillo (Capital)](#edificio-castillo-capital).

<a id="92-puertos-maritimos"></a>
### 9.2 Puertos Marítimos
- Los [Puertos](#edificio-puerto) permiten acceder al [Mercado internacional](#11-mercado-internacional), donde se intercambian recursos con precios definidos por el [Banquero](#10-el-banquero).

---

<a id="10-el-banquero"></a>
## 10. El Banquero
El [Banquero](#10-el-banquero) es una entidad no jugable que obtiene recursos para el banco y alimenta el [Mercado internacional](#11-mercado-internacional).

**Funcionamiento**
1. Inicialmente, el banquero se sitúa en la casilla de **[Oro](#recurso-oro)** libre de valor más alto.  
   Si no hay casillas de oro libres, se sitúa en la casilla libre de mayor valor disponible.
2. Cada vez que sale un **7**, el jugador que lo saca puede mover al banquero al territorio que quiera.
3. Cuando el número del territorio ocupado por el banquero sale en los dados, el banco recibe los recursos que se habrían producido en ese territorio (según edificios y multiplicadores).

→ Si el banquero se sitúa en una casilla que “no recibe nada”, recibe **x1** de ese recurso.

---

<a id="11-mercado-internacional"></a>
## 11. Mercado internacional

<a id="111-acceso"></a>
### 11.1 Acceso
- Se accede mediante un [Puerto](#edificio-puerto).

<a id="112-funcionamiento"></a>
### 11.2 Funcionamiento
- Se pueden vender y comprar recursos usando **[Oro](#recurso-oro)**.
- Los precios los determina el [Banquero](#10-el-banquero) según oferta y demanda (ver regulación).

**¿Cómo se regulan los precios?**
- Cada recurso comienza con un **precio base X**.
- Cada vez que el banco consigue **2 unidades** de un recurso, su precio **baja 1**.

<a id="113-como-consigue-productos"></a>
### 11.3 ¿Cómo consigue productos el mercado?
- El [Banquero](#10-el-banquero) recibe recursos durante la partida y el banco los pone a disposición de los jugadores para comerciar.

---

<a id="12-combate"></a>
## 12. Combate

<a id="121-cuando-se-puede-atacar"></a>
### 12.1 ¿Cuándo se puede atacar?
- En la fase de ataque del turno se pueden atacar territorios **adyacentes**.

<a id="122-dados-de-combate"></a>
### 12.2 Dados de combate
- Un dado representa a un [Soldado](#unidad-soldado).
- El atacante puede tirar hasta **3 dados**.
- El defensor puede tirar hasta **2 dados**.

**Tirada**
1. Se eligen los dados (según el máximo permitido) y se tiran.
2. Ambos jugadores ordenan los resultados de mayor a menor.
3. Se comparan los dados de mayor valor (y el segundo si aplica).
4. En cada comparación, gana el dado de mayor valor; en empate gana el defensor.

→ Si se defiende en [Castillo (Capital)](#edificio-castillo-capital), aplica su bonus: **+1 al dado defensor más alto**.

<a id="123-movimiento-de-tropas"></a>
### 12.3 Movimiento de tropas / Fortalecer (Refuerzo)
1. Cuando se crea una tropa, debe colocarse en un territorio **limítrofe** con el edificio elegido ([Poblado](#edificio-poblado), [Ciudad](#edificio-ciudad) o [Castillo](#edificio-castillo-capital)) cumpliendo las restricciones de [reclutamiento](#63-limite-de-reclutamiento-por-turno).
2. En un turno se pueden atacar tantos territorios como se quieran, siempre que sean limítrofes a donde se sitúen las tropas.

**Fortalecer (al final del turno)**
- El jugador elige UNA de estas dos variantes:
  - **Un único** fortalecimiento en territorios **NO conectados** por [carreteras](#edificio-carretera-puente) o [puertos](#edificio-puerto).
  - **Dos** fortalecimientos en territorios **conectados** por [carreteras](#edificio-carretera-puente) o [puertos](#edificio-puerto).

<a id="124-conquista-de-territorios"></a>
### 12.4 Conquista de territorios
- Cuando eliminas todas las tropas de un territorio, el territorio pasa a ser tuyo.
- Cuando controlas todos los territorios limítrofes a una infraestructura, heredas la construcción (ver [Edificios](#5-edificios)).
- El propietario original del edificio no pierde la propiedad hasta que todos sus terrritorios limítrofes sean conquistados
- Si se conquista la [Capital](#edificio-castillo-capital) de un jugador, todas sus pertenencias y ciudades pasan a estar bajo tu control.
---

<a id="13-victoria"></a>
## 13. Victoria
- Victoria por conquista de todas las [Capitales](#edificio-castillo-capital).
- Victoria por **PV** (experimental; pendiente de definición).


# Especificaciones Técnicas
 - El juego será desarrollado en [Rust](https://rust-lang.org/es/) debido a que es un lenguaje **compilado** muy **rápido**, **potente** y **robusto**. Con la principal ventaja de la gestión automática de la memoría que evita un montón de bugs y errores relacionados con la memoería durante el desarrollo. 
 **librerías**
  - La principal biblioteca para el entorno gráfica y la interfaz será [egui](https://github.com/emilk/egui)
    - Se utlizará esta biblioteca debido a su facilidad y sencillez de aprender, no es demasiado compleja y se adapta bien a los requerimientos del programa. Los *widgets* no son demasiado personalizables, pero lo que ofrece es más que suficiente.
  - Para los **gráficos, animaciones y audio** voy a usar [Macroquad](https://macroquad.rs/)
      - Es una librería sencilla para gráficas 2D que también se adapta bien al tipo de juego que quiero hacer. 
      - Además de incluir audio
  - En el caso de que durante el desarrollo la biblioteca de sonido que incluye [Macroquad](https://macroquad.rs/) no fuese suficiente usaría [kira](https://docs.rs/kira/latest/kira/), la cual es una librería hecha para incluir audios complejos en videojuegos.
  - Como ayuda para el desarrollo de un juego con tablero **hexagonal** voy a utilizar la librería [hexx](https://docs.rs/hexx/latest/hexx/)
  - Para el multijugador aun no sé la verdad que usar bien, estoy pensando en webSockets con [axum](https://docs.rs/axum/latest/axum/) como servidor y [tungstenite](https://docs.rs/tungstenite/latest/tungstenite/) como cliente pero aun no es definitivo. 

**Plataforma**
  EL juego va a ser desarrollado y pensado para escritorio, con posible ampliación a móviles

# Retos técnicos
 ## Problemas de compatibilidad
 
   **Descripción del riesgo:** EL juego va a ser desarrollado y pensado para **Escritorio en linux**, pero las bibliotecas están también elegidas por ser multiplataforma. En principio será posible tenerlas para **windows** sin demasiadas complicaciones. Si hay tiempo se sacará una versión para **móviles** ya que egui también oferece compatibildiad. 

   **Impacto estimado:** Afectaría en no tener un software multiplataforma y no poder ser jugado desde otros dispositivos. 

   **Plan de mitigación preliminar:** EL uso de librerías como [egui](https://github.com/emilk/egui) y tratar de tenerlo encuenta, tratando de compilar cada versión del programa en windows, en móviles se intentará al final, ya que es donde más problemas puede surgir y donde menos importa que no haya soporte.
   
 ## Problemas de servicio multijguador

   **Descripción del riesgo:** Es posible que la complejidad y tiempos de desarrollo del servicio multijugador sea insumible 

   **Impacto estimado:** Afectaría a no tener multijugador ni local ni en servidor online

   **Plan de mitigación preliminar:** Primero se tendrá un juego que se pueda jugar en un único PC sin necesidad de más máquinas, pero se desarrollará con protolos que se puedan aplicar a una programación multiagente. 

 ## Problemas a la hora de diseñar la IA 

   **Descripción del riesgo:** Es posible que la complejidad y tiempos de desarrollo de jugadores IA sean inasumibles 

   **Impacto estimado:** Afectaría a no tener multijugador IA y que siempre deban haber más personas jugando

   **Plan de mitigación preliminar:** Primero se desarrollará una versión que no tenga IA y que dependa de personas para ser jugado, pero el desarrollo tendrá en cuenta el estudio e implementación de heurísticas que permitan que existan agentes "inteligentes" que juegen automáticamente.

# Referencias

 - **rust, el lenguaje:** https://rust-lang.org/es/
 - **Libro de rust:** https://doc.rust-lang.org/book/
 - **Librería macroquad:**  https://macroquad.rs/
 - **guia de desarrollo con macroquad**: https://mq.agical.se/pdf/output.pdf
 - **egui repositorio oficial:** https://github.com/emilk/egui
 - **egui ejemplos:** https://www.egui.rs/
 - **kira biblioteca**: https://docs.rs/kira/latest/kira/
 - **hexx, librería:** https://github.com/ManevilleF/hexx 
   - **guias técnicas sobre sistemas de coordenadas con hexágonos**:
      - https://www.redblobgames.com/grids/hexagons/#coordinates
      - https://www.redblobgames.com/grids/hexagons/implementation.html
**Multijugador** 
   - **Servidor:** https://docs.rs/axum/latest/axum/
   - **Cliente del servidor** https://docs.rs/tungstenite/latest/tungstenite/
   - **tutoriales**
      - https://www.youtube.com/playlist?list=PLpRdg3iIh6hqKSgxIvDKW4VNphCb_jDNO
      - https://rust-api.dev/docs/part-1/introduction/
      - https://github.com/tokio-rs/axum/tree/main/examples

  
