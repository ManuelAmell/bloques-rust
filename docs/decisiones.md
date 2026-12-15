# Decisiones técnicas

Registramos decisiones que afectan a todo el equipo. Una nota debe incluir fecha, decisión, motivo, alternativas consideradas y cuándo revisarla. Conversen el cambio en un issue o PR antes de reemplazar una decisión.

## 2026-12-15 · Macroquad como biblioteca gráfica

- **Decisión** · Usar Macroquad para ventana, entrada, tiempo y dibujo 2D.
- **Motivo** · Permite aprender Rust y desarrollar el juego con una API gráfica compacta.
- **Límite** · El núcleo de reglas permanece independiente de la biblioteca y se prueba sin ventana.
- **Revisión** · Reevaluar si una necesidad concreta del proyecto no puede cubrirse razonablemente.

## 2026-12-15 · GitHub Flow

- **Decisión** · Mantener `main` como rama permanente. Las tareas usan ramas cortas y se integran por PR revisado.
- **Motivo** · El equipo practica cambios pequeños y revisión entre compañeros con un flujo simple.
- **Revisión** · Cambiar solo si el ritmo de publicación exige un flujo de versiones distinto.
