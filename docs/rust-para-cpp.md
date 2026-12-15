# Rust para quienes conocen C, C++ y Python

Consulten también [The Rust Programming Language](https://doc.rust-lang.org/book/). Esta tabla relaciona intuiciones previas con conceptos de Rust.

| Idea conocida | En Rust |
|---|---|
| Inferencia de `auto` o Python | Rust infiere tipos en muchos casos, pero es estáticamente tipado. |
| `const` de C++ | Las variables son inmutables por defecto. Se escribe `mut` cuando se necesita modificarlas. |
| Copiar un puntero o referencia | Cada valor tiene un dueño. Pasar `Vec` o `String` por valor normalmente mueve el valor y el nombre anterior deja de poder usarlo. |
| Referencia a objeto | `&T` permite observar. `&mut T` permite modificar con acceso exclusivo mientras viva el préstamo. |
| `nullptr`, `None` o sentinela | `Option<T>` expresa explícitamente que el valor puede faltar. |
| Excepción o código de error | `Result<T, E>` representa éxito o error. `?` propaga errores compatibles. |
| Clase con herencia | `struct` guarda datos, `impl` define métodos y `trait` describe comportamiento. No hay herencia de clases. |
| Acceso a índice incierto | `get` devuelve `Option`, que permite tratar los límites sin asumir que el índice existe. |
| `malloc/free` | Ownership y lifetimes determinan cuándo se libera un valor en el caso común. |

## Experimentos para hacer a mano

1. Asignen un `Vec` a otro nombre e intenten usar ambos. Lean el diagnóstico y expliquen el movimiento.
2. Repitan con un entero pequeño e investiguen por qué puede copiarse.
3. Pasen una referencia compartida a una función y observen que el dueño conserva el valor.
4. Construyan un `Option` y usen `match` para cubrir ambas posibilidades.
5. Hagan que una función devuelva `Result` y manejen los dos resultados.

No añadan `.clone()` o `.unwrap()` para silenciar un error sin explicar la duplicación o qué ocurre si falta el valor o aparece un error.
