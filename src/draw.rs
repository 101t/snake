// Drawing calls pass colour, place, art, transform and target; bundling them would only hide that.
#![allow(clippy::too_many_arguments)]

use piston_window::types::{Color, Matrix2d};
use piston_window::*;

use crate::game::{Game, Phase, CHARGE_MAX, COLS, COMBO_SECS, ECHO_SECS, ROWS};
use crate::settings::{Settings, MAX_VOLUME};
use crate::snake::Pos;

const CELL: f64 = 30.0;
const MARGIN: f64 = 20.0;
const HUD: f64 = 60.0;
const BOARD_W: f64 = COLS as f64 * CELL;
const BOARD_H: f64 = ROWS as f64 * CELL;
pub const WIDTH: f64 = BOARD_W + 2.0 * MARGIN;
pub const HEIGHT: f64 = BOARD_H + HUD + 2.0 * MARGIN;

pub const BACKGROUND: Color = [0.08, 0.09, 0.18, 1.0];
const BOARD: Color = [0.15, 0.18, 0.32, 1.0];
const BOARD_ALT: Color = [0.18, 0.21, 0.37, 1.0];
const FRAME: Color = [0.35, 0.48, 0.8, 1.0];
const HEAD: Color = [0.55, 1.0, 0.9, 1.0];
const TAIL: Color = [0.6, 0.45, 1.0, 1.0];
const FOOD: Color = [1.0, 0.4, 0.6, 1.0];
const ECHO: Color = [1.0, 0.6, 0.25, 1.0];
const GOLD: Color = [1.0, 0.88, 0.5, 1.0];
const TEXT: Color = [0.92, 0.96, 1.0, 1.0];
const MOUTH: Color = [0.55, 0.12, 0.3, 1.0];
const TONGUE: Color = [1.0, 0.5, 0.65, 1.0];
const INK: Color = [0.1, 0.1, 0.25, 1.0];
const WHITE: Color = [1.0; 4];
const BALLS: [Color; 5] = [
    FOOD,
    [1.0, 0.8, 0.3, 1.0],
    [0.5, 0.8, 1.0, 1.0],
    [0.7, 1.0, 0.45, 1.0],
    [0.85, 0.6, 1.0, 1.0],
];
const DIM: Color = [0.65, 0.73, 0.88, 1.0];

/// Shapes made once at startup and tinted when drawn. The library uploads every vertex on its
/// own, so drawing text, circles and the checkerboard as geometry drops the game to 10 fps.
pub struct Art {
    font: G2dTexture,
    disc: G2dTexture,
    echo: G2dTexture,
    checker: G2dTexture,
    happy_eye: G2dTexture,
    dizzy_eye: G2dTexture,
}

const GLYPH_CELL: u32 = 6;
const FIRST_GLYPH: u8 = b' ';
const LAST_GLYPH: u8 = b'Z';
const SPRITE: u32 = 48;

impl Art {
    pub fn new(window: &mut PistonWindow) -> Art {
        let mut context = window.create_texture_context();
        let mut texture = |w: u32, h: u32, filter: Filter, alpha: &dyn Fn(u32, u32) -> f64| {
            let pixels: Vec<u8> = (0..h)
                .flat_map(|y| (0..w).map(move |x| (x, y)))
                .map(|(x, y)| (alpha(x, y).clamp(0.0, 1.0) * 255.0) as u8)
                .collect();
            Texture::from_memory_alpha(&mut context, &pixels, w, h, &TextureSettings::new().filter(filter))
                .expect("could not create a texture")
        };
        let glyphs = (LAST_GLYPH - FIRST_GLYPH + 1) as u32;
        let half = SPRITE as f64 / 2.0;
        let from_center = move |v: u32| v as f64 + 0.5 - half;
        Art {
            font: texture(glyphs * GLYPH_CELL, GLYPH_CELL, Filter::Nearest, &|x, y| {
                let rows = glyph((FIRST_GLYPH + (x / GLYPH_CELL) as u8) as char);
                let bit = rows.get(y as usize).and_then(|r| r.as_bytes().get((x % GLYPH_CELL) as usize));
                if bit == Some(&b'#') { 1.0 } else { 0.0 }
            }),
            disc: texture(SPRITE, SPRITE, Filter::Linear, &|x, y| half - from_center(x).hypot(from_center(y))),
            // A cross marks danger by shape as well as colour.
            echo: texture(SPRITE, SPRITE, Filter::Linear, &|x, y| {
                let (dx, dy) = (from_center(x).abs(), from_center(y).abs());
                let cross = if dx.max(dy) < half * 0.45 { 3.0 - (dx - dy).abs() } else { 0.0 };
                cross.max(0.3)
            }),
            happy_eye: texture(SPRITE, SPRITE, Filter::Linear, &|x, y| {
                let (dx, dy) = (from_center(x), from_center(y));
                if dy < half * 0.3 { 5.0 - (dx.hypot(dy) - half * 0.7).abs() } else { 0.0 }
            }),
            dizzy_eye: texture(SPRITE, SPRITE, Filter::Linear, &|x, y| {
                let (dx, dy) = (from_center(x).abs(), from_center(y).abs());
                if dx.max(dy) < half * 0.9 { 6.0 - (dx - dy).abs() } else { 0.0 }
            }),
            checker: texture(COLS as u32, ROWS as u32, Filter::Nearest, &|x, y| ((x + y) % 2) as f64),
        }
    }
}

pub fn draw_game(game: &Game, settings: &Settings, menu: Option<usize>, art: &Art, c: &Context, g: &mut G2d) {
    // Scale to fit, centred, so the window can be resized freely.
    let [view_w, view_h] = c.get_view_size();
    let scale = (view_w / WIDTH).min(view_h / HEIGHT);
    let screen = c
        .transform
        .trans((view_w - WIDTH * scale) / 2.0, (view_h - HEIGHT * scale) / 2.0)
        .scale(scale, scale);

    draw_hud(game, art, screen, g);
    let footer = if settings.muted { "MUTED   M: SOUND ON   O: SETTINGS" } else { "M: MUTE   O: SETTINGS" };
    draw_centered(DIM, footer, 0.0, 2.0, art, screen.trans(MARGIN, HEIGHT - 14.0), g);

    let shake = if settings.shake { game.shake * game.shake * 10.0 } else { 0.0 };
    let board = screen.trans(
        MARGIN + shake * (game.clock * 71.0).sin(),
        MARGIN + HUD + shake * (game.clock * 93.0).cos(),
    );
    draw_board(art, board, g);
    for echo in &game.echoes {
        draw_echo(echo.pos, (echo.ttl / ECHO_SECS).sqrt(), game.clock, art, board, g);
    }
    if let Some(row) = menu {
        draw_menu(settings, row, art, board, g);
        return;
    }
    if game.phase == Phase::Ready {
        draw_title(game.clock, art, board, g);
        return;
    }
    draw_nomsi(game, art, board, g);
    for p in &game.particles {
        let r = 5.0 * p.life;
        disc(fade(p.color, p.life), p.x * CELL, p.y * CELL, r, art, board, g);
    }
    for p in &game.popups {
        let half = text_width(p.word, 3.0) / 2.0;
        let x = (p.x * CELL).clamp(half + 4.0, BOARD_W - half - 4.0) - half;
        draw_text(fade(WHITE, (p.life * 3.0).min(1.0)), p.word, x, (p.y * CELL).max(4.0), 3.0, art, board, g);
    }
    draw_overlay(game, art, board, g);
}

fn draw_board(art: &Art, t: Matrix2d, g: &mut G2d) {
    rectangle(FRAME, [-3.0, -3.0, BOARD_W + 6.0, BOARD_H + 6.0], t, g);
    rectangle(BOARD, [0.0, 0.0, BOARD_W, BOARD_H], t, g);
    sprite(&art.checker, BOARD_ALT, [0.0, 0.0, BOARD_W, BOARD_H], t, g);
}

fn draw_hud(game: &Game, art: &Art, screen: Matrix2d, g: &mut G2d) {
    let t = screen.trans(MARGIN, MARGIN);
    draw_text(DIM, "SCORE", 0.0, 0.0, 2.0, art, t, g);
    draw_text(TEXT, &game.score.to_string(), 0.0, 16.0, 5.0, art, t, g);
    if game.multiplier > 1 {
        draw_text(GOLD, &format!("X{}", game.multiplier), 150.0, 16.0, 5.0, art, t, g);
        let left = game.combo_left / COMBO_SECS;
        rectangle(GOLD, [150.0, 45.0, 60.0 * left, 3.0], t, g);
    }

    let ready = game.charge == CHARGE_MAX;
    let color = if ready { fade(GOLD, 0.75 + 0.25 * (game.clock * 8.0).sin()) } else { ECHO };
    let label = if ready { "REWIND READY" } else { "REWIND" };
    let meter_x = BOARD_W / 2.0 - 120.0;
    draw_centered(if ready { GOLD } else { DIM }, label, 0.0, 2.0, art, t, g);
    for i in 0..CHARGE_MAX {
        let color = if i < game.charge { color } else { FRAME };
        rectangle(color, [meter_x + i as f64 * 30.0 + 2.0, 20.0, 26.0, 14.0], t, g);
    }

    let best = game.best.to_string();
    draw_text(DIM, "BEST", BOARD_W - text_width("BEST", 2.0), 0.0, 2.0, art, t, g);
    draw_text(TEXT, &best, BOARD_W - text_width(&best, 5.0), 16.0, 5.0, art, t, g);
}

fn draw_echo((x, y): Pos, strength: f64, clock: f64, art: &Art, t: Matrix2d, g: &mut G2d) {
    let (px, py) = (x as f64 * CELL, y as f64 * CELL);
    let pulse = 0.8 + 0.2 * (clock * 6.0 + (x + y) as f64).sin();
    sprite(&art.echo, fade(ECHO, strength * pulse), [px + 1.0, py + 1.0, CELL - 2.0, CELL - 2.0], t, g);
}

/// A ball with a face. `fear` runs from 0 to 1 as the mouth gets closer.
fn draw_ball([x, y]: [f64; 2], color: Color, fear: f64, look: [f64; 2], clock: f64, art: &Art, t: Matrix2d, g: &mut G2d) {
    let pulse = (clock * 5.0).sin();
    let x = x + (clock * 60.0).sin() * 1.6 * fear;
    disc(fade(color, 0.10), x, y, 20.0 + 3.0 * pulse, art, t, g);
    disc(fade(color, 0.22), x, y, 15.0 + 1.5 * pulse, art, t, g);
    disc(color, x, y, 10.5, art, t, g);
    let [lx, ly] = toward([x, y], look, 1.2);
    for side in [-1.0, 1.0] {
        disc(WHITE, x + side * 4.0, y - 2.0, 3.0 + fear, art, t, g);
        disc(INK, x + side * 4.0 + lx, y - 2.0 + ly, 1.7, art, t, g);
    }
    disc(INK, x, y + 5.0, 1.0 + 1.6 * fear, art, t, g);
}

#[derive(Copy, Clone, PartialEq)]
enum Mood {
    Hungry,
    Happy,
    Sleepy,
    Dizzy,
}

fn draw_nomsi(game: &Game, art: &Art, t: Matrix2d, g: &mut G2d) {
    let snake = &game.snake;
    let body = &snake.body;
    let glide = game.glide();
    let last = body.len() - 1;
    // Only the two ends move between steps; the middle stays put, so corners stay crisp.
    let mut points = vec![lerp(center(body[1]), center(body[0]), glide)];
    points.extend(body.iter().skip(1).map(|&p| center(p)));
    points.push(lerp(center(snake.old_tail), center(body[last]), glide));

    let lumps: Vec<(f64, [f64; 2])> = game
        .lumps
        .iter()
        .map(|&d| {
            // The first stretch, head to neck, is only `glide` cells long.
            let point = if d < glide {
                lerp(points[0], points[1], d / glide)
            } else {
                let along = 1.0 + d - glide;
                let i = (along as usize).min(points.len() - 2);
                lerp(points[i], points[i + 1], (along - i as f64).min(1.0))
            };
            (d, point)
        })
        .collect();

    let head = points[0];
    let target = game.bite.as_ref().map(|b| b.pos).or(game.food);
    let prey = target.map_or(head, center);
    let closeness = (1.0 - (distance(head, prey) / CELL - 1.0) / 4.0).clamp(0.0, 1.0);
    let mood = match game.phase {
        Phase::GameOver if !game.is_board_full() => Mood::Dizzy,
        Phase::Rewinding { .. } => Mood::Dizzy,
        _ if game.chomp > 0.0 => Mood::Happy,
        _ if game.is_sleepy() && closeness < 0.3 => Mood::Sleepy,
        _ => Mood::Hungry,
    };

    for (pos, fear) in [(game.food, closeness), (game.bite.as_ref().map(|b| b.pos), 1.0)] {
        if let Some(pos) = pos {
            let color = BALLS[(pos.0 * 7 + pos.1 * 3) as usize % BALLS.len()];
            draw_ball(center(pos), color, fear, head, game.clock, art, t, g);
        }
    }
    draw_body(&points, &lumps, art, t, g);
    let (dx, dy) = snake.direction.delta();
    let mouth = match mood {
        Mood::Dizzy => 0.35,
        Mood::Happy => (game.chomp * 25.0).sin().abs() * 0.4,
        Mood::Sleepy => 0.15 + 0.1 * (game.clock * 2.0).sin(),
        Mood::Hungry => closeness,
    };
    draw_face(head, (dx as f64, dy as f64), prey, mouth, mood, game.clock, art, t, g);
}

/// `lumps` are swallowed balls: distance from the head in cells, and where that is.
fn draw_body(points: &[[f64; 2]], lumps: &[(f64, [f64; 2])], art: &Art, t: Matrix2d, g: &mut G2d) {
    let end = points.len() - 1;
    let color_at = |i: f64, brightness: f32| {
        let k = (i / (end as f64 - 1.0)).min(1.0) as f32;
        let mix = |ch: usize| (HEAD[ch] + (TAIL[ch] - HEAD[ch]) * k) * brightness;
        [mix(0), mix(1), mix(2), 1.0]
    };
    // Straight stretches are one shape each, so a very long snake stays cheap to draw.
    let joints: Vec<usize> = (0..=end)
        .filter(|&i| i == 0 || i == end || !in_line(points[i - 1], points[i], points[i + 1]))
        .collect();
    for (radius, brightness) in [(14.0, 0.5), (10.5, 1.0)] {
        for pair in joints.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            bar(points[a], points[b], radius, color_at(a as f64, brightness), color_at(b as f64, brightness), t, g);
        }
        for &i in &joints {
            disc(color_at(i as f64, brightness), points[i][0], points[i][1], radius, art, t, g);
        }
        for &(d, [x, y]) in lumps {
            disc(color_at(d, brightness), x, y, radius + 4.5, art, t, g);
        }
    }
}

/// `mouth` runs from 0 (shut) to 1 (wide open).
fn draw_face(head: [f64; 2], (dx, dy): (f64, f64), look: [f64; 2], mouth: f64, mood: Mood, clock: f64, art: &Art, t: Matrix2d, g: &mut G2d) {
    // `at` places things relative to the way Nomsi faces: forward, then sideways.
    let at = |forward: f64, side: f64| [head[0] + dx * forward - dy * side, head[1] + dy * forward + dx * side];
    let [hx, hy] = head;
    disc([HEAD[0] * 0.5, HEAD[1] * 0.5, HEAD[2] * 0.5, 1.0], hx, hy, 18.0, art, t, g);
    disc(HEAD, hx, hy, 15.5, art, t, g);

    let gape = 2.0 + 7.0 * mouth;
    let [mx, my] = at(10.0, 0.0);
    if mood == Mood::Hungry && mouth > 0.05 && mouth < 0.75 && (clock * 14.0).sin() > -0.2 {
        let tip = at(24.0, 0.0);
        bar([mx, my], tip, 1.5, TONGUE, TONGUE, t, g);
        disc(TONGUE, tip[0], tip[1], 2.6, art, t, g);
    }
    if mouth > 0.1 {
        disc(HEAD, mx, my, gape + 3.0, art, t, g);
    }
    disc(MOUTH, mx, my, gape, art, t, g);
    if mouth > 0.3 {
        let [tx, ty] = at(10.0 - gape * 0.3, 0.0);
        disc(TONGUE, tx, ty, gape * 0.5, art, t, g);
        for side in [-1.0, 1.0] {
            let [fx, fy] = at(10.0 + gape * 0.45, side * gape * 0.75);
            disc(WHITE, fx, fy, 2.2, art, t, g);
        }
    }

    for side in [-1.0, 1.0] {
        let [cx, cy] = at(4.0, side * 11.5);
        disc(fade(TONGUE, 0.6), cx, cy, 2.8, art, t, g);
        let [ex, ey] = at(-3.0, side * 7.5);
        match mood {
            Mood::Hungry => {
                let [lx, ly] = toward([ex, ey], look, 2.4);
                disc(WHITE, ex, ey, 6.0, art, t, g);
                disc(INK, ex + lx, ey + ly, 3.2, art, t, g);
                disc(WHITE, ex + lx - 1.0, ey + ly - 1.0, 1.0, art, t, g);
            }
            Mood::Sleepy => rectangle(INK, [ex - 4.5, ey, 9.0, 2.5], t, g),
            Mood::Happy => sprite(&art.happy_eye, INK, [ex - 5.5, ey - 5.5, 11.0, 11.0], t, g),
            Mood::Dizzy => sprite(&art.dizzy_eye, INK, [ex - 5.0, ey - 5.0, 10.0, 10.0], t, g),
        }
    }
}

/// Nomsi chases and eats a ball above the title, forever.
fn draw_title(clock: f64, art: &Art, board: Matrix2d, g: &mut G2d) {
    const LOOP_SECS: f64 = 2.6;
    const BITE_AT: f64 = 1.7;
    let now = clock % LOOP_SECS;
    let color = BALLS[(clock / LOOP_SECS) as usize % BALLS.len()];
    let t = board.trans(BOARD_W / 2.0, 95.0).scale(2.6, 2.6);
    let head = [30.0, 0.0];
    let points: Vec<[f64; 2]> = (0..5).map(|i| [30.0 - i as f64 * CELL, 0.0]).collect();
    if now < BITE_AT {
        let closeness = now / BITE_AT;
        let ball = [40.0 + 90.0 * (1.0 - closeness * closeness), 0.0];
        draw_ball(ball, color, closeness, head, clock, art, t, g);
        draw_body(&points, &[], art, t, g);
        draw_face(head, (1.0, 0.0), ball, closeness, Mood::Hungry, clock, art, t, g);
    } else {
        let since = now - BITE_AT;
        let along = since * 6.0;
        let lump = [(along, [30.0 - along * CELL, 0.0])];
        draw_body(&points, if along < 4.0 { &lump } else { &[] }, art, t, g);
        draw_face(head, (1.0, 0.0), head, (since * 9.0).sin().abs() * 0.4, Mood::Happy, clock, art, t, g);
        if since < 0.6 {
            draw_text(WHITE, "NOM!", BOARD_W / 2.0 + 150.0, 40.0 - since * 30.0, 6.0, art, board, g);
        }
    }

    let mut x = (BOARD_W - text_width("NOMSI", 16.0)) / 2.0;
    for (i, letter) in ["N", "O", "M", "S", "I"].into_iter().enumerate() {
        let bounce = (clock * 3.0 - i as f64 * 0.6).sin() * 5.0;
        draw_text(HEAD, letter, x, 185.0 + bounce, 16.0, art, board, g);
        x += text_width(letter, 16.0) + 16.0;
    }
    draw_centered(TEXT, "THE HUNGRY SNAKE", 285.0, 4.0, art, board, g);
    draw_centered(GOLD, "EAT. OOPS. REWIND.", 322.0, 3.0, art, board, g);
    if (clock * 1.6).fract() < 0.75 {
        draw_centered(TEXT, "PRESS AN ARROW TO START", 385.0, 4.0, art, board, g);
    }
    draw_centered(DIM, "EAT 8 TO CHARGE A REWIND. IT UNDOES ONE CRASH", 440.0, 2.0, art, board, g);
    draw_centered(DIM, "BUT YOUR OLD PATH STAYS AS A DEADLY ECHO", 460.0, 2.0, art, board, g);
    draw_centered(DIM, "SPACE: PAUSE   O: SETTINGS   M: MUTE   ESC: QUIT", 495.0, 2.0, art, board, g);
}

fn draw_menu(settings: &Settings, row: usize, art: &Art, t: Matrix2d, g: &mut G2d) {
    draw_centered(HEAD, "SETTINGS", 50.0, 10.0, art, t, g);
    let rows = [
        ("NOMSI VOICE", Some(settings.voice)),
        ("EFFECTS", Some(settings.effects)),
        ("SCREEN SHAKE", None),
        ("BACK", None),
    ];
    for (i, (label, volume)) in rows.into_iter().enumerate() {
        let y = 160.0 + i as f64 * 65.0;
        let color = if i == row { GOLD } else { TEXT };
        if i == row {
            rectangle(fade(FRAME, 0.25), [120.0, y - 18.0, BOARD_W - 240.0, 56.0], t, g);
        }
        draw_text(color, label, 150.0, y, 4.0, art, t, g);
        if let Some(volume) = volume {
            for step in 0..MAX_VOLUME {
                let on = step < volume && !settings.muted;
                rectangle(if on { color } else { FRAME }, [450.0 + step as f64 * 24.0, y, 18.0, 20.0], t, g);
            }
        } else if i == 2 {
            draw_text(color, if settings.shake { "ON" } else { "OFF" }, 450.0, y, 4.0, art, t, g);
        }
    }
    draw_centered(DIM, "UP DOWN: CHOOSE   LEFT RIGHT: CHANGE   ESC: BACK", 450.0, 2.0, art, t, g);
}

fn draw_overlay(game: &Game, art: &Art, t: Matrix2d, g: &mut G2d) {
    let (title, color, hint) = match game.phase {
        Phase::Playing | Phase::Ready => return,
        Phase::Rewinding { .. } => {
            rectangle(fade(ECHO, 0.08), [0.0, 0.0, BOARD_W, BOARD_H], t, g);
            draw_centered(ECHO, "<< REWIND", 40.0, 8.0, art, t, g);
            return;
        }
        Phase::Resuming => {
            draw_centered(GOLD, "PICK A NEW WAY", 40.0, 6.0, art, t, g);
            draw_centered(TEXT, "TIME RESUMES WHEN YOU MOVE. AVOID THE ECHO", 85.0, 2.0, art, t, g);
            return;
        }
        Phase::Paused => ("PAUSED", TEXT, "SPACE TO CONTINUE"),
        Phase::GameOver if game.is_board_full() => ("BOARD CLEARED!", GOLD, "SPACE TO PLAY AGAIN"),
        Phase::GameOver => ("GAME OVER", FOOD, "SPACE TO PLAY AGAIN"),
    };
    rectangle(fade(BACKGROUND, 0.88), [0.0, 0.0, BOARD_W, BOARD_H], t, g);
    draw_centered(color, title, 150.0, 12.0, art, t, g);
    if game.phase == Phase::GameOver {
        let record = game.score > 0 && game.score == game.best;
        let line = format!("{} {}", if record { "NEW BEST" } else { "SCORE" }, game.score);
        draw_centered(if record { GOLD } else { TEXT }, &line, 245.0, 5.0, art, t, g);
    } else {
        draw_centered(DIM, "EAT 8 TO CHARGE A REWIND. IT UNDOES ONE CRASH", 250.0, 2.0, art, t, g);
        draw_centered(DIM, "BUT YOUR OLD PATH STAYS AS A DEADLY ECHO", 272.0, 2.0, art, t, g);
    }
    draw_centered(TEXT, hint, 330.0, 4.0, art, t, g);
    draw_centered(DIM, "SPACE: PAUSE   O: SETTINGS   ESC: QUIT", 370.0, 2.0, art, t, g);
}

fn center((x, y): Pos) -> [f64; 2] {
    [(x as f64 + 0.5) * CELL, (y as f64 + 0.5) * CELL]
}

fn lerp(a: [f64; 2], b: [f64; 2], k: f64) -> [f64; 2] {
    [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k]
}

fn distance(a: [f64; 2], b: [f64; 2]) -> f64 {
    (b[0] - a[0]).hypot(b[1] - a[1])
}

/// An offset of at most `length`, pointing from one place to another.
fn toward(from: [f64; 2], to: [f64; 2], length: f64) -> [f64; 2] {
    let d = distance(from, to).max(length);
    [(to[0] - from[0]) / d * length, (to[1] - from[1]) / d * length]
}

fn fade(color: Color, alpha: f64) -> Color {
    [color[0], color[1], color[2], alpha as f32]
}

fn in_line(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> bool {
    (a[0] == b[0] && b[0] == c[0]) || (a[1] == b[1] && b[1] == c[1])
}

fn sprite(texture: &G2dTexture, color: Color, rect: [f64; 4], t: Matrix2d, g: &mut G2d) {
    Image::new_color(color).rect(rect).draw(texture, &Default::default(), t, g);
}

fn disc(color: Color, x: f64, y: f64, r: f64, art: &Art, t: Matrix2d, g: &mut G2d) {
    sprite(&art.disc, color, [x - r, y - r, 2.0 * r, 2.0 * r], t, g);
}

/// A thick horizontal or vertical line that blends from one colour to another.
fn bar(a: [f64; 2], b: [f64; 2], r: f64, from: Color, to: Color, t: Matrix2d, g: &mut G2d) {
    let (nx, ny) = if a[0] == b[0] { (r, 0.0) } else { (0.0, r) };
    let at = |p: [f64; 2], side: f64| {
        let [x, y] = math::transform_pos(t, [p[0] + nx * side, p[1] + ny * side]);
        [x as f32, y as f32]
    };
    let corners = [at(a, -1.0), at(a, 1.0), at(b, -1.0), at(a, 1.0), at(b, -1.0), at(b, 1.0)];
    g.tri_list_c(&Default::default(), |draw| draw(&corners, &[from, from, to, from, to, to]));
}

fn draw_centered(color: Color, text: &str, y: f64, px: f64, art: &Art, t: Matrix2d, g: &mut G2d) {
    draw_text(color, text, (BOARD_W - text_width(text, px)) / 2.0, y, px, art, t, g);
}

fn text_width(text: &str, px: f64) -> f64 {
    let columns: usize = text.chars().map(|ch| glyph(ch)[0].len() + 1).sum();
    columns.saturating_sub(1) as f64 * px
}

/// `px` is the size of one font pixel; letters are 5 of them tall.
fn draw_text(color: Color, text: &str, x: f64, y: f64, px: f64, art: &Art, t: Matrix2d, g: &mut G2d) {
    let mut left = x;
    for ch in text.chars() {
        let columns = glyph(ch)[0].len() as f64;
        if ch != ' ' {
            let index = (ch as u8 - FIRST_GLYPH) as f64;
            Image::new_color(color)
                .src_rect([index * GLYPH_CELL as f64, 0.0, columns, 5.0])
                .rect([left, y, columns * px, 5.0 * px])
                .draw(&art.font, &Default::default(), t, g);
        }
        left += (columns + 1.0) * px;
    }
}

/// Built-in pixel font, so the game needs no font file. Capitals only.
fn glyph(ch: char) -> [&'static str; 5] {
    match ch {
        'A' => [".##.", "#..#", "####", "#..#", "#..#"],
        'B' => ["###.", "#..#", "###.", "#..#", "###."],
        'C' => [".###", "#...", "#...", "#...", ".###"],
        'D' => ["###.", "#..#", "#..#", "#..#", "###."],
        'E' => ["####", "#...", "###.", "#...", "####"],
        'F' => ["####", "#...", "###.", "#...", "#..."],
        'G' => [".###", "#...", "#.##", "#..#", ".###"],
        'H' => ["#..#", "#..#", "####", "#..#", "#..#"],
        'I' => ["###", ".#.", ".#.", ".#.", "###"],
        'J' => ["..##", "...#", "...#", "#..#", ".##."],
        'K' => ["#..#", "#.#.", "##..", "#.#.", "#..#"],
        'L' => ["#...", "#...", "#...", "#...", "####"],
        'M' => ["#...#", "##.##", "#.#.#", "#...#", "#...#"],
        'N' => ["#...#", "##..#", "#.#.#", "#..##", "#...#"],
        'O' => [".##.", "#..#", "#..#", "#..#", ".##."],
        'P' => ["###.", "#..#", "###.", "#...", "#..."],
        'Q' => [".##.", "#..#", "#..#", "#.#.", ".#.#"],
        'R' => ["###.", "#..#", "###.", "#.#.", "#..#"],
        'S' => [".###", "#...", ".##.", "...#", "###."],
        'T' => ["#####", "..#..", "..#..", "..#..", "..#.."],
        'U' => ["#..#", "#..#", "#..#", "#..#", ".##."],
        'V' => ["#...#", "#...#", "#...#", ".#.#.", "..#.."],
        'W' => ["#...#", "#...#", "#.#.#", "##.##", "#...#"],
        'X' => ["#...#", ".#.#.", "..#..", ".#.#.", "#...#"],
        'Y' => ["#...#", ".#.#.", "..#..", "..#..", "..#.."],
        'Z' => ["####", "...#", ".##.", "#...", "####"],
        '0' => [".##.", "#.##", "##.#", "#..#", ".##."],
        '1' => [".#.", "##.", ".#.", ".#.", "###"],
        '2' => ["###.", "...#", ".##.", "#...", "####"],
        '3' => ["###.", "...#", ".##.", "...#", "###."],
        '4' => ["#..#", "#..#", "####", "...#", "...#"],
        '5' => ["####", "#...", "###.", "...#", "###."],
        '6' => [".##.", "#...", "###.", "#..#", ".##."],
        '7' => ["####", "...#", "..#.", ".#..", ".#.."],
        '8' => [".##.", "#..#", ".##.", "#..#", ".##."],
        '9' => [".##.", "#..#", ".###", "...#", ".##."],
        '.' => [".", ".", ".", ".", "#"],
        ':' => [".", "#", ".", "#", "."],
        '!' => ["#", "#", "#", ".", "#"],
        '<' => ["..#", ".#.", "#..", ".#.", "..#"],
        _ => ["..."; 5],
    }
}
