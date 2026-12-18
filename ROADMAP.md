# Hoja de ruta

La meta es aprender Rust construyendo un juego de rompecabezas de bloques que caen. Cada etapa deja un resultado pequeño que el equipo puede explicar y probar.

| Etapa | Resultado | Aprendizaje |
|---|---|---|
| 0. Preparación | Cargo inicializado y entorno común | Cargo, compilador, crates y Git |
| 1. Tablero | Casillas y consultas verificables | tipos, arrays o Vec, índices y pruebas |
| 2. Piezas | Formas, posiciones y secuencia reproducible | structs, enums, métodos y propiedad |
| 3. Reglas | Movimiento, colisiones, fijación y marcos | préstamos, Option, Result y match |
| 4. Partida | Turnos, puntuación, pausa, victoria y derrota | módulos, estado y pruebas |
| 5. Ventana | Juego visible y controles con Macroquad | entrada, tiempo, dibujo y separación vista-lógica |
| 6. Pulido | Reinicio, menú y experiencia de juego | iteradores, refactorización y regresiones |
| 7. Publicación | Versión etiquetada e instrucciones | compilaciones, notas y releases |

El equipo puede ajustar las reglas en un issue antes de implementarlas. Una tarea está lista cuando tiene resultado reproducible, pasa las comprobaciones, está integrada en `main` y tiene la documentación necesaria. Todo el código y pruebas se escriben manualmente.
