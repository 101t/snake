# Echo Snake
A neon snake game written in Rust, with one twist: you can rewind a crash, but the path you abandon stays behind as a deadly echo.

> Note: this code made for learning purpose.

## Run
```
cargo run --release
```

## Play
- **Arrows / WASD:** steer. **Space / P:** pause. **Space / R:** restart after game over. **Esc:** quit.
- Eating again within 4 seconds raises the score multiplier, up to x8.
- 8 food fills the rewind meter. Your next crash then rewinds about 3 seconds. Pick a new direction to continue, and stay off the echo until it fades (8 seconds).
- You speed up as you grow.

The best score is saved in `.echo_snake_best` in your home folder.
