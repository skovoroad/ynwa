# Tasks

## 1. Recording Summary Extraction (Header + Footer)

- [ ] 1.1 Red: write failing unit tests in `tools/test_tournament.py` verifying `read_match_summary` / `play_match` streams only first/last lines (skipping intermediate `event` lines), extracts `header.config.players`, `footer.elapsed_time`, `footer.team_stats`, and `footer.player_stats`, maps `Team::A`/`Team::B` to `home`/`away`, defaults missing stat keys to `0.0`, handles footer-only recordings and mismatched `player_stats` lengths without `IndexError`, raises `TournamentError` on empty file / malformed JSON / missing `team_stats`, and aborts on non-zero simulator exit.
- [ ] 1.2 Green: implement `MatchSummary` and `read_match_summary` in `tools/tournament.py` and wire them through `play_match` / `play_tournament` so 1.1 passes.

## 2. Tournament-Wide Team Statistics Aggregation and `team_stats.txt`

- [ ] 2.1 Red: write failing unit tests in `tools/test_tournament.py` covering multi-match team aggregation across home and away games, exact recomputation of all 6 team percentages (`possession_pct` using opponent totals, `play_time_pct` across differing `elapsed_time`, `pass_accuracy_pct`, `tackle_success_pct`, `dribble_success_pct`, `shot_conversion_pct`) while ignoring precomputed footer `*_pct` keys, zero-denominator (`0.0%`) and `played == 0` guards, per-match averages, standings-consistent row ordering, and space-aligned `team_stats.txt` formatting using `team_id`.
- [ ] 2.2 Green: implement `TeamStatTotals`, aggregation, percentage recomputation, and `team_stats.txt` formatting/writing in `tools/tournament.py` so 2.1 passes.

## 3. Outfield Top-5 / Bottom-5 Leaderboards, Goalkeepers, and `player_stats.txt`

- [ ] 3.1 Red: write failing unit tests in `tools/test_tournament.py` covering per-player aggregation keyed by `(team_id, number)` merging home (`Team::A`) and away (`Team::B`) appearances, outfield Top-5 and Bottom-5 rankings across all teams excluding goalkeepers (`number == 1`), small tournaments with `< 5` outfield players, all 4 player percentage metrics recomputed from multi-match sums (`0/3` included in Bottom 5, `0/0` excluded, empty eligible set handled cleanly), dedicated Goalkeepers table summing `goals_conceded` from both home and away matches plus `saves`, and deterministic `(team_id asc, number asc)` tie-breaking in both Top 5 and Bottom 5.
- [ ] 3.2 Green: implement `PlayerStatTotals`, leaderboard ranking, goalkeeper summary, and `player_stats.txt` formatting/writing in `tools/tournament.py` so 3.1 passes.

## 4. End-to-End Four-Report Tournament Verification

- [ ] 4.1 Red: write failing end-to-end tests in `tools/test_tournament.py` running `tournament.main` with a fake simulator both with `--keep-recordings` and with default temporary recording discard, asserting that `<output>/<run>/` contains all four space-aligned reports (`results.txt`, `standings.txt`, `team_stats.txt`, `player_stats.txt`) populated with `team_id` folder names.
- [ ] 4.2 Green: wire writing of `team_stats.txt` and `player_stats.txt` into `tools/tournament.py` main flow so 4.1 passes.
- [ ] 4.3 Run `python3 -m unittest discover -s tools -p "test_*.py"` and verify all tests pass cleanly.
