use macroquad::color::{BLUE, Color, DARKGRAY, GREEN, ORANGE, PURPLE, RED, SKYBLUE, YELLOW};
use macroquad::prelude::*;
// pub grid contiene el mapa del juego, 0 = no hay bloque, > 0 = bloque
pub struct Grid {
    n_filas: u8,
    n_columnas: u8,
    pub grid: Vec<u8>,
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

    // imprimir_a_terminal() es un metodo para debugging, solo debe ejecutarse en testing
    pub fn imprimir_a_terminal(&self) {
        for j in 0..self.n_filas as usize {
            for i in 0..self.n_columnas as usize {
                print!("{}", self.grid[j * self.n_columnas as usize + i]);
            }
            println!();
        }
    }

    pub fn dibujar(&self) {
        //recorre el arreglo simulando una matriz
        for j in 0..self.n_filas as usize {
            for i in 0..self.n_columnas as usize {
                let valor_celda = self.grid[j * self.n_columnas as usize + i];
                // los offsets +1 y -1 funcionan para que renderizar lineas entre casillas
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
