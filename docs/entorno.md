# Entorno y bibliotecas

## Antes de crear el paquete

En cada equipo, comprueben por separado `rustc --version` y `cargo --version`. El primero identifica el compilador. Cargo gestiona el paquete, sus dependencias, las compilaciones y las pruebas. Si falta alguno, sigan la [instalación oficial](https://www.rust-lang.org/tools/install). Usen el canal estable y comparen versiones si algo falla solo en una máquina.

En el editor activen [rust-analyzer](https://rust-analyzer.github.io/) para consultar tipos y saltar a definiciones. Comprueben también `cargo fmt --version` y `cargo clippy --version`. Si usan rustup, pueden instalar los componentes con `rustup component add rustfmt clippy`.

## Una sola vez, en la raíz del repositorio

La persona encargada del primer cambio ejecutará [`cargo init --bin --vcs none`](https://doc.rust-lang.org/cargo/commands/cargo-init.html) cuando empiecen a programar. Cargo crea una plantilla de ejecutable. Lean cada línea y escriban su propio primer programa. Añadan /target/ a .gitignore para excluir los artefactos de compilación. Versionen el manifiesto Cargo.toml, el archivo Cargo.lock que genera Cargo para fijar las dependencias de la aplicación y los fuentes. El resto del equipo recibe estos archivos por Git.

| Pregunta durante el trabajo | Herramienta |
|---|---|
| ¿Pasan las comprobaciones de tipos y préstamos? | `cargo check` |
| ¿Qué significa un diagnóstico como E0382? | `rustc --explain E0382` |
| ¿Qué comportamiento se rompió? | `cargo test` y luego `cargo test nombre_del_caso` |
| ¿Cómo ejecuto el programa? | `cargo run` |
| ¿Qué formato o problemas comunes quedan? | `cargo fmt --check` y `cargo clippy --all-targets` |
| ¿Dónde leo las API de mis dependencias instaladas? | `cargo doc --open` |

## Dependencias por etapa

**Hasta tener una partida por turnos**, basta la [biblioteca estándar](https://doc.rust-lang.org/std/). Busquen Vec para almacenamiento contiguo, slice para vistas prestadas y Duration para intervalos. Una secuencia fija de piezas permite repetir fallos sin introducir azar.

**Al abrir la ventana**, la propuesta es [Macroquad](https://docs.rs/macroquad/latest/macroquad/). Permite trabajar con figuras simples, teclado y tiempo. Revisen los [requisitos de plataforma](https://github.com/not-fl3/macroquad#readme) y añadan la dependencia con `cargo add macroquad` en una rama propia. Consulten shapes, input, time y window. Distingan una pulsación de una tecla mantenida. Lean la documentación de la versión que resolvió Cargo.

Antes de incorporar otra biblioteca, escriban qué problema observan, qué ofrece ya la biblioteca estándar y qué dependencia nueva se introduce. Revisen el árbol con `cargo tree`.
