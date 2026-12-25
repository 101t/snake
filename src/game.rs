use std::collections::VecDeque;

use piston_window::types::Color;
use piston_window::Key;
use rand::{thread_rng, Rng};

use crate::snake::{Direction, Pos, Snake};

pub const COLS: i32 = 28;
pub const ROWS: i32 = 18;
pub const CHARGE_MAX: u32 = 8;
pub const ECHO_SECS: f64 = 8.0;
pub const COMBO_SECS: f64 = 4.0;
const MAX_MULTIPLIER: u32 = 8;
const SLOWEST_STEP: f64 = 0.15;
const FASTEST_STEP: f64 = 0.07;
const REWIND_SECS: f64 = 3.0;
const REWIND_ANIMATION_SECS: f64 = 0.8;
/// Echoes this close to the revived head are removed, so a rescue is never an instant death.
const SAFE_DISTANCE: i32 = 2;

/// Nomsi dozes off after this long without food.
pub const SLEEPY_SECS: f64 = 10.0;
/// Speed of a swallowed ball travelling down the body, in cells per second.
const SWALLOW_SPEED: f64 = 12.0;

const FOOD_BURST: Color = [1.0, 0.35, 0.55, 1.0];
const CRASH_BURST: Color = [0.4, 1.0, 0.9, 1.0];

#[derive(Copy, Clone, PartialEq, Debug)]
pub enum Phase {
    Ready,
    Playing,
    Paused,
    Rewinding { steps_left: usize, step_secs: f64 },
    /// Rewind finished: time stands still until the player picks a way out.
    Resuming,
    GameOver,
}

#[derive(Copy, Clone, PartialEq, Debug)]
pub enum Sound {
    /// Carries the score multiplier, which raises the pitch.
    Nom(u32),
    Gulp,
    Happy,
    Burp,
    Oops,
    Snore,
    Bump,
    Rewind,
    Ready,
    Cheer,
    GameOver,
    Click,
}

/// Food whose cell the snake has entered but whose mouth has not reached it yet.
pub struct Bite {
    pub pos: Pos,
    word: &'static str,
    extra: Option<Sound>,
}

/// A comic-book word floating up from the snake.
pub struct Popup {
    pub word: &'static str,
    pub x: f64,
    pub y: f64,
    pub life: f64,
}

pub struct Echo {
    pub pos: Pos,
    pub ttl: f64,
}

/// Position and velocity are in board cells.
pub struct Particle {
    pub x: f64,
    pub y: f64,
    vx: f64,
    vy: f64,
    pub life: f64,
    pub color: Color,
}

pub struct Game {
    pub snake: Snake,
    pub phase: Phase,
    pub food: Option<Pos>,
    pub echoes: Vec<Echo>,
    pub particles: Vec<Particle>,
    pub score: u32,
    pub best: u32,
    pub multiplier: u32,
    pub combo_left: f64,
    pub charge: u32,
    pub shake: f64,
    pub clock: f64,
    pub bite: Option<Bite>,
    /// 1 right after a bite, fading to 0.
    pub chomp: f64,
    /// Swallowed balls, as distance from the head in cells.
    pub lumps: Vec<f64>,
    pub since_meal: f64,
    pub popups: Vec<Popup>,
    /// Sounds to play, emptied by the main loop.
    pub sounds: Vec<Sound>,
    old_best: u32,
    step_timer: f64,
    turns: VecDeque<Direction>,
    history: VecDeque<Snake>,
}

impl Game {
    pub fn new(best: u32) -> Game {
        let mut game = Game {
            snake: Snake::new(5, ROWS - 4),
            phase: Phase::Ready,
            food: None,
            echoes: Vec::new(),
            particles: Vec::new(),
            score: 0,
            best,
            multiplier: 1,
            combo_left: 0.0,
            charge: 0,
            shake: 0.0,
            clock: 0.0,
            bite: None,
            chomp: 0.0,
            lumps: Vec::new(),
            since_meal: 0.0,
            popups: Vec::new(),
            sounds: Vec::new(),
            old_best: best,
            step_timer: SLOWEST_STEP,
            turns: VecDeque::new(),
            history: VecDeque::new(),
        };
        game.place_food();
        game
    }

    pub fn key_pressed(&mut self, key: Key) {
        let turn = match key {
            Key::Up | Key::W => Some(Direction::Up),
            Key::Down | Key::S => Some(Direction::Down),
            Key::Left | Key::A => Some(Direction::Left),
            Key::Right | Key::D => Some(Direction::Right),
            _ => None,
        };
        let confirm = matches!(key, Key::Space | Key::Return);

        match self.phase {
            Phase::Playing if key == Key::P || key == Key::Space => self.phase = Phase::Paused,
            Phase::Playing => {
                if let Some(dir) = turn {
                    self.queue_turn(dir);
                }
            }
            Phase::Paused if confirm || key == Key::P => self.phase = Phase::Playing,
            Phase::Ready if confirm || turn.is_some() => {
                self.phase = Phase::Playing;
                if let Some(dir) = turn {
                    self.queue_turn(dir);
                }
            }
            // Reversing into your own neck is not a way out, so it must not restart time.
            Phase::Resuming if turn.is_some_and(|d| d != self.snake.direction.opposite()) => {
                self.phase = Phase::Playing;
                self.queue_turn(turn.unwrap());
            }
            Phase::GameOver if confirm || key == Key::R => {
                *self = Game::new(self.best);
                self.phase = Phase::Playing;
            }
            _ => {}
        }
    }

    pub fn pause(&mut self) {
        if self.phase == Phase::Playing {
            self.phase = Phase::Paused;
        }
    }

    pub fn update(&mut self, dt: f64) {
        if self.phase == Phase::Paused {
            return;
        }
        self.clock += dt;
        self.shake = (self.shake - dt * 2.0).max(0.0);
        for p in &mut self.particles {
            p.x += p.vx * dt;
            p.y += p.vy * dt;
            p.life -= dt * 1.6;
        }
        self.particles.retain(|p| p.life > 0.0);
        for p in &mut self.popups {
            p.y -= dt * 1.5;
            p.life -= dt;
        }
        self.popups.retain(|p| p.life > 0.0);
        self.chomp = (self.chomp - dt * 4.0).max(0.0);
        for lump in &mut self.lumps {
            let before = *lump;
            *lump += dt * SWALLOW_SPEED;
            if before < 2.0 && *lump >= 2.0 {
                self.sounds.push(Sound::Gulp);
            }
        }
        let length = self.snake.body.len() as f64;
        self.lumps.retain(|&lump| lump < length - 1.0);

        match self.phase {
            Phase::Playing => {
                for echo in &mut self.echoes {
                    echo.ttl -= dt;
                }
                self.echoes.retain(|e| e.ttl > 0.0);
                self.combo_left = (self.combo_left - dt).max(0.0);
                if self.combo_left == 0.0 {
                    self.multiplier = 1;
                }
                let was_awake = self.since_meal < SLEEPY_SECS;
                self.since_meal += dt;
                if was_awake && self.is_sleepy() {
                    self.say("ZZZ", Sound::Snore);
                }
                self.step_timer += dt;
                if self.glide() >= 0.5 {
                    self.finish_bite();
                }
                if self.step_timer >= self.step_secs() {
                    self.step();
                }
            }
            Phase::Rewinding { steps_left, step_secs } => {
                self.step_timer += dt;
                if self.step_timer >= step_secs {
                    self.step_timer = 0.0;
                    self.rewind_step(steps_left, step_secs);
                }
            }
            _ => {}
        }
    }

    pub fn is_sleepy(&self) -> bool {
        self.since_meal >= SLEEPY_SECS
    }

    fn say(&mut self, word: &'static str, sound: Sound) {
        let (x, y) = self.snake.head();
        self.popups.push(Popup { word, x: x as f64 + 0.5, y: y as f64 - 0.7, life: 0.9 });
        self.sounds.push(sound);
    }

    /// How far the snake has glided into its current cell, 0 to 1.
    pub fn glide(&self) -> f64 {
        match self.phase {
            Phase::Rewinding { .. } => 1.0,
            _ => (self.step_timer / self.step_secs()).min(1.0),
        }
    }

    fn step_secs(&self) -> f64 {
        (SLOWEST_STEP - 0.002 * (self.snake.body.len() as f64 - 3.0)).max(FASTEST_STEP)
    }

    /// Two turns are remembered, so a quick U-turn between steps is never lost.
    fn queue_turn(&mut self, dir: Direction) {
        let last = *self.turns.back().unwrap_or(&self.snake.direction);
        if self.turns.len() < 2 && dir != last && dir != last.opposite() {
            self.turns.push_back(dir);
        }
    }

    fn step(&mut self) {
        let before = self.snake.clone();
        if let Some(dir) = self.turns.pop_front() {
            self.snake.direction = dir;
        }
        let next = self.snake.next_head();
        if self.is_deadly(next) {
            self.crash();
            return;
        }

        self.history.push_back(before);
        if self.history.len() > (REWIND_SECS / FASTEST_STEP).ceil() as usize {
            self.history.pop_front();
        }
        let ate = self.food == Some(next);
        self.snake.move_forward(ate);
        self.step_timer = 0.0;
        if ate {
            self.eat(next);
        }
        if self.food.is_none() {
            self.place_food();
        }
    }

    fn is_deadly(&self, (x, y): Pos) -> bool {
        !(0..COLS).contains(&x)
            || !(0..ROWS).contains(&y)
            || self.snake.would_bite((x, y))
            || self.echoes.iter().any(|e| e.pos == (x, y))
    }

    fn eat(&mut self, pos: Pos) {
        self.food = None;
        let old_multiplier = self.multiplier;
        if self.combo_left > 0.0 {
            self.multiplier = (self.multiplier + 1).min(MAX_MULTIPLIER);
        }
        self.combo_left = COMBO_SECS;
        self.since_meal = 0.0;
        let score_before = self.score;
        self.score += 10 * self.multiplier;
        self.best = self.best.max(self.score);
        self.charge += 1;

        let first_record = self.old_best > 0 && score_before <= self.old_best && self.score > self.old_best;
        let combo_rose = self.multiplier > old_multiplier;
        let (word, extra) = if first_record {
            ("NEW BEST!", Some(Sound::Cheer))
        } else if combo_rose && self.multiplier == MAX_MULTIPLIER {
            ("BURP!", Some(Sound::Burp))
        } else if self.charge == CHARGE_MAX {
            ("REWIND READY!", Some(Sound::Ready))
        } else if combo_rose && self.multiplier % 2 == 1 {
            ("YUMMY!", Some(Sound::Happy))
        } else {
            (["NOM!", "YUM!", "CHOMP!"][self.snake.body.len() % 3], None)
        };
        self.charge = self.charge.min(CHARGE_MAX);
        self.bite = Some(Bite { pos, word, extra });
        if self.is_board_full() {
            self.finish_bite();
            self.sounds.push(Sound::Cheer);
            self.phase = Phase::GameOver;
        }
    }

    /// The mouth has reached the food: now it can be seen and heard.
    fn finish_bite(&mut self) {
        let Some(bite) = self.bite.take() else { return };
        self.burst(bite.pos, FOOD_BURST, 18);
        self.chomp = 1.0;
        self.lumps.push(0.5);
        self.say(bite.word, Sound::Nom(self.multiplier));
        self.sounds.extend(bite.extra);
    }

    pub fn is_board_full(&self) -> bool {
        self.snake.body.len() == (COLS * ROWS) as usize
    }

    fn crash(&mut self) {
        self.shake = 1.0;
        self.turns.clear();
        self.burst(self.snake.head(), CRASH_BURST, 40);
        self.sounds.push(Sound::Bump);
        self.say("OOPS!", Sound::Oops);
        let steps = ((REWIND_SECS / self.step_secs()).round() as usize).min(self.history.len());
        if self.charge == CHARGE_MAX && steps > 0 {
            self.charge = 0;
            self.lumps.clear();
            self.sounds.push(Sound::Rewind);
            self.step_timer = 0.0;
            self.phase = Phase::Rewinding {
                steps_left: steps,
                step_secs: REWIND_ANIMATION_SECS / steps as f64,
            };
        } else {
            self.sounds.push(Sound::GameOver);
            self.phase = Phase::GameOver;
        }
    }

    fn rewind_step(&mut self, steps_left: usize, step_secs: f64) {
        if let Some(past) = self.history.pop_back() {
            self.echoes.push(Echo { pos: self.snake.head(), ttl: ECHO_SECS });
            self.snake = past;
        }
        if steps_left > 1 {
            self.phase = Phase::Rewinding { steps_left: steps_left - 1, step_secs };
            return;
        }

        let (hx, hy) = self.snake.head();
        let snake = &self.snake;
        self.echoes.retain(|e| {
            let distance = (e.pos.0 - hx).abs() + (e.pos.1 - hy).abs();
            distance > SAFE_DISTANCE && !snake.contains(e.pos)
        });
        if self.food.is_some_and(|f| !self.is_free(f)) {
            self.place_food();
        }
        self.step_timer = SLOWEST_STEP;
        self.since_meal = 0.0;
        self.phase = Phase::Resuming;
    }

    fn is_free(&self, pos: Pos) -> bool {
        !self.snake.contains(pos) && !self.echoes.iter().any(|e| e.pos == pos)
    }

    /// Leaves no food when echoes hold the last free cells; `step` tries again.
    fn place_food(&mut self) {
        let free: Vec<Pos> = (0..COLS)
            .flat_map(|x| (0..ROWS).map(move |y| (x, y)))
            .filter(|&pos| self.is_free(pos))
            .collect();
        self.food = (!free.is_empty()).then(|| free[thread_rng().gen_range(0..free.len())]);
    }

    fn burst(&mut self, (x, y): Pos, color: Color, count: usize) {
        let mut rng = thread_rng();
        for _ in 0..count {
            let angle = rng.gen_range(0.0..std::f64::consts::TAU);
            let speed = rng.gen_range(1.5..8.0);
            self.particles.push(Particle {
                x: x as f64 + 0.5,
                y: y as f64 + 0.5,
                vx: angle.cos() * speed,
                vy: angle.sin() * speed,
                life: rng.gen_range(0.5..1.0),
                color,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Playing, with food parked in a corner so it is never eaten by accident.
    fn playing() -> Game {
        let mut game = Game::new(0);
        game.food = Some((0, 0));
        game.phase = Phase::Playing;
        game
    }

    fn finish_rewind(game: &mut Game) {
        for _ in 0..500 {
            game.update(0.01);
        }
        assert_eq!(game.phase, Phase::Resuming);
    }

    fn crash_into_right_wall(game: &mut Game) {
        while game.phase == Phase::Playing {
            game.step();
        }
    }

    #[test]
    fn keys_do_not_move_the_snake() {
        let mut game = playing();
        let head = game.snake.head();
        game.key_pressed(Key::X);
        game.key_pressed(Key::Up);
        assert_eq!(game.snake.head(), head);
    }

    #[test]
    fn quick_double_turn_registers_and_reversal_is_ignored() {
        let mut game = playing();
        let (x, y) = game.snake.head();
        game.key_pressed(Key::Left);
        game.key_pressed(Key::Up);
        game.key_pressed(Key::Left);
        game.step();
        game.step();
        assert_eq!(game.snake.head(), (x - 1, y - 1));
    }

    #[test]
    fn eating_grows_scores_and_charges() {
        let mut game = playing();
        for expected_score in [10, 30] {
            game.food = Some(game.snake.next_head());
            game.step();
            assert_eq!(game.score, expected_score);
        }
        assert_eq!((game.snake.body.len(), game.charge, game.best), (5, 2, 30));
        assert!(game.food.is_some_and(|f| game.is_free(f)));
        game.combo_left = 0.001;
        game.update(0.01);
        assert_eq!(game.multiplier, 1);
    }

    #[test]
    fn crash_without_charge_ends_and_restart_keeps_best() {
        let mut game = playing();
        game.best = 70;
        crash_into_right_wall(&mut game);
        assert_eq!(game.phase, Phase::GameOver);
        game.key_pressed(Key::Space);
        assert_eq!((game.phase, game.score, game.best), (Phase::Playing, 0, 70));
    }

    #[test]
    fn charged_crash_rewinds_three_seconds_and_leaves_an_echo() {
        let mut game = playing();
        game.charge = CHARGE_MAX;
        crash_into_right_wall(&mut game);
        assert_eq!(game.snake.head().0, COLS - 1);
        finish_rewind(&mut game);

        // 3 seconds at 0.15 per step is 20 steps, less if the run was shorter.
        let (hx, hy) = game.snake.head();
        assert_eq!((hx, game.charge), (COLS - 1 - 20, 0));
        assert!(!game.is_deadly((hx + SAFE_DISTANCE, hy)));
        assert!(game.is_deadly((hx + SAFE_DISTANCE + 1, hy)));

        // Time waits for a real way out.
        game.key_pressed(Key::Left);
        assert_eq!(game.phase, Phase::Resuming);
        game.key_pressed(Key::Up);
        game.step();
        assert_eq!(game.snake.head(), (hx, hy - 1));

        for echo in &mut game.echoes {
            echo.ttl = 0.001;
        }
        game.update(0.01);
        assert!(!game.is_deadly((hx + SAFE_DISTANCE + 1, hy)));
    }

    #[test]
    fn rewind_moves_food_out_of_the_echo() {
        let mut game = playing();
        game.charge = CHARGE_MAX;
        while game.snake.head().0 < COLS - 1 {
            game.step();
        }
        game.food = Some((COLS - 4, game.snake.head().1));
        crash_into_right_wall(&mut game);
        finish_rewind(&mut game);
        assert!(game.is_free(game.food.unwrap()));
    }

    #[test]
    fn following_your_own_tail_is_safe() {
        let mut game = playing();
        game.snake.body = VecDeque::from([(5, 5), (5, 6), (6, 6), (6, 5)]);
        game.snake.direction = Direction::Right;
        game.step();
        assert_eq!((game.phase, game.snake.head()), (Phase::Playing, (6, 5)));
    }

    #[test]
    fn filling_the_board_wins_instead_of_hanging() {
        let mut game = playing();
        game.snake.body = (0..ROWS)
            .flat_map(|y| (0..COLS).map(move |x| (x, y)))
            .skip(1)
            .collect();
        game.snake.direction = Direction::Left;
        game.step();
        assert!(game.is_board_full());
        assert_eq!((game.phase, game.food), (Phase::GameOver, None));
    }

    #[test]
    fn a_bite_is_heard_when_the_mouth_arrives() {
        let mut game = playing();
        game.food = Some(game.snake.next_head());
        game.step();
        game.food = Some((0, 0));
        assert!(game.bite.is_some() && game.sounds.is_empty());
        game.update(0.1);
        assert!(game.bite.is_none());
        assert_eq!(game.sounds, [Sound::Nom(1)]);
        assert_eq!(game.lumps.len(), 1);
    }

    #[test]
    fn beating_the_best_cheers_once() {
        let mut game = playing();
        game.old_best = 10;
        game.best = 10;
        for _ in 0..4 {
            game.food = Some(game.snake.next_head());
            game.step();
            game.finish_bite();
        }
        assert_eq!(game.sounds.iter().filter(|&&s| s == Sound::Cheer).count(), 1);
    }

    #[test]
    fn nomsi_dozes_off_once_when_unfed() {
        let mut game = playing();
        game.since_meal = SLEEPY_SECS - 0.005;
        game.update(0.01);
        game.update(0.01);
        assert!(game.is_sleepy());
        assert_eq!(game.sounds, [Sound::Snore]);
    }

    #[test]
    fn crash_sounds_differ_with_and_without_a_rewind() {
        for (charge, last) in [(0, Sound::GameOver), (CHARGE_MAX, Sound::Rewind)] {
            let mut game = playing();
            game.charge = charge;
            crash_into_right_wall(&mut game);
            assert_eq!(game.sounds, [Sound::Bump, Sound::Oops, last]);
        }
    }
}
