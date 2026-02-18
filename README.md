# WarXiom

Autor: `Jose Luis Parrilla Fuentes`
correo: `jlpf0006@red.ujaen.es`

# 1. Visión general

WarXiom es un juego de estrategia y conquista con gestión de recursos sobre un tablero **hexagonal 2D**. Los territorios producen recursos según una **tirada de dados**. Los jugadores construyen **poblados, ciudades e infraestructura** que ayudarán a expandir su imperio, siempre con la ayuda de la fuerza militar de sus tropas para hacerse con el dominio del mundo sobre el resto de jugadores. 

# 2. Componentes
 - `Hexágonos` de `tierra`( Con un tipo de [recurso](#4-recursos)) y `hexágonos` de `agua`
 - `Números de producción` que indican las probabilidad de producir
 - `Tarjetas Recursos`: Oro, Hierro, Piedra, Alimento, Madera
 - `Piezas de edificios`: Castillo (capital), poblado, Ciudad , Puerto, Carretera
 - Figuras de tropas (soldados)
 - Figura del banquero (marcador que bloquea la producción de un territorio y alimental al banco)
 - Monedas de oro (para mesa)


## 3. Tablero
### 3.1 Generación de mapa
 - El tablero se construye con `hexágonos` dispuestos de forma de forma **pseudoaleatoria**
 - El mapa debe estar rodeado por agua 


&rarr; Pueden haber exágonos de agua internos, dando lugar a accidentes geográfico

### 3.2 Territorios
 - Cada hexágono de tierra tiene las siguientes características:
    - un **[Tipo de recurso](#4-recursos)** 
    - Un **[Número de producción](#71-números-de-producción)**
## 4. Recursos:
Los territorios de tierra pueden producir:

 - `Oro`: moneda para pagos generales (tropas, comercio, etc.).
 - `Hierro`: armamento y mejoras militares/estructuras.
 - `Piedra`: edificios, carreteras, murallas (si se añaden).
 - `Alimento`: sustento de tropas y crecimiento urbano.
 - `Madera`: construcción y logística.

## 5. Edifcios 
 - `Castillo` (capital): núcleo principal, **Solo puede haber uno por jugador**
    - Producción territorial: **x2**
    - Capacidad de reclutamiento: **3**
    - **Bonus**: +1 en defensa del dado más con el valor más alto [ataque]
 - `Poblado`: asentamiento básico
    - Producción territorial: **x2**
    - Capacidad de reclutamiento: **1**
 - `Ciudad`: asentamiento avanzado
    - Producción territorial: **x2**
    - Capacidad de reclutamiento: **2**
 - `Puerto`: habilita comercio internacional
 - `Carretera/puente`: Comercia territorios para el comercio terrestre

## 6. Tropas
### 6.1 Unidad disponible
 - `soldado`: tropa regular
### 6.2 Reclutamiento
 - El coste de reclutar un soldado es de 1 de hierro+ 1 de alimento +1 de oro dentro de los límites ya mencionados
### 6.3 Límite de reclutamiento por turno
 - **En cada turno, puedes reclutar como máximo:**

    1 soldado por Poblado

    2 soldados por ciudad

    3 soldados por Castillo/Capital

    &rarr; El reclutamiento hace que el soldado nazca en dichos poblados.
    &rarr;Reclutamiento extra: puedes superar ese límite, pero cada soldado adicional cuesta el doble (2 Hierro + 2 Alimento + 2 Oro por soldado extra).
### 6.4 Movimiento de tropas
   1. En la fase de refuerzo se puede realizar un refuerzo por un territorio que este limítrofe con territorios conectos màs refuerzos
   2. En **Cualquier territorio conectado por carreteras continuas o puertos** 

## Producción de recursos
## 7.1 Números de producción
 - cada territorio tiene un **número** que determina la probabiildad de producir, este número es la suma de la doble tirada de dados de 6. Al haber números más probables que otros ciertos territorios con número asociado generarán más que otros
 - En la fase de **producción** se tirarán los dados y los edificios productores que sean limítrofes al territorio producirán ese elemento.
   - Si hay poblado producirá x1 
   - Si hay ciudad o castillo producirá x2
&rarr; Sino hay edificio no se produce nada

## 8 Comercio
### 8.1 Comercio entre jugadores
 - Para comerciar con otro jugador es necesaria una conexión por carreteras entre al menos un asentamiento de cada uno de las partes comerciales
### 8.2 Puertos Marítimos
 - Los puertos permiten acceder al [mercado internacional]() donde se intercambian productos con el [banquero]()

## 9 El banquero
 - El banquero es una entidad no jugable que se dedica a conseguir recursos para el banco
 **Funcionamiento**
  1. Originalmente el banquero se situa en el lugar con oro libre de valor más alto que hay, en caso de no haber casillas de oro libres se situará en la de mayor valor que haya libre.
  2. Cada vez que sale un 7 el jugador que lo saca puede mover al banquero al territorio que quiera.
  3. Cuando el número del territorio que ocupa el banquero sale elegido por los dados, el banquero recibe los recursos que habría recibido el jugador situado en el territorio ocupado.

  &rarr; En el caso de que el banquero se sitúe en una casilla que no recibe nada recibe un x1 de ese recurso.


## 10 Mercado internacional
### 10.1 Acceso
 - El acceso al mercado internacional se consegue mediante un puerto
### 10.2 Funcionamiento
 - Se pueden vender y comprar productos con oro con los precios que estipule el banquero por medio de la ley de la oferta y la demanda
 **¿Cómo se regulan los precios?**
  -> Contando las unidades que posee el banco de dicho recurso, comienza con un precio base de X, y cada vez que el banco consigue 2 elementos del mismo recurso baja 1 el precio
### 10.3 ¿Cómo consigue productos el mercado?
 - El banquero va recibiendo recursos a lo largo de la partida, para sacar beneficios por ellos los pone a disposición de los jugadores.

## 11 Combate
### 11.1 ¿Cuando se puede atacar?
 - En la fase de ataque del turno se pueden atacar territorios adyancentes 
### 11.2 Dados de combate: 
   - Un dado representa a un solado, el atacante puede tirar hasta 3 dados, mientras que el  defensor puede tirar hasta 2.
   **Tirada**
      1. Se eligen los dados entre la cantidad permitida y se tiran
      2. Ambos jugadores ordenan sus resultados de mayor a menor
      3. Se comparan los dados de mayor valor
      4. De los dados comparados gana el de mayor valor, en caso de empate gana el dado defensor
      &rarr; En caso de atacar la capital el defensor tiene +1 de defensa en todos los territorios adyancentes.
### 11.3 Movimiento de tropas
   1. Cuando se crea una tropa se debe de crear en un el territorio limítrofe con el edificio elegido cumpliendo las restricciones
   2. En un turno se pueden atacar tantos territorios como se quieran pero deben ser limítrofes a donde se sitúen las tropas 
   3. **Fortalecer** , al final del turno se puede fortalecer eligiendo una de estas dos variantes:
      - **Un único** fortalecimiento en territorio no conectador por carreteras o puertos
      - **Dos fortalecimientos** En territorios conectador por carreteras o puertas
### 11.4 Conquista de territorios
   - Cuando consigues eliminar todas las tropas de un territorio este pasa a ser tuyo.
   - Cuando consigues hacerte con todos los territorios limítrofes a una infraestructura heredas la construcción
   - Si se conquista la capital de un jugador todas sus pertenencias y ciudades pasan a estar bajo tu control.
## 12 Victorio
   - Por conquista de todas las capitales
   - Por PV 
