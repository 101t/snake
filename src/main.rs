// Players should not see a console window behind the game.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod audio;
mod draw;
mod game;
mod settings;
mod snake;

use piston_window::*;
use winit::window::Icon;

use crate::audio::Audio;
use crate::draw::Art;
use crate::game::{Game, Sound};
use crate::settings::Settings;

fn main() {
    let mut window: PistonWindow = WindowSettings::new("Nomsi", [draw::WIDTH, draw::HEIGHT])
        .samples(4)
        .build()
        .unwrap();
    let icon = Icon::from_rgba(include_bytes!("../assets/icon-64.rgba").to_vec(), 64, 64);
    window.window.window.set_window_icon(icon.ok());
    // Let a slow frame catch up (12 updates is 0.1 s) instead of slowing the game down.
    window.set_ups_reset(12);

    let art = Art::new(&mut window);
    let audio = Audio::new();
    let mut settings = Settings::load();
    let mut saved = settings.clone();
    let mut game = Game::new(settings.best);
    // The selected row while the settings screen is open.
    let mut menu: Option<usize> = None;

    while let Some(event) = window.next() {
        if let Some(Button::Keyboard(key)) = event.press_args() {
            match (menu, key) {
                (_, Key::M) => settings.muted = !settings.muted,
                (Some(row), _) => {
                    menu = settings.menu_key(row, key);
                    // The voice row answers in Nomsi's voice, so its volume can be judged.
                    let voice_changed = row == 0 && menu == Some(0);
                    audio.play(if voice_changed { Sound::Happy } else { Sound::Click }, &settings);
                }
                (None, Key::Escape) => window.set_should_close(true),
                (None, Key::O) => {
                    game.pause();
                    menu = Some(0);
                    audio.play(Sound::Click, &settings);
                }
                (None, _) => game.key_pressed(key),
            }
        }
        window.draw_2d(&event, |c, g, _| {
            clear(draw::BACKGROUND, g);
            draw::draw_game(&game, &settings, menu, &art, &c, g);
        });
        event.update(|arg| {
            if menu.is_none() {
                game.update(arg.dt);
            }
        });
        for sound in game.sounds.drain(..) {
            audio.play(sound, &settings);
        }

        // Saved as soon as something changes, so quitting mid-run loses nothing.
        settings.best = game.best;
        if settings != saved {
            settings.save();
            saved = settings.clone();
        }
    }
}
