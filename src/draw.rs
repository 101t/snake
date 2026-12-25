use piston_window::types::{Color, Matrix2d};
use piston_window::*;

use crate::game::{Game, Phase, CHARGE_MAX, COLS, COMBO_SECS, ECHO_SECS, ROWS};
use crate::snake::{Pos, Snake};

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
const DIM: Color = [0.65, 0.73, 0.88, 1.0];

/// Shapes made once at startup and tinted when drawn. The library uploads every vertex on its
/// own, so drawing text, circles and the checkerboard as geometry drops the game to 10 fps.
pub struct Art {
    font: G2dTexture,
    disc: G2dTexture,
    echo: G2dTexture,
    checker: G2dTexture,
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
            checker: texture(COLS as u32, ROWS as u32, Filter::Nearest, &|x, y| ((x + y) % 2) as f64),
        }
    }
}

pub fn draw_game(game: &Game, art: &Art, c: &Context, g: &mut G2d) {
    // Scale to fit, centred, so the window can be resized freely.
    let [view_w, view_h] = c.get_view_size();
    let scale = (view_w / WIDTH).min(view_h / HEIGHT);
    let screen = c
        .transform
        .trans((view_w - WIDTH * scale) / 2.0, (view_h - HEIGHT * scale) / 2.0)
        .scale(scale, scale);

    draw_hud(game, art, screen, g);

    let shake = game.shake * game.shake * 10.0;
    let board = screen.trans(
        MARGIN + shake * (game.clock * 71.0).sin(),
        MARGIN + HUD + shake * (game.clock * 93.0).cos(),
    );
    draw_board(art, board, g);
    for echo in &game.echoes {
        draw_echo(echo.pos, (echo.ttl / ECHO_SECS).sqrt(), game.clock, art, board, g);
    }
    if let Some(food) = game.food {
        draw_food(food, game.clock, art, board, g);
    }
    draw_snake(&game.snake, game.glide(), art, board, g);
    for p in &game.particles {
        let r = 5.0 * p.life;
        disc(fade(p.color, p.life), p.x * CELL, p.y * CELL, r, art, board, g);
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

fn draw_food(pos: Pos, clock: f64, art: &Art, t: Matrix2d, g: &mut G2d) {
    let [x, y] = center(pos);
    let pulse = (clock * 5.0).sin();
    disc(fade(FOOD, 0.10), x, y, 21.0 + 4.0 * pulse, art, t, g);
    disc(fade(FOOD, 0.22), x, y, 15.0 + 2.0 * pulse, art, t, g);
    disc(FOOD, x, y, 9.0 + pulse, art, t, g);
    disc([1.0, 0.85, 0.9, 1.0], x - 3.0, y - 3.0, 2.5, art, t, g);
}

fn draw_snake(snake: &Snake, glide: f64, art: &Art, t: Matrix2d, g: &mut G2d) {
    let body = &snake.body;
    let last = body.len() - 1;
    // Only the two ends move between steps; the middle stays put, so corners stay crisp.
    let mut points = vec![lerp(center(body[1]), center(body[0]), glide)];
    points.extend(body.iter().skip(1).map(|&p| center(p)));
    points.push(lerp(center(snake.old_tail), center(body[last]), glide));

    let color_at = |i: usize, brightness: f32| {
        let k = (i as f32 / last as f32).min(1.0);
        let mix = |ch: usize| (HEAD[ch] + (TAIL[ch] - HEAD[ch]) * k) * brightness;
        [mix(0), mix(1), mix(2), 1.0]
    };
    // Straight stretches are one shape each, so a very long snake stays cheap to draw.
    let end = points.len() - 1;
    let joints: Vec<usize> = (0..=end)
        .filter(|&i| i == 0 || i == end || !in_line(points[i - 1], points[i], points[i + 1]))
        .collect();
    for (radius, brightness) in [(14.0, 0.5), (10.5, 1.0)] {
        for pair in joints.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            bar(points[a], points[b], radius, color_at(a, brightness), color_at(b, brightness), t, g);
        }
        for &i in &joints {
            disc(color_at(i, brightness), points[i][0], points[i][1], radius, art, t, g);
        }
    }

    let [hx, hy] = points[0];
    let (dx, dy) = snake.direction.delta();
    let (dx, dy) = (dx as f64, dy as f64);
    for side in [-1.0, 1.0] {
        let (ex, ey) = (hx + dx * 3.0 - dy * side * 5.0, hy + dy * 3.0 + dx * side * 5.0);
        disc([1.0; 4], ex, ey, 3.6, art, t, g);
        disc(BACKGROUND, ex + dx * 1.3, ey + dy * 1.3, 1.9, art, t, g);
    }
}

fn draw_overlay(game: &Game, art: &Art, t: Matrix2d, g: &mut G2d) {
    let (title, color, hint) = match game.phase {
        Phase::Playing => return,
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
        Phase::Ready => ("ECHO SNAKE", HEAD, "ARROWS OR WASD TO START"),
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
    draw_centered(DIM, "SPACE: PAUSE   ESC: QUIT", 370.0, 2.0, art, t, g);
}

fn center((x, y): Pos) -> [f64; 2] {
    [(x as f64 + 0.5) * CELL, (y as f64 + 0.5) * CELL]
}

fn lerp(a: [f64; 2], b: [f64; 2], k: f64) -> [f64; 2] {
    [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k]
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
#[allow(clippy::too_many_arguments)]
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
