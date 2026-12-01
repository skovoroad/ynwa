# throw_in_placement_xw_half_a_by_a

## Purpose

Checks the throw-in placement phase on the `xw` touchline, in half `a`, with the last touch by team A.

## Initial state

- Stage: `Setup("throw in")`.
- Restart position: `(68, 20)` on the `xw` touchline.
- Restart team: `B` (the opponents of the last-touching team).
- Players start near the ball and run to their scripted positions; the closest teammate of the restarting team runs to the touchline restart point.

## Action

The setup phase runs until the game reaches `Play`.

## Checks

- The closest teammate of the restarting team runs to the ball; its teammate moves to the attacking position.
- Both teams' non-takers end inside their scripted tactical regions.
- The taker ends on the ball (asserted via `final_state.ball.possessed_by`).
- All players stop before `Play` is recorded; the `Setup` decisions come from the team scripts (exact journal).
