# Ruta de aprendizaje

Usen [The Rust Programming Language](https://doc.rust-lang.org/book/) por capítulos. Para practicar fuera del repositorio, elijan ejercicios del mismo tema en [Rustlings](https://github.com/rust-lang/rustlings). Avancen cuando otra persona pueda repetir la demostración y explicar las decisiones.

## 0 · Coordenadas y compilador

Lean los capítulos 1 y 3. Practiquen variables, mutabilidad explícita, funciones, expresiones y enteros con signo. Escriban un ejercicio que describa la posición de una casilla. Prueben una coordenada negativa.

**Para discutir** · En Python un índice negativo puede referirse al final de una lista. ¿Qué significa aquí? ¿Cuándo es válido convertir una coordenada a usize, el tipo usado para indexar una colección?

## 1 · Un tablero consultable

Lean los capítulos 4, 5, 8.1 y 11 sobre propiedad, estructuras, vectores y pruebas. Comparen un arreglo de tamaño fijo con un Vec, cercano a std::vector de C++. Hagan una consulta que permita seguir usando el tablero después.

**Experimento** · Pasen un Vec por valor e intenten usar el original después. Predigan el resultado antes de compilar. En Rust mover el Vec deja la variable de origen inutilizable hasta reasignarla. Comparen con asignar una lista de Python a otro nombre. Repitan con un entero que implemente Copy.

**Salida** · Dos pruebas distinguen una casilla libre de una ocupada. Expliquen quién conserva el tablero.

## 2 · Movimiento sin perder datos

Lean los capítulos 4.2, 6 y 9. Un préstamo compartido permite observar. Un préstamo mutable da acceso exclusivo mientras esté activo. Identifiquen el último uso de cada referencia. Antes de añadir clone para resolver un error, expliquen por qué necesitan dos valores independientes.

Exploren enum y match para representar acciones. Option expresa ausencia y Result conserva un motivo de error. Decidan cómo distinguir una posición exterior de una celda interior vacía.

**Salida** · Una pieza puede desplazarse. Un intento rechazado conserva el estado anterior. Expliquen si chocar con una pared es un error del programa.

## 3 · Una partida por turnos

Lean el capítulo 7 y repasen el 11. Agrupen responsabilidades en módulos. Limiten la visibilidad de los datos que puedan dejar el tablero en un estado inválido. Usen una secuencia conocida de acciones para representar una partida corta.

**Salida** · Demuestren en pruebas un marco válido, otro incompleto y el fin de partida. Cambien una regla deliberadamente y comprueben que alguna prueba falla. Deshagan ese cambio.

## 4 · Tiempo, teclado y dibujo

Consulten la [guía de bibliotecas](entorno.md). Estudien los iteradores del capítulo 13 para recorrer casillas. Lean el capítulo 10 sobre traits cuando tengan dos comportamientos que quieran tratar de forma uniforme.

**Salida** · Dos personas juegan sin instrucciones verbales, pausan y reinician. Comprueben que una máquina que dibuja más cuadros por segundo mantiene la misma velocidad de caída. Anoten una mejora y un concepto de Rust que aún les cueste explicar.
