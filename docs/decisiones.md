# Decisiones técnicas

Registramos decisiones que afectan a todo el equipo. Una nota debe incluir fecha, decisión, motivo, alternativas consideradas y cuándo revisarla. Conversen el cambio en un issue antes de reemplazar una decisión.

## 2026-12-15 · Macroquad como biblioteca gráfica

- **Decisión** · Usar Macroquad para ventana, entrada, tiempo y dibujo 2D.
- **Motivo** · Permite aprender Rust y desarrollar el juego con una API gráfica compacta.
- **Límite** · El núcleo de reglas permanece independiente de la biblioteca y se prueba sin ventana.
- **Revisión** · Reevaluar si una necesidad concreta del proyecto no puede cubrirse razonablemente.

## 2026-12-15 · GitHub Flow

- **Decisión** · Mantener `main` como rama permanente. Las tareas usan ramas cortas y se integran por PR revisado.
- **Motivo** · El equipo practica cambios pequeños y revisión entre compañeros con un flujo simple.
- **Revisión** · Cambiar solo si el ritmo de publicación exige un flujo de versiones distinto.
- **Estado** · Reemplazada el 2026-12-17 por «Ramas por tarea y merge directo a main».

## 2026-12-17 · Ramas por tarea y merge directo a main

- **Decisión** · Mantener `main` como rama permanente. Cada persona trabaja y hace push en su propia rama y, al terminar, integra la rama en `main` con un merge local y push. No se usan pull requests.
- **Motivo** · Reducir la espera por aprobaciones y dar a cada integrante autonomía para integrar su trabajo.
- **Límite** · Antes de integrar se trae `origin/main` a la rama y deben pasar `cargo fmt --check`, `cargo clippy` y `cargo test`. Nada de push forzado a `main`; los errores se deshacen con `git revert`.
- **Alternativas** · GitHub Flow con PR revisado (la decisión anterior) y Git Flow con rama `develop`.
- **Revisión** · Volver a exigir PR si `main` se rompe con frecuencia o si el equipo crece.

## 2026-12-17 · Estructura del juego

- **Decisión** · Usaremos 3 modulos principales para la organización apropiada del programa, donde cada modulo tendrá al menos un struct principal que lo represente, que serán `grid.rs`, `tetrominos.rs`, `juego.rs` y `gui.rs`, esto sin mecnionar a `main.rs` y `lib.rs` que son las raíces del ejecutable y de la biblioteca de modulos, respectivamente. `main.rs` solo debe usarse para pruebas al inicio del proyecto, como por ejemplo para mostrar funcionalidades recién implementadas si no se ha diseñado el modulo de `juego.rs`. `grid.rs` incluye toda la logica con respecto al marco. `tetrominos.rs` incluye los sistemas que hacen que los bloques existan y funcionen. `juego.rs` contendrá a `grid.rs` y a `gui.rs`, en el main solo deberemos tener una instancia del struct de `juego.rs` y la logica necesaria de Macroquad.
- **Motivo** · Necesidad de organización temprana.
- **Revisión** · Se reevaluará esta estructura si se encuentra una forma mas eficiente de desarrollar el programa,

## 2026-12-17 · Falta de enum en tetrominós
- **Decisión** · Se usarán valores del 0 al 6 para representar cada tetrominó presente en el juego, no se estará usando un enum ya que requiere extra funciones para su funcionamiento correcto.
- **Motivo** ·Simplicidad.
- **Revisión** ·Solo si realmente se quiere usar un enum.

## 2026-12-17 · Estados de rotación
- **Decisión** · Se almacenará cada estado de rotación particular de cada bloque en un mapa que contiene cada coordenada respectiva.
- **Motivo** · Si se implementaran rotaciones dinámicas tendriamos problemas rotando ciertos bloques que no contienen un centro adecuado.
- **Revisión** · Se cambiará este sistema si el equipo desarrolla una forma estable de rotar cada tetrominó, no es suficiente con ser capaz de rotar uno solo, esta lógica también deberá ser estable.