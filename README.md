# WarXiom
Autor: `Jose Luis Parrilla Fuentes`  
Correo: `jlpf0006@red.ujaen.es`

---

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
7. [Producción de recursos](#7-produccion-de-recursos)  
   - [Números de producción](#71-numeros-de-produccion)  
8. [Comercio](#8-comercio)  
   - [Entre jugadores](#81-comercio-entre-jugadores) · [Puertos](#82-puertos-maritimos)  
9. [El Banquero](#9-el-banquero)  
10. [Mercado internacional](#10-mercado-internacional)  
11. [Combate](#11-combate)  
   - [Ataque](#111-cuando-se-puede-atacar) · [Dados](#112-dados-de-combate) · [Fortalecer/Refuerzo](#113-movimiento-de-tropas) · [Conquista](#114-conquista-de-territorios)  
12. [Victoria](#12-victoria)

---

<a id="1-vision-general"></a>
# 1. Visión general
**WarXiom** es un juego de estrategia y conquista con gestión de recursos sobre un tablero **hexagonal 2D**.  
Los territorios producen recursos según una **tirada de dados** (ver [Producción](#7-produccion-de-recursos)).  
Los jugadores construyen [poblados](#edificio-poblado), [ciudades](#edificio-ciudad) e infraestructura ([carreteras/puentes](#edificio-carretera-puente), [puertos](#edificio-puerto)) para expandir su imperio, apoyándose en sus [tropas](#6-tropas) para dominar el mapa frente al resto de jugadores.

---

<a id="2-componentes"></a>
# 2. Componentes
- **Hexágonos** de **tierra** (con un tipo de [recurso](#4-recursos)) y hexágonos de **agua**.
- **Números de producción** (ver [Números de producción](#71-numeros-de-produccion)).
- **Tarjetas/Marcadores de recursos:** [Oro](#recurso-oro), [Hierro](#recurso-hierro), [Piedra](#recurso-piedra), [Alimento](#recurso-alimento), [Madera](#recurso-madera).
- **Piezas de edificios:** [Castillo (Capital)](#edificio-castillo-capital), [Poblado](#edificio-poblado), [Ciudad](#edificio-ciudad), [Puerto](#edificio-puerto), [Carretera/Puente](#edificio-carretera-puente).
- Figuras de [tropas (soldados)](#unidad-soldado).
- Figura del [Banquero](#9-el-banquero) (marcador que bloquea la producción de un territorio y alimenta al banco).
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
Cada hexágono de **tierra** tiene:
- Un **[tipo de recurso](#4-recursos)**.
- Un **[número de producción](#71-numeros-de-produccion)**.

---

<a id="4-recursos"></a>
## 4. Recursos
Los territorios de tierra pueden producir:

<a id="recurso-oro"></a>
- **Oro**: moneda para pagos generales (tropas, comercio, etc.). (Ver [Mercado internacional](#10-mercado-internacional))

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

<a id="edificio-castillo-capital"></a>
### Castillo (Capital)
- Núcleo principal. **Solo puede haber uno por jugador**.
- Producción territorial: **x2** (ver [Producción](#7-produccion-de-recursos)).
- Capacidad de reclutamiento: **3** (ver [Límite de reclutamiento](#63-limite-de-reclutamiento-por-turno)).
- **Bonus defensivo:** +1 al dado defensor de mayor valor cuando se defiende la capital (ver [Dados de combate](#112-dados-de-combate)).

<a id="edificio-poblado"></a>
### Poblado
- Asentamiento básico.
- Capacidad de reclutamiento: **1** (ver [Límite de reclutamiento](#63-limite-de-reclutamiento-por-turno)).
- Producción: se aplica según [Producción](#7-produccion-de-recursos).

<a id="edificio-ciudad"></a>
### Ciudad
- Asentamiento avanzado.
- Capacidad de reclutamiento: **2** (ver [Límite de reclutamiento](#63-limite-de-reclutamiento-por-turno)).
- Producción: se aplica según [Producción](#7-produccion-de-recursos).

<a id="edificio-puerto"></a>
### Puerto
- Habilita el acceso al [Mercado internacional](#10-mercado-internacional).
- Puede considerarse parte de una red de conexión para despliegue/refuerzo (ver [Movimiento/Refuerzo](#64-movimiento-de-tropas)).

<a id="edificio-carretera-puente"></a>
### Carretera / Puente
- Conecta territorios para **comercio terrestre** (ver [Comercio entre jugadores](#81-comercio-entre-jugadores)).
- Permite **conexiones logísticas** para reclutar/reforzar en red (ver [Movimiento/Refuerzo](#64-movimiento-de-tropas)).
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
- En la fase de refuerzo (ver [Turno](#113-movimiento-de-tropas)), se aplican reglas de conexión por:
  - **[Carreteras/Puentes](#edificio-carretera-puente)** continuos
  - **[Puertos](#edificio-puerto)** (si decides que también conectan redes)
- (La regla exacta de “1 refuerzo sin conexión o 2 con conexión” está en [Fortalecer](#113-movimiento-de-tropas)).

---

<a id="7-produccion-de-recursos"></a>
## 7. Producción de recursos

<a id="71-numeros-de-produccion"></a>
### 7.1 Números de producción
- Cada territorio tiene un **número** que determina la probabilidad de producir.
- Ese número corresponde a la suma de una tirada con **dos dados de 6** (2d6), por lo que algunos números serán más probables que otros.
- En la fase de **producción**, se tiran los dados y los **edificios productores** que sean **limítrofes** al territorio producen ese recurso:
  - Si hay [Poblado](#edificio-poblado): **x1**
  - Si hay [Ciudad](#edificio-ciudad) o [Castillo](#edificio-castillo-capital): **x2**

→ Si no hay edificio, **no se produce**.

---

<a id="8-comercio"></a>
## 8. Comercio

<a id="81-comercio-entre-jugadores"></a>
### 8.1 Comercio entre jugadores
- Para comerciar con otro jugador es necesaria una conexión por [Carreteras/Puentes](#edificio-carretera-puente) entre **al menos un asentamiento** de cada jugador:
  - [Poblado](#edificio-poblado) / [Ciudad](#edificio-ciudad) / [Castillo (Capital)](#edificio-castillo-capital).

<a id="82-puertos-maritimos"></a>
### 8.2 Puertos Marítimos
- Los [Puertos](#edificio-puerto) permiten acceder al [Mercado internacional](#10-mercado-internacional), donde se intercambian recursos con precios definidos por el [Banquero](#9-el-banquero).

---

<a id="9-el-banquero"></a>
## 9. El Banquero
El [Banquero](#9-el-banquero) es una entidad no jugable que obtiene recursos para el banco y alimenta el [Mercado internacional](#10-mercado-internacional).

**Funcionamiento**
1. Inicialmente, el banquero se sitúa en la casilla de **[Oro](#recurso-oro)** libre de valor más alto.  
   Si no hay casillas de oro libres, se sitúa en la casilla libre de mayor valor disponible.
2. Cada vez que sale un **7**, el jugador que lo saca puede mover al banquero al territorio que quiera.
3. Cuando el número del territorio ocupado por el banquero sale en los dados, el banco recibe los recursos que se habrían producido en ese territorio (según edificios y multiplicadores).

→ Si el banquero se sitúa en una casilla que “no recibe nada”, recibe **x1** de ese recurso.

---

<a id="10-mercado-internacional"></a>
## 10. Mercado internacional

<a id="101-acceso"></a>
### 10.1 Acceso
- Se accede mediante un [Puerto](#edificio-puerto).

<a id="102-funcionamiento"></a>
### 10.2 Funcionamiento
- Se pueden vender y comprar recursos usando **[Oro](#recurso-oro)**.
- Los precios los determina el [Banquero](#9-el-banquero) según oferta y demanda (ver regulación).

**¿Cómo se regulan los precios?**
- Cada recurso comienza con un **precio base X**.
- Cada vez que el banco consigue **2 unidades** de un recurso, su precio **baja 1**.

<a id="103-como-consigue-productos"></a>
### 10.3 ¿Cómo consigue productos el mercado?
- El [Banquero](#9-el-banquero) recibe recursos durante la partida y el banco los pone a disposición de los jugadores para comerciar.

---

<a id="11-combate"></a>
## 11. Combate

<a id="111-cuando-se-puede-atacar"></a>
### 11.1 ¿Cuándo se puede atacar?
- En la fase de ataque del turno se pueden atacar territorios **adyacentes**.

<a id="112-dados-de-combate"></a>
### 11.2 Dados de combate
- Un dado representa a un [Soldado](#unidad-soldado).
- El atacante puede tirar hasta **3 dados**.
- El defensor puede tirar hasta **2 dados**.

**Tirada**
1. Se eligen los dados (según el máximo permitido) y se tiran.
2. Ambos jugadores ordenan los resultados de mayor a menor.
3. Se comparan los dados de mayor valor (y el segundo si aplica).
4. En cada comparación, gana el dado de mayor valor; en empate gana el defensor.

→ Si se defiende en [Castillo (Capital)](#edificio-castillo-capital), aplica su bonus: **+1 al dado defensor más alto**.

<a id="113-movimiento-de-tropas"></a>
### 11.3 Movimiento de tropas / Fortalecer (Refuerzo)
1. Cuando se crea una tropa, debe colocarse en un territorio **limítrofe** con el edificio elegido ([Poblado](#edificio-poblado), [Ciudad](#edificio-ciudad) o [Castillo](#edificio-castillo-capital)) cumpliendo las restricciones de [reclutamiento](#63-limite-de-reclutamiento-por-turno).
2. En un turno se pueden atacar tantos territorios como se quieran, siempre que sean limítrofes a donde se sitúen las tropas.

**Fortalecer (al final del turno)**
- El jugador elige UNA de estas dos variantes:
  - **Un único** fortalecimiento en territorios **NO conectados** por [carreteras](#edificio-carretera-puente) o [puertos](#edificio-puerto).
  - **Dos** fortalecimientos en territorios **conectados** por [carreteras](#edificio-carretera-puente) o [puertos](#edificio-puerto).

<a id="114-conquista-de-territorios"></a>
### 11.4 Conquista de territorios
- Cuando eliminas todas las tropas de un territorio, el territorio pasa a ser tuyo.
- Cuando controlas todos los territorios limítrofes a una infraestructura, heredas la construcción (ver [Edificios](#5-edificios)).
- Si se conquista la [Capital](#edificio-castillo-capital) de un jugador, todas sus pertenencias y ciudades pasan a estar bajo tu control.

---

<a id="12-victoria"></a>
## 12. Victoria
- Victoria por conquista de todas las [Capitales](#edificio-castillo-capital).
- Victoria por **PV** (experimental; pendiente de definición).
