# Pruebas del juego

Las pruebas describen el comportamiento esperado y sirven para aprender a expresar reglas. Escriban cada prueba a mano y mantengan la lógica comprobable sin abrir la ventana de Macroquad.

## Cómo diseñar un caso

1. Dibujen el estado inicial y sus dimensiones.
2. Elijan una acción y un resultado observable.
3. Incluyan un caso válido, uno de límite y uno rechazado cuando aplique.
4. Verifiquen tanto el resultado como que una acción inválida preserve el estado.
5. Ejecuten la prueba y expliquen qué regla protege.

Cuando exista Cargo, ejecuten `cargo test`. Para una prueba concreta pueden usar `cargo test nombre_del_caso`. Eviten usar tiempo real o secuencias aleatorias en las primeras pruebas. Usen tiempo controlado y piezas conocidas para obtener resultados repetibles.
