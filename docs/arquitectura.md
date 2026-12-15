# Arquitectura propuesta

Empiecen con un paquete de Cargo. Un paquete agrupa lo que describe Cargo.toml. Un crate es una unidad de compilación y un módulo agrupa nombres y controla su visibilidad. Pueden empezar con un ejecutable y extraer el núcleo a una biblioteca del mismo paquete cuando quieran probarlo desde fuera. Los nombres siguientes describen responsabilidades futuras.

Macroquad se usa en la aplicación y la vista. La aplicación convierte el teclado y el tiempo transcurrido en acciones del juego. La vista traduce las casillas a píxeles. El tablero y la partida usan tipos de Rust independientes de Macroquad.

## Un ejemplo para acordar las reglas

Prueben en papel una cuadrícula de 8 columnas y 12 filas, con piezas de una y dos casillas. La esquina superior izquierda es el origen. Las columnas crecen hacia la derecha y las filas hacia abajo. En la primera versión las piezas tienen orientación fija.

| Ocupación dentro de una región de 3 × 3 | Resultado al fijar una pieza |
|---|---|
| Ocho vecinos ocupados y centro libre | Desaparece el borde y se suma un marco |
| Nueve casillas ocupadas | El centro bloquea el marco |
| Falta una esquina y el centro está libre | El borde queda intacto |
| Dos marcos completos comparten un lado | Cuentan ambos y se libera una sola vez cada casilla compartida |

Las casillas restantes mantienen su posición. La meta inicial son tres marcos. Si se alcanza la meta, la partida termina en victoria. Si aún faltan marcos y la pieza siguiente no cabe en su posición de entrada, termina en derrota. Revisen estas decisiones tras la primera prueba en papel.

## Responsabilidades y propiedad

| Parte | Datos que posee | Decisión que le corresponde |
|---|---|---|
| Tablero | Dimensiones y casillas fijas | Qué posiciones son válidas y qué marcos están completos |
| Pieza | Forma y posición | Qué casillas ocupa en el tablero |
| Partida | Tablero, pieza activa, secuencia, contador y fase | Qué acciones admite y cuándo termina el turno |
| Aplicación | Reloj y controles | Traducir pulsaciones y tiempo transcurrido a acciones |
| Vista | Colores, escala y márgenes | Cómo representar el estado que recibe prestado |

La pieza activa vive separada de las casillas fijas. Así una consulta sobre un movimiento posible no confunde la pieza con un obstáculo. La vista observa la partida mediante un préstamo compartido. Solo la partida coordina cambios de estado. El núcleo debe poder ejecutarse sin teclado, reloj real ni dependencias gráficas.

## Pruebas de aceptación

- **Límite** · Desde la columna cero, intentar ir a la izquierda conserva la pieza, el tablero y el contador.
- **Contacto** · Un desplazamiento lateral bloqueado no fija la pieza. Un descenso bloqueado sí termina el turno.
- **Pausa** · Tras diez segundos en pausa la pieza sigue en su sitio. Al reanudar no recupera el tiempo detenido.
- **Reinicio** · Después de perder, reiniciar produce el mismo estado que empezar con la secuencia inicial.
- **Repetibilidad** · Con el mismo estado, las mismas piezas y las mismas acciones, el resultado coincide aunque la vista se dibuje con otra frecuencia.

Antes de escribir cada prueba, dibujen el estado inicial, nombren una sola acción y dibujen el resultado esperado. Dejen al autor elegir la estructura de datos y el algoritmo.
