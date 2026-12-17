use bloques_rust::grid::Grid;
use macroquad::prelude::*;

fn window_conf() -> Conf {
    Conf {
        // resolucion de la ventana, cambiar o hacer window_resizable: false si quieren
        window_title: "Bloques_Rust".to_owned(),
        window_width: 600,
        window_height: 600,
        ..Default::default()
    }
}
#[macroquad::main(window_conf)]
async fn main() {
    loop {
        let bg_color = Color::from_hex(0xf1f5c2);
        clear_background(bg_color);

        let grid = Grid::new();
        grid.dibujar();

        draw_text(
            ">INTERFAZ<",
            350.,
            200.,
            50.,
            DARKGRAY,
        );

        draw_text(
            "<- JUEGO",
            350.,
            300.,
            50.,
            DARKGRAY,
        );

        next_frame().await
    }
}
