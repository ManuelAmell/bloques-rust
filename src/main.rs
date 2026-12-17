use bloques_rust::grid::Grid;
use macroquad::prelude::*;

#[macroquad::main("Bloques_Rust")]
async fn main() {
    loop {
        let bg_color = Color::from_hex(0x2E4057);
        clear_background(bg_color);
        draw_rectangle(1., 1., 1., 1., RED);

        next_frame().await
    }
}
