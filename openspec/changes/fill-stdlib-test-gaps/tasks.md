# Tasks

## 1. Direct tests for remaining unexercised stdlib functions

- [x] 1.1 `chase_ball()` — already covered by `test_chase_ball_*` in `stdlib_functions.rs` (asserts the `Run(Point)` lead target and reason); no further work. (Note: the original `Run(Ball)` wording is stale — `chase_ball` returns `Run(Point)`.)
- [ ] 1.2 Add a test for `stop(reason)` asserting `Stop` with the given reason; verify `cargo test -p ynwa-script-tests` passes
- [ ] 1.3 Add a test for `run_to_attack_position()` asserting `Run(Point)` to the `"attack"` region center with the matching reason (existing tests cover only the custom-reason and `no_attack_position` fallback); verify `cargo test -p ynwa-script-tests` passes
- [ ] 1.4 Add a test for `run_to_defence_position()` asserting `Run(Point)` to the `"defence"` region center with reason `"run_to_defence_position"`; verify `cargo test -p ynwa-script-tests` passes
- [ ] 1.5 Add a test for `run_to_opponent_penalty_area()` on the football field asserting `Run(Point)` to the penalty-area center with reason `"run_to_opponent_penalty_area"`; verify `cargo test -p ynwa-script-tests` passes

## 2. Coverage completeness

- [ ] 2.1 Run `cargo test -p ynwa-script-tests` and confirm every public `stdlib.lua` function has a direct test and no function is left unexercised
