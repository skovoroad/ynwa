# directional_lead_pass_kick_off_team_b

## Purpose

Checks that the default kick-off restart handler leads the supporting teammate forward, so the
restart pass meets the teammate on the run instead of dropping onto the spot where the teammate
stood during `Restart`. The teammate starts well to the side of the taker, so the kick is
diagonal and a pass without the forward lead would miss the runner by several metres.

## Initial state

- Stage: `Setup("kick off")`, restart team `B`.
- The taker (team B #1) starts on the ball at the centre spot; the supporting teammate
  (team B #2) starts in its `kick off own` region, about 12 m to the side of the taker and
  about 4 m behind it along the attack direction — outside the 9.15 m clearance radius. The
  supporting teammate has `speed_rate = 73` (about 8.78 m/s) so the forward-biased lead point
  is reached when the pass arrives.
- The opponents stand in their `kick off opp` regions.

## Action

- The taker uses the built-in `i_have_set_piece` default, which uses the internal forward-lead pass helper
  because `is_kick_off()` is true. The helper applies the two-step refined, forward-biased lead
  (`PASS_ESTIMATE_V0 = 0.9 * PASS_SPEED`, `PASS_LEAD_BIAS = 1.15`, `MAX_PASS_LEAD_TIME = 2.2 s`)
  and aims about 6.6 m ahead of the teammate's starting position.
- On `Play`, the supporting teammate runs to its `attack` region, straight through the
  forward-led pass target.

## Checks

- The `Restart` stage records a `Kick` decision for team B #1 with the internal forward-lead reason `pass_ahead_to_#2`
  and the diagonal forward-biased target `(45.408604, 49.363525)` in display coordinates, ahead of the teammate's starting position.
- A `KickOutcome` is recorded for team B #1.
- Team B #2 captures the pass while still running: a `PossessionChange` gives it the ball
  with `last_possessing_team = "B"` before the 20 s safety limit. Aiming at the teammate's
  current position would leave the ball several metres behind the runner, outside the 1 m possession
  radius, so the capture only happens because of the forward lead.
- The matching `_team_a` scenario mirrors the same restart in the
  other team's orientation.
