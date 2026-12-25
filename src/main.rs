mod draw;
mod game;
mod snake;

use std::fs;
use std::path::PathBuf;

use piston_window::*;

use crate::draw::Art;
use crate::game::Game;

fn best_score_file() -> Option<PathBuf> {
    Some(std::env::home_dir()?.join(".echo_snake_best"))
}

fn load_best() -> u32 {
    best_score_file()
        .and_then(|path| fs::read_to_string(path).ok())
        .and_then(|text| text.trim().parse().ok())
        .unwrap_or(0)
}

fn save_best(best: u32) {
    if let Some(path) = best_score_file() {
        if let Err(err) = fs::write(&path, best.to_string()) {
            eprintln!("Could not save the best score to {}: {err}", path.display());
        }
    }
}

fn main() {
    let mut window: PistonWindow = WindowSettings::new("Echo Snake", [draw::WIDTH, draw::HEIGHT])
        .exit_on_esc(true)
        .samples(4)
        .build()
        .unwrap();
    // Let a slow frame catch up (12 updates is 0.1 s) instead of slowing the game down.
    window.set_ups_reset(12);
    let art = Art::new(&mut window);
    let mut game = Game::new(load_best());
    let mut saved_best = game.best;

    while let Some(event) = window.next() {
        if let Some(Button::Keyboard(key)) = event.press_args() {
            game.key_pressed(key);
        }
        window.draw_2d(&event, |c, g, _| {
            clear(draw::BACKGROUND, g);
            draw::draw_game(&game, &art, &c, g);
        });
        event.update(|arg| game.update(arg.dt));

        // Saved as soon as it is beaten, so quitting mid-run keeps it.
        if game.best != saved_best {
            save_best(game.best);
            saved_best = game.best;
        }
    }
}
