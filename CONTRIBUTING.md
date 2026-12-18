# Cómo contribuir: una rama por tarea y merge directo a `main`

**Una tarea, una rama corta y un merge a `main` hecho por quien hizo el trabajo.** No abrimos pull requests (PR). Cada persona trabaja y hace push en su propia rama. Cuando la tarea está lista y las comprobaciones pasan, la integra en `main` y publica.

Un *commit* guarda un cambio en su copia local. Un *push* publica los commits de una rama. Un *merge* une el historial de su rama con `main`.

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

Escribimos a mano la implementación y las pruebas. Desactivamos la generación de código con IA. Quien integra un cambio en `main` debe poder explicarlo, incluidos los movimientos y préstamos de datos.

## Qué rama elegir

`main` es la única rama permanente. Todas las tareas comienzan desde la última versión de `main` y vuelven a ella con un merge. No se hacen commits directamente en `main`: solo se integran ramas terminadas. El prefijo describe el propósito de la rama. El número identifica el issue.

| Trabajo | Ejemplo |
|---|---|
| Funcionalidad | `feat/12-consultar-casilla` |
| Corrección de un error | `fix/18-limite-izquierdo` |
| Pruebas | `test/21-pausa` |
| Documentación | `docs/24-entorno` |
| Mejora interna sin cambiar el comportamiento | `refactor/27-tablero` |

Cada persona hace push solo a sus propias ramas y a `main`. No hagan push a la rama de otra persona sin acordarlo antes.

## Preparación del equipo

Todas las personas del equipo necesitan permiso de escritura en el repositorio, porque integran sus cambios en `main` sin PR. En GitHub, si `main` está protegida, desactiven la regla que exige un PR. Conserven el bloqueo del push forzado y del borrado de `main`.

Los ejemplos suponen que `origin` apunta al repositorio del equipo: `git@github.com:ManuelAmell/bloques-rust.git`.

## Ejemplo completo de una contribución

### 1. Reservar la tarea

Comenten en el issue qué van a hacer, cómo demostrarán el resultado y de qué depende. Una tarea por rama. Si dos personas necesitan editar el mismo archivo, acuerden antes qué parte tocará cada una.

Supongamos que el issue 12 pide documentar cómo consultar una casilla. Comprueben con `git status` que no quedan cambios pendientes. Desde la raíz del clon ejecuten lo siguiente.

```bash
git fetch origin
git switch --no-track -c docs/12-consulta origin/main
git branch --show-current
```

La última línea debe mostrar `docs/12-consulta`. Así empiezan desde la última copia descargada de `main` aunque su rama local esté atrasada.

### 2. Trabajar y publicar la rama

Después de editar, revisen los cambios y seleccionen solo los archivos de la tarea. Adapten el nombre del archivo y el mensaje a su caso.

```bash
git diff
git add README.md
git diff --cached
git commit -m "docs: documenta los resultados de consultar una casilla"
git push -u origin docs/12-consulta
```

Hagan commits pequeños y publiquen su rama a menudo para que el equipo vea el avance. Revisen que no incluyan credenciales, archivos .env, configuraciones personales ni `target/`. En documentación, revisen enlaces y vista previa. Para cambios de Rust, comprueben lo siguiente.

```bash
cargo fmt --check
cargo clippy --all-targets
cargo test
```

### 3. Integrar en `main`

Primero traigan a su rama lo último de `main` y resuelvan ahí cualquier conflicto. Así `main` nunca queda rota.

```bash
git fetch origin
git merge origin/main
cargo test
```

Si todo pasa, integren su rama en `main` y publiquen.

```bash
git switch main
git pull --ff-only origin main
git merge --no-ff docs/12-consulta
git push origin main
```

`--no-ff` deja un commit de merge que agrupa la tarea en el historial. Si `git push` es rechazado porque alguien publicó antes, repitan `git pull --no-rebase origin main`, vuelvan a ejecutar las pruebas y hagan push de nuevo.

Avisen en el issue qué integraron y cómo comprobarlo. Cualquier compañero puede revisar el cambio después en `main` y abrir un issue si encuentra un problema.

### 4. Cerrar la tarea

Eliminen la rama de la tarea y cierren el issue si sigue abierto.

```bash
git push origin --delete docs/12-consulta
git branch -d docs/12-consulta
git fetch --prune origin
```

Si Git rechaza el borrado, comprueben si quedan commits sin integrar antes de continuar. Para la próxima tarea, creen una rama nueva desde `origin/main`.

## Cómo publicar una versión

Cuando el equipo acuerde publicar, prueben `main`, actualicen el número de versión y las notas en una rama corta e intégrenla como cualquier otra tarea. Después etiqueten el commit verificado de `main`, por ejemplo con `git tag v0.1.0` y `git push origin v0.1.0`. Una corrección urgente sigue el mismo flujo con una rama `fix/`.

## Errores frecuentes

- **Empecé a editar en main sin hacer commit.** Creen su rama con `git switch -c docs/mi-tarea` antes del primer commit. Comprueben la rama y los archivos con `git status`.
- **Hice commit en main por error y no he hecho push.** Creen la rama en ese punto con `git branch docs/mi-tarea`, devuelvan `main` al remoto con `git reset --hard origin/main` y sigan en `git switch docs/mi-tarea`.
- **Mi rama tiene conflictos con main.** Guarden el trabajo en commits. Desde su rama ejecuten `git fetch origin` y `git merge origin/main`. Acuerden la resolución con el otro autor, revisen los archivos, añádanlos con `git add`, completen el merge con `git commit`, repitan las pruebas y hagan `git push`. Para cancelar un merge en conflicto usen `git merge --abort`.
- **Integré algo que rompe main.** No usen push forzado. Deshagan el merge con `git revert -m 1 <commit-del-merge>`, publiquen `main` y corrijan el problema en su rama.

## Primeras tareas para repartir

1. **Preparar Cargo** · Una persona sigue la [guía de entorno](docs/entorno.md). Otra comprueba que puede ejecutar el programa desde una copia limpia.
2. **Acordar las coordenadas** · En paralelo, dibujen las cuatro esquinas y una posición fuera de cada borde. Registren los resultados esperados.
3. **Consultar casillas** · Tras las dos tareas anteriores, acuerden cómo distinguir libre, ocupada y exterior. Una persona escribe las pruebas y otra implementa la consulta.
4. **Mover una pieza** · Intercambien roles. Verifiquen que un movimiento inválido conserva los datos.

## Si se atascan

Lean el primer diagnóstico completo. Señalen dónde nace el valor, dónde se mueve o se presta y dónde vuelve a usarse. Reduzcan el problema a un ejercicio fuera del juego. Consulten el libro y luego pidan a un compañero que explique el diagnóstico sin escribir la solución.

Al cerrar la sesión, dejen en el issue una nota con la predicción inicial, lo que ocurrió, la referencia que ayudó y el siguiente experimento.
