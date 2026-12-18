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
