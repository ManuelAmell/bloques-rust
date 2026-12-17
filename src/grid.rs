use macroquad::color::{Color, BLACK, DARKGRAY, RED, YELLOW, BLUE, GREEN, PURPLE, ORANGE, SKYBLUE};

pub struct Grid {
    n_filas: u8,
    n_columnas: u8,
    grid: Vec<u8>, //no array2d pq alguien queria usar esto
    colores: Vec<Color>
}

impl Grid {
    pub fn new() -> Self {
        Grid {
            n_filas: 20,
            n_columnas: 10,
            grid: vec![0; 10 * 20],
            colores: vec![BLACK, YELLOW, BLUE, RED, GREEN, PURPLE, ORANGE, SKYBLUE]
        }
    }

    pub fn imprimir_a_terminal(&self) {
        for j in 0..self.n_filas as usize {
            for i in 0..self.n_columnas as usize {
                print!("{}", self.grid[j * self.n_columnas as usize + i]);
            }
            println!();
        }
    }
}
