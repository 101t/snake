# Echo Snake: design (approved 2026-12-25)

**Why:** turn the basic snake game into one people want to replay, through great feel plus one original idea.

**Behaviour**
- Rewind: food charges a meter. Crashing with a full meter runs time back about 3 seconds and play continues. The abandoned path stays for a while as a deadly glowing echo.
- Feel: gliding movement, buffered turns, food particles, screen shake on a crash.
- Look: dark board, neon gradient snake with eyes, pulsing food.
- Tension: speed climbs with length; eating quickly raises a score multiplier.
- Replay: score, saved best score, start screen, pause, instant restart.
- Fixes: keys no longer push the snake forward, food never lands on the snake, a full board ends the game instead of freezing.

**Constraints:** Rust, existing `piston_window` and `rand` only. Rules are tested without a window.

**Approaches**
- Twist first (picked): the rewind mechanic leads, looks and intensity support it.
- Looks first: striking at once, but plays like every other snake.
- Intensity first: exciting, but familiar.

**Non-goals:** sound, online leaderboards, multiplayer, levels.

**Builder's calls:** 8 food fills the meter; exact speeds, colours and echo lifetime.
