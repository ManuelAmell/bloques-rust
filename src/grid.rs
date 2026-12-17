use macroquad::color::{BLUE, Color, DARKGRAY, GREEN, ORANGE, PURPLE, RED, SKYBLUE, YELLOW};
use macroquad::prelude::*;

// Si van a hacer logica, la matriz que contiene los datos del grid que sale en la interfaz
// es el atributo grid, 0 es vacio cualquier otra cosa no lo es (otras cosas son colores que
// van en orden de como se construyen abajo en el constructor new()
// no borres nada si no quieres que rust te grite y despues tener que arreglarlo
pub struct Grid {
    n_filas: u8,
    n_columnas: u8,
    pub grid: Vec<u8>, //no array2d pq alguien queria usar esto
    colores: Vec<Color>,
    tam_celda: f32,
}

impl Grid {
    pub fn new() -> Self {
        Grid {
            n_filas: 20,
            n_columnas: 10,
            tam_celda: 30.,
            grid: vec![0; 10 * 20],
            colores: vec![DARKGRAY, YELLOW, BLUE, RED, GREEN, PURPLE, ORANGE, SKYBLUE],
        }
    }

    //para debugging
    pub fn imprimir_a_terminal(&self) {
        for j in 0..self.n_filas as usize {
            for i in 0..self.n_columnas as usize {
                print!("{}", self.grid[j * self.n_columnas as usize + i]);
            }
            println!();
        }
    }

    pub fn dibujar(&self) {
        //recorre el arreglo simulando una matriz (me voy a volver loco)
        for j in 0..self.n_filas as usize {
            for i in 0..self.n_columnas as usize {
                let valor_celda = self.grid[j * self.n_columnas as usize + i];
                // Aqui +1 y -1 es para que salgan las lineas entre casillas
                draw_rectangle(
                    i as f32 * self.tam_celda + 1.,
                    j as f32 * self.tam_celda + 1.,
                    self.tam_celda - 1.,
                    self.tam_celda - 1.,
                    self.colores[valor_celda as usize],
                );
            }
            println!();
        }
    }
}
