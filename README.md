# Bloques en Rust

Un proyecto para aprender Rust en equipo desde cero. Ya sabemos programar en C, C++ y Python. Vamos a aprovechar esa experiencia para entender quién posee cada dato, cuándo podemos modificarlo y cómo expresar las reglas del juego con tipos.

**El reto** es construir un rompecabezas de bloques que caen. En la primera partida intentaremos cerrar tres marcos de 3 × 3 con el centro vacío. Cada marco libera sus ocho casillas. Podemos diseñar nuestras propias piezas y cambiar la meta después de probarla en papel.

**Acuerdo del equipo** · Escribimos a mano todo el código, incluidas las pruebas. Desactivamos la generación de código con IA. Podemos consultar documentación, discutir diseños y usar los diagnósticos del compilador. El repositorio ya incluye el paquete de Cargo con el tablero y las piezas en `src/`.

## Stack y colaboración

Usaremos **Rust estable y Macroquad** para el juego 2D. Cargo gestiona dependencias y pruebas. Usaremos rustfmt y Clippy para revisar el código y rust-analyzer en el editor.

> **GitHub Flow** · Creen una rama por tarea desde `main` y abran un pull request hacia `main`. No hagan commits ni push directamente a la rama principal. Esperen la aprobación de otra persona antes de integrar.

Lean la [guía de colaboración](CONTRIBUTING.md) antes de editar. Incluye un ejemplo completo, los nombres de ramas y el proceso de publicación.

## Primera sesión · 60 minutos

1. **10 min** · Cada persona comprueba su [entorno](docs/entorno.md) y abre el libro de Rust.
2. **10 min** · Dibujen un tablero pequeño. Marquen una casilla ocupada y una posición fuera del tablero. ¿Qué debería devolver una consulta en cada caso?
3. **25 min** · Una persona inicializa el paquete en una rama. Cada integrante escribe por su cuenta un ejercicio de coordenadas y compara sus decisiones con el equipo.
4. **15 min** · Revisen juntos un error del compilador. Anoten qué intentaba proteger y qué cambió en su forma de pensar.

## Mapa de documentos

Toda la documentación del repositorio. Los enlaces están en la tabla de [Recorrido](#recorrido).

```
bloques-rust/
├── README.md                    # Punto de partida (este archivo)
├── CONTRIBUTING.md              # GitHub Flow, ramas y PR
├── ROADMAP.md                   # Etapas de aprendizaje y construcción
├── .github/
│   └── pull_request_template.md # Plantilla que rellena cada PR
└── docs/
    ├── arquitectura.md          # Dónde vive cada dato y casos de prueba
    ├── convenciones.md          # Estilo y normas de código
    ├── decisiones.md            # Registro de decisiones técnicas
    ├── entorno.md               # Preparar el equipo y bibliotecas
    ├── glosario.md              # Términos de Rust
    ├── recursos.md              # Libros, guías y referencias
    ├── rust-para-cpp.md         # Equivalencias desde C, C++ y Python
    ├── ruta.md                  # Qué estudiar en cada entrega
    └── testing.md               # Cómo diseñar pruebas del juego
```

## Recorrido

| Para decidir… | Consulten |
|---|---|
| Cómo preparar el equipo y cuándo añadir gráficos | [Entorno y bibliotecas](docs/entorno.md) |
| Qué estudiar en cada entrega | [Ruta de aprendizaje](docs/ruta.md) |
| Dónde vive cada dato y qué reglas probar | [Arquitectura y casos de prueba](docs/arquitectura.md) |
| Qué aprender y construir en cada etapa | [Hoja de ruta](ROADMAP.md) |
| Cómo traducir conceptos desde C y C++ | [Rust para programadores](docs/rust-para-cpp.md) |
| Convenciones y pruebas | [Convenciones](docs/convenciones.md) · [Pruebas](docs/testing.md) |
| Términos y referencias útiles | [Glosario](docs/glosario.md) · [Recursos](docs/recursos.md) |
| Por qué elegimos estas herramientas | [Decisiones técnicas](docs/decisiones.md) |
| Cómo repartir tareas y revisar cambios | [Guía de colaboración](CONTRIBUTING.md) |
| Qué incluir al abrir un PR | [Plantilla de pull request](.github/pull_request_template.md) |

La primera entrega termina cuando podemos consultar un tablero desde pruebas sin abrir una ventana. La primera partida completa llega al final de la ruta.
