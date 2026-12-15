# Convenciones del proyecto

Estas convenciones ayudan a que el código sea fácil de leer. Si una dificulta el aprendizaje, discútanlo en el PR y actualicen este documento.

## Rust

- Usen nombres descriptivos en inglés para símbolos, siguiendo el uso habitual del ecosistema Rust. La documentación del equipo puede estar en español.
- `snake_case` para funciones, variables, módulos y archivos. `UpperCamelCase` para tipos y traits. `SCREAMING_SNAKE_CASE` para constantes.
- Dejen que `rustfmt` aplique el formato estándar.
- Prefieran tipos pequeños y nombres que expliquen el dominio.
- Mantengan la lógica del juego separada de la ventana de Macroquad para probarla sin interfaz.
- No silencien advertencias sin explicar la razón en el PR.
- No usen `unwrap` o `expect` en la lógica normal del juego sin explicar por qué el fallo es imposible.
- No usen `clone` como arreglo automático al ownership. Primero decidan quién posee el valor y quién solo necesita observarlo.
- Comenten el motivo de decisiones poco obvias, sin repetir literalmente el código.

## Cambios y documentación

- Un PR aborda una tarea y vincula su issue cuando exista.
- Los commits describen el cambio con un verbo claro, por ejemplo `Documenta el flujo de trabajo`.
- Actualicen la documentación si cambia cómo compilar, jugar o contribuir.
- No incluyan secretos, configuración local del editor ni `target/`.
- Todo el código y pruebas del juego se escriben a mano. Consultar documentación y discutir ideas está bien.
