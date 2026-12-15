# Cómo trabajamos

Cada cambio debe enseñar algo de Rust y demostrar un comportamiento. Alternen quién escribe y quién revisa. Quien revisa predice el resultado de una prueba antes de ejecutarla y explica con sus palabras qué datos se mueven o se prestan.

## Primeras tareas para repartir

1. **Preparar Cargo** · Una persona sigue la [guía de entorno](docs/entorno.md). Otra comprueba que puede ejecutar el programa desde una copia limpia.
2. **Acordar las coordenadas** · En paralelo, dibujen las cuatro esquinas y una posición fuera de cada borde. Registren los resultados esperados.
3. **Consultar casillas** · Tras las dos tareas anteriores, acuerden cómo distinguir libre, ocupada y exterior. Una persona escribe las pruebas y otra implementa la consulta.
4. **Mover una pieza** · Intercambien roles. Verifiquen que un movimiento inválido conserva los datos.

## De la tarea a la revisión

- Abran un issue con objetivo, concepto de Rust, ejemplo de entrada y resultado observable. Indiquen de qué tarea depende.
- Actualicen main y creen una rama corta por tarea, por ejemplo tablero/consulta. Acuerden quién modifica los archivos compartidos.
- Hagan commits pequeños. Antes de abrir la solicitud de cambios, revisen el diff y ejecuten las comprobaciones de formato, Clippy y pruebas de la guía de entorno cuando exista el paquete.
- En la solicitud incluyan cómo reproducir el cambio, qué caso límite probaron, qué aprendieron y qué duda queda. Vinculen el issue.
- Otra persona ejecuta las pruebas y revisa la autoría manual del código y las pruebas. Integren en main cuando ambos entiendan el cambio.

## Si se atascan

Lean el primer diagnóstico completo. Señalen dónde nace el valor, dónde se mueve o se presta y dónde vuelve a usarse. Reduzcan el problema a un ejercicio fuera del juego. Consulten el libro y luego pidan a un compañero que explique el diagnóstico sin escribir la solución.

Al cerrar la sesión, dejen en el issue una nota con la predicción inicial, lo que ocurrió, la referencia que ayudó y el siguiente experimento.
