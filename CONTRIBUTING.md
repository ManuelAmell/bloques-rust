# Cómo trabajamos

**Usamos GitHub Flow.** Reservamos `main` para cambios revisados. Nadie hace commits ni push directamente a `main`, ni siquiera para corregir una errata. Cada persona crea una rama por tarea y solicita revisión mediante un pull request (PR).

En las tareas de programación, cada cambio debe enseñar algo de Rust y demostrar un comportamiento. Alternen quién escribe y quién revisa. Quien revisa predice el resultado de una prueba antes de ejecutarla y explica con sus palabras qué datos se mueven o se prestan.

## Primeras tareas para repartir

1. **Preparar Cargo** · Una persona sigue la [guía de entorno](docs/entorno.md). Otra comprueba que puede ejecutar el programa desde una copia limpia.
2. **Acordar las coordenadas** · En paralelo, dibujen las cuatro esquinas y una posición fuera de cada borde. Registren los resultados esperados.
3. **Consultar casillas** · Tras las dos tareas anteriores, acuerden cómo distinguir libre, ocupada y exterior. Una persona escribe las pruebas y otra implementa la consulta.
4. **Mover una pieza** · Intercambien roles. Verifiquen que un movimiento inválido conserva los datos.

## 1. Elijan una tarea y creen su rama

Abran o reclamen un issue. Describan el resultado esperado, las dependencias y cómo comprobarlo. Coordinen los archivos compartidos para evitar trabajo duplicado.

Con permiso de escritura, clonen el repositorio del equipo. Si contribuyen desde fuera, hagan un fork y clonen su copia. En ambos casos `origin` es el repositorio que clonaron. Si usan un fork, sincronicen primero su rama principal con la del equipo desde GitHub.

Comprueben con `git status` que no hay trabajo pendiente. Desde la raíz, actualicen la copia local y creen una rama. Este ejemplo usa el issue 12.

```bash
git switch main
git pull --ff-only origin main
git switch -c feat/12-consultar-casilla
git branch --show-current
```

Comprueben que aparece su rama antes de editar. Usen nombres breves como `fix/18-limite-izquierdo`, `test/21-pausa` o `docs/flujo-colaborativo`. Si ya editaron en `main` y aún no han hecho commit, creen la rama con `git switch -c` seguido del nombre y revisen allí los cambios.

## 2. Revisen y publiquen su trabajo

Hagan commits pequeños con un propósito claro. Seleccionen archivos concretos. Por ejemplo, para una corrección de documentación en su propia rama pueden usar estos comandos.

```bash
git status
git diff
git add README.md
git diff --cached
git commit -m "Aclara cómo preparar el entorno de Rust"
git push -u origin HEAD
```

Antes del commit, revisen que no se incluyan credenciales, archivos .env, configuraciones personales ni artefactos de target/. Una vez creado el paquete, ejecuten `cargo fmt --check`, `cargo clippy --all-targets` y `cargo test` para los cambios de Rust. Para documentación, comprueben los enlaces y la vista previa.

## 3. Abran un pull request hacia main

En GitHub elijan como destino `ManuelAmell/bloques-rust` en `main` y como origen su rama. Completen la plantilla, vinculen el issue y pidan revisión a otra persona. Si aún están experimentando, abran un borrador.

- Quien revisa reproduce el cambio, comprueba los casos límite y explica cualquier corrección que solicita.
- Quien propone responde a los comentarios y sube los ajustes con `git push` en la misma rama. El PR se actualiza automáticamente.
- Si hay conflictos, con el trabajo guardado en commits, actualicen su rama desde la principal del equipo. Para un clon directo, ejecuten `git fetch origin` y luego `git merge origin/main` desde su rama. Si usan un fork, sincronicen primero su main en GitHub. Resuelvan los conflictos con el otro autor, revisen el resultado, añadan los archivos resueltos y completen el merge con `git commit`. Si necesitan volver al punto de partida durante el conflicto, usen `git merge --abort`. Eviten el push forzado.

## 4. Integren y cierren

Integren desde GitHub solo con al menos una aprobación de otra persona sobre la versión final, conversaciones resueltas y comprobaciones satisfactorias. Después, eliminen la rama remota de la tarea, vuelvan a `main` con `git switch main` y actualicen con `git pull --ff-only origin main`. Si usan un fork, sincronicen su copia antes del pull. Creen una rama nueva para la siguiente tarea.

## Si se atascan

Lean el primer diagnóstico completo. Señalen dónde nace el valor, dónde se mueve o se presta y dónde vuelve a usarse. Reduzcan el problema a un ejercicio fuera del juego. Consulten el libro y luego pidan a un compañero que explique el diagnóstico sin escribir la solución.

Al cerrar la sesión, dejen en el issue una nota con la predicción inicial, lo que ocurrió, la referencia que ayudó y el siguiente experimento.
