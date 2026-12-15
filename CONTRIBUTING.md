# Cómo contribuir con GitHub Flow

**Una tarea, una rama corta y un pull request (PR) hacia `main`.** Nadie hace commits ni push directamente a `main`, ni siquiera para corregir una errata. La idea es que la rama principal se mantenga estable y que otra persona revise cada cambio.

Un *commit* guarda un cambio en su copia local. Un *push* publica los commits de su rama. Un *pull request* (PR) pide al equipo revisar e integrar esos cambios. En GitHub, **base** es la rama que recibe el cambio y **compare** es la que lo aporta.

## Stack del proyecto

| Herramienta | Para qué la usamos |
|---|---|
| Rust estable y biblioteca estándar | Reglas, estado, colecciones y pruebas del juego |
| [Macroquad](https://docs.rs/macroquad/latest/macroquad/) | Ventana, teclado, tiempo y dibujo 2D |
| Cargo | Dependencias, compilación, ejecución y pruebas |
| rustfmt y Clippy | Formato y detección de problemas comunes |
| rust-analyzer | Consultar tipos, navegar definiciones y leer diagnósticos en el editor |
| Git y GitHub | Historial, ramas, issues, revisión y versiones |

Primero practicamos Rust con el tablero y las pruebas. Incorporamos Macroquad al crear la ventana. Las reglas deben poder probarse sin gráficos. Consulten [instalación y comandos](docs/entorno.md), [arquitectura](docs/arquitectura.md) y [ruta de aprendizaje](docs/ruta.md).

Escribimos a mano la implementación y las pruebas. Desactivamos la generación de código con IA. Quien revisa debe poder explicar el cambio, incluidos los movimientos y préstamos de datos.

## Qué rama elegir

`main` es la única rama permanente. Todas las tareas comienzan desde la última versión de `main` y vuelven a ella mediante un PR. El prefijo describe el propósito de la rama. El número identifica el issue.

| Trabajo | Ejemplo |
|---|---|
| Funcionalidad | `feat/12-consultar-casilla` |
| Corrección de un error | `fix/18-limite-izquierdo` |
| Pruebas | `test/21-pausa` |
| Documentación | `docs/24-entorno` |
| Mejora interna sin cambiar el comportamiento | `refactor/27-tablero` |

## Preparación del equipo

Recomendamos proteger `main` en GitHub, exigir un PR con al menos una aprobación de otra persona y bloquear el push forzado y el borrado. Estas opciones se configuran por separado en GitHub.

Los ejemplos suponen que tienen permiso de escritura y que `origin` apunta al repositorio del equipo. Si trabajan desde un fork, `origin` será su copia. Añadan el repositorio del equipo una sola vez con `git remote add upstream https://github.com/ManuelAmell/bloques-rust.git`. En ese caso usen `upstream` para obtener los cambios del equipo y `origin` para publicar su rama.

## Ejemplo completo de una contribución

### 1. Reservar la tarea

Comenten en el issue qué van a hacer, cómo demostrarán el resultado y de qué depende. Una tarea por rama. Si dos personas necesitan editar el mismo archivo, acuerden antes qué parte tocará cada una.

Supongamos que el issue 12 pide documentar cómo consultar una casilla. Comprueben con `git status` que no quedan cambios pendientes. Desde la raíz del clon ejecuten lo siguiente.

```bash
git fetch origin
git switch --no-track -c docs/12-consulta origin/main
git branch --show-current
```

La última línea debe mostrar `docs/12-consulta`. Así empiezan desde la última copia descargada de `main` aunque su rama local esté atrasada. En un fork usen `git fetch upstream` y `upstream/main` como punto de partida.

### 2. Revisar y publicar la rama

Después de editar el README, revisen los cambios y seleccionen solo los archivos de la tarea. Adapten el nombre del archivo y el mensaje a su caso.

```bash
git diff
git add README.md
git diff --cached
git commit -m "Documenta los resultados de consultar una casilla"
git push -u origin docs/12-consulta
```

Hagan commits pequeños. Revisen que no incluyan credenciales, archivos .env, configuraciones personales ni target/. En documentación, revisen enlaces y vista previa. Para cambios de Rust, una vez creado el paquete, comprueben lo siguiente.

```bash
cargo fmt --check
cargo clippy --all-targets
cargo test
```

### 3. Pedir revisión

Abran un PR en el repositorio del equipo. Para este ejemplo elijan **base = main** y **compare = docs/12-consulta**. Revisen el destino aunque GitHub sugiera otro. Vinculen el issue, expliquen cómo comprobar el cambio y pidan revisión a otra persona.

Quien revisa reproduce el resultado y comenta las dudas. Quien propone hace los ajustes en la misma rama, crea otro commit y ejecuta `git push`. El PR se actualiza. Integren cuando se hayan resuelto los comentarios, pasen las comprobaciones y otra persona apruebe la versión final.

### 4. Cerrar la tarea

Verifiquen que el PR aparece integrado, eliminen la rama remota de la tarea y cierren el issue si sigue abierto. Para volver a la rama principal en un clon directo ejecuten lo siguiente.

```bash
git fetch --prune origin
git switch main
git pull --ff-only origin main
git branch -d docs/12-consulta
```

Si Git rechaza el borrado, comprueben si quedan commits pendientes antes de continuar. Para la próxima tarea, creen una rama nueva.

## Cómo publicar una versión

Cuando el equipo acuerde publicar, prueben la versión candidata y revisen el número de versión y las notas mediante un PR normal. Tras integrarlo, etiqueten el commit verificado de `main` en GitHub, por ejemplo `v0.1.0`. Una corrección urgente sigue el mismo flujo de rama corta, revisión y PR.

## Errores frecuentes

- **Empecé a editar en main sin hacer commit.** Creen su rama con `git switch -c docs/mi-tarea` antes del primer commit. Comprueben la rama y los archivos con `git status`.
- **Mi rama tiene conflictos con main.** Guarden el trabajo en commits. Desde su rama de tarea ejecuten `git fetch origin` y `git merge origin/main`. Si usan un fork, sustituyan `origin` por `upstream` en esos dos comandos. Acuerden la resolución con el otro autor, revisen los archivos, añádanlos con `git add`, completen el merge con `git commit`, repitan las pruebas y hagan `git push`. Para cancelar un merge en conflicto usen `git merge --abort`.
- **El PR incluye archivos de otra tarea.** Revisen la base y la pestaña de archivos modificados. Separen los cambios antes de solicitar otra revisión. Eviten el push forzado.

## Primeras tareas para repartir

1. **Preparar Cargo** · Una persona sigue la [guía de entorno](docs/entorno.md). Otra comprueba que puede ejecutar el programa desde una copia limpia.
2. **Acordar las coordenadas** · En paralelo, dibujen las cuatro esquinas y una posición fuera de cada borde. Registren los resultados esperados.
3. **Consultar casillas** · Tras las dos tareas anteriores, acuerden cómo distinguir libre, ocupada y exterior. Una persona escribe las pruebas y otra implementa la consulta.
4. **Mover una pieza** · Intercambien roles. Verifiquen que un movimiento inválido conserva los datos.

## Si se atascan

Lean el primer diagnóstico completo. Señalen dónde nace el valor, dónde se mueve o se presta y dónde vuelve a usarse. Reduzcan el problema a un ejercicio fuera del juego. Consulten el libro y luego pidan a un compañero que explique el diagnóstico sin escribir la solución.

Al cerrar la sesión, dejen en el issue una nota con la predicción inicial, lo que ocurrió, la referencia que ayudó y el siguiente experimento.
