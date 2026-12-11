## REMOVED Requirements

### Requirement: Scenario Team Sets as Canonical Visual Review Data
**Reason**: Visual review of integration-test scenarios is performed by replaying the recorded `<home>/.ynwa/scenarios/<name>.jsonl` artifact via `ynwa-player --replay` (or `./tools/replay.sh`), and `ynwa-player` no longer accepts positional `<teams_path>` directories after migrating to SQLite team storage.
**Migration**: Run the scenario test to produce `<home>/.ynwa/scenarios/<name>.jsonl` and inspect it via `./tools/replay.sh <home>/.ynwa/scenarios/<name>.jsonl`.

