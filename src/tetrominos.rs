//I, //0
//O, //1
//T, //2
//J, //3
//L, //4
//S, //5
//Z, //6
// "por que no un enum?" no puedes comparar un usize directo al enum

use macroquad::color::{BLUE, Color, GREEN, ORANGE, PURPLE, RED, SKYBLUE, YELLOW};
use macroquad::prelude::draw_rectangle;

pub struct Tetromino {
    tipo: u8,
    cuerpo: Vec<Vec<(u8, u8)>>,
    id_rotacion: u8,
    tam_celda: f32,
    color: Vec<Color>,
}

impl Tetromino {
    //cada bloque tiene 4 estados de rotacion, aqui se guardan las coord de estos estados
    // inshallah this code shall run
    pub fn new(tipo_tetromino: u8) -> Self {
        Tetromino {
            tipo: tipo_tetromino,
            cuerpo: construir(tipo_tetromino),
            id_rotacion: 0,
            tam_celda: 30.,
            color: vec![YELLOW, BLUE, RED, GREEN, PURPLE, ORANGE, SKYBLUE],
        }
    }

    pub fn dibujar(&self) {
        let cas = self.cuerpo[self.id_rotacion as usize].clone();

        for (i, j) in cas {
            draw_rectangle(
                j as f32 * self.tam_celda + 1.,
                i as f32 * self.tam_celda + 1.,
                self.tam_celda - 1.,
                self.tam_celda - 1.,
                self.color[self.tipo as usize],
            );
        }
    }
}

//cada bloque tiene 4 estados de rotacion, aqui se guardan las coord de estos estados
// inshallah this code shall run
fn construir(tipo_tetromino: u8) -> Vec<Vec<(u8, u8)>> {
    let tmp_vec = match tipo_tetromino {
        // ====== I =======
        0 => vec![
            vec![(1, 0), (1, 1), (1, 2), (1, 3)],
            vec![(0, 2), (1, 2), (2, 2), (3, 2)],
            vec![(2, 0), (2, 1), (2, 2), (2, 3)],
            vec![(0, 1), (1, 1), (2, 1), (3, 1)],
        ],
        // ====== O =======
        1 => vec![
            vec![(0, 0), (0, 1), (1, 0), (1, 1)],
            vec![(0, 0), (0, 1), (1, 0), (1, 1)],
            vec![(0, 0), (0, 1), (1, 0), (1, 1)],
            vec![(0, 0), (0, 1), (1, 0), (1, 1)],
        ],
        // ====== T =======
        2 => vec![
            vec![(0, 1), (1, 0), (1, 1), (1, 2)],
            vec![(0, 1), (1, 1), (1, 2), (2, 1)],
            vec![(1, 0), (1, 1), (1, 2), (2, 1)],
            vec![(0, 1), (1, 0), (1, 1), (2, 1)],
        ],
        // ====== J =======
        3 => vec![
            vec![(0, 0), (1, 0), (1, 1), (1, 2)],
            vec![(0, 1), (0, 2), (1, 1), (2, 1)],
            vec![(1, 0), (1, 1), (1, 2), (2, 2)],
            vec![(0, 1), (1, 1), (2, 0), (2, 1)],
        ],
        // ====== L =======
        4 => vec![
            vec![(0, 2), (1, 0), (1, 1), (1, 2)],
            vec![(0, 1), (1, 1), (2, 1), (2, 2)],
            vec![(1, 0), (1, 1), (1, 2), (2, 0)],
            vec![(0, 0), (0, 1), (1, 1), (2, 1)],
        ],
        // ====== S =======
        5 => vec![
            vec![(0, 1), (0, 2), (1, 0), (1, 1)],
            vec![(0, 1), (1, 1), (1, 2), (2, 2)],
            vec![(1, 1), (1, 2), (2, 0), (2, 1)],
            vec![(0, 0), (1, 0), (1, 1), (2, 1)],
        ],
        // ====== Z =======
        6 => vec![
            vec![(0, 0), (0, 1), (1, 1), (1, 2)],
            vec![(0, 2), (1, 1), (1, 2), (2, 1)],
            vec![(1, 0), (1, 1), (2, 1), (2, 2)],
            vec![(0, 1), (1, 0), (1, 1), (2, 0)],
        ],
        // ====== ERROR ========
        _ => vec![vec![(21, 21)]],
    };

    if tmp_vec[0][0] == (21, 21) {
        panic!("Algo fue mal con la logica de tetromino.");
    }

    tmp_vec
}
