#!/usr/bin/env python3
"""Runs a double round-robin tournament over the ynwa-simulator binary."""

import argparse
import json
import math
import random
import secrets
import subprocess
import sys
import tempfile
from dataclasses import dataclass, field
from datetime import datetime
from pathlib import Path

DEFAULT_TEAMS_DIR = "teams"
DEFAULT_TEMPLATES_DIR = "templates"
DEFAULT_PREAMBLES_DIR = "ynwa-scripts/preambles"
DEFAULT_SIMULATOR = "target/release/ynwa-simulator"
DEFAULT_DURATION = 120.0
DEFAULT_TIMESTEP = 1.0 / 60.0
DEFAULT_TEMPERATURE = 0.7

RESULTS_HEADER = (
    "round",
    "home",
    "away",
    "home_score",
    "away_score",
    "seed",
    "recording",
)
NO_RECORDING = "-"
TEAM_ABSOLUTE_KEYS = (
    "score",
    "possession_time",
    "play_time",
    "shots",
    "passes",
    "accurate_passes",
    "tackles",
    "successful_tackles",
    "dribbles",
    "successful_dribbles",
    "corners",
    "throw_ins",
    "goal_kicks",
    "recoveries",
    "turnovers",
    "saves",
)
PLAYER_ABSOLUTE_KEYS = (
    "touches",
    "possession_time",
    "goals",
    "assists",
    "shots",
    "passes",
    "accurate_passes",
    "passes_received",
    "tackles",
    "successful_tackles",
    "dribbles",
    "successful_dribbles",
    "recoveries",
    "turnovers",
    "saves",
    "distance_covered",
)
STANDINGS_HEADER = (
    "team",
    "played",
    "won",
    "drawn",
    "lost",
    "goals_for",
    "goals_against",
    "goal_difference",
    "points",
)


class TournamentError(Exception):
    pass


@dataclass(frozen=True)
class Metric:
    key: str
    format: str
    numerator: str | None = None
    denominator: str | None = None


TEAM_TOTAL_METRICS = (
    Metric("score", "count"),
    Metric("possession_time", "time"),
    Metric("opponent_possession_time", "time"),
    Metric("play_time", "time"),
    Metric("elapsed_time", "time"),
    Metric("goals_conceded", "count"),
    Metric("shots", "count"),
    Metric("passes", "count"),
    Metric("accurate_passes", "count"),
    Metric("tackles", "count"),
    Metric("successful_tackles", "count"),
    Metric("dribbles", "count"),
    Metric("successful_dribbles", "count"),
    Metric("corners", "count"),
    Metric("throw_ins", "count"),
    Metric("goal_kicks", "count"),
    Metric("recoveries", "count"),
    Metric("turnovers", "count"),
    Metric("saves", "count"),
)
TEAM_PERCENTAGE_METRICS = (
    Metric("possession_pct", "pct", "possession_time", "total_possession_time"),
    Metric("play_time_pct", "pct", "play_time", "elapsed_time"),
    Metric("pass_accuracy_pct", "pct", "accurate_passes", "passes"),
    Metric("tackle_success_pct", "pct", "successful_tackles", "tackles"),
    Metric("dribble_success_pct", "pct", "successful_dribbles", "dribbles"),
    Metric("shot_conversion_pct", "pct", "score", "shots"),
)
PLAYER_OUTFIELD_METRICS = (
    Metric("touches", "count"),
    Metric("possession_time", "time"),
    Metric("distance_covered", "decimal"),
    Metric("goals", "count"),
    Metric("assists", "count"),
    Metric("shots", "count"),
    Metric("shot_conversion_pct", "pct", "goals", "shots"),
    Metric("passes", "count"),
    Metric("accurate_passes", "count"),
    Metric("pass_accuracy_pct", "pct", "accurate_passes", "passes"),
    Metric("passes_received", "count"),
    Metric("tackles", "count"),
    Metric("successful_tackles", "count"),
    Metric("tackle_success_pct", "pct", "successful_tackles", "tackles"),
    Metric("dribbles", "count"),
    Metric("successful_dribbles", "count"),
    Metric("dribble_success_pct", "pct", "successful_dribbles", "dribbles"),
    Metric("recoveries", "count"),
    Metric("turnovers", "count"),
)
PLAYER_PERCENTAGE_METRICS = tuple(
    metric for metric in PLAYER_OUTFIELD_METRICS if metric.denominator is not None
)
GOALKEEPER_METRICS = (
    Metric("saves", "count"),
    Metric("goals_conceded", "count"),
    Metric("touches", "count"),
    Metric("passes", "count"),
    Metric("accurate_passes", "count"),
    Metric("pass_accuracy_pct", "pct", "accurate_passes", "passes"),
    Metric("recoveries", "count"),
    Metric("distance_covered", "decimal"),
)


@dataclass(frozen=True)
class Match:
    round: int
    home: str
    away: str


@dataclass(frozen=True)
class PlayerMatchStats:
    number: int
    stats: dict[str, float]


@dataclass(frozen=True)
class MatchSummary:
    home_score: int
    away_score: int
    elapsed_time: float
    home_team_stats: dict[str, float]
    away_team_stats: dict[str, float]
    home_players: list[PlayerMatchStats]
    away_players: list[PlayerMatchStats]


@dataclass(frozen=True)
class MatchResult:
    match: Match
    home_score: int
    away_score: int
    seed: int
    recording: str
    summary: MatchSummary


@dataclass
class TeamStatTotals:
    team: str
    played: int = 0
    elapsed_time: float = 0.0
    opponent_possession_time: float = 0.0
    goals_conceded: float = 0.0
    stats: dict[str, float] = field(
        default_factory=lambda: {key: 0.0 for key in TEAM_ABSOLUTE_KEYS}
    )


@dataclass
class PlayerStatTotals:
    team: str
    number: int
    played: int = 0
    goals_conceded: float = 0.0
    stats: dict[str, float] = field(
        default_factory=lambda: {key: 0.0 for key in PLAYER_ABSOLUTE_KEYS}
    )


@dataclass
class Standing:
    team: str
    played: int = 0
    won: int = 0
    drawn: int = 0
    lost: int = 0
    goals_for: int = 0
    goals_against: int = 0
    goal_difference: int = 0
    points: int = 0

    def add_result(self, scored: int, conceded: int) -> None:
        self.played += 1
        self.goals_for += scored
        self.goals_against += conceded
        self.goal_difference = self.goals_for - self.goals_against
        if scored > conceded:
            self.won += 1
        elif scored == conceded:
            self.drawn += 1
        else:
            self.lost += 1
        self.points = 3 * self.won + self.drawn


def positive_finite(value: str) -> float:
    try:
        number = float(value)
    except ValueError as error:
        raise argparse.ArgumentTypeError(f"must be a number, got '{value}'") from error
    if not math.isfinite(number) or number <= 0.0:
        raise argparse.ArgumentTypeError(f"must be a positive finite number, got '{value}'")
    return number


def temperature(value: str) -> float:
    try:
        number = float(value)
    except ValueError as error:
        raise argparse.ArgumentTypeError(f"must be a number, got '{value}'") from error
    if not math.isfinite(number) or not 0.0 <= number <= 1.0:
        raise argparse.ArgumentTypeError(f"must be in [0.0, 1.0], got '{value}'")
    return number


def rounds(value: str) -> int:
    try:
        number = int(value)
    except ValueError as error:
        raise argparse.ArgumentTypeError(f"must be an integer, got '{value}'") from error
    if number < 1:
        raise argparse.ArgumentTypeError(f"must be at least 1, got '{value}'")
    return number


def seed(value: str) -> int:
    try:
        number = int(value)
    except ValueError as error:
        raise argparse.ArgumentTypeError(f"must be an integer, got '{value}'") from error
    if not 0 <= number <= 2**64 - 1:
        raise argparse.ArgumentTypeError(f"must be a u64, got '{value}'")
    return number


def parse_args(argv):
    parser = argparse.ArgumentParser(
        description="Run a double round-robin tournament over ynwa-simulator.",
    )
    parser.add_argument(
        "team_ids",
        nargs="+",
        metavar="TEAM",
        help="team folder names under --teams (at least two)",
    )
    parser.add_argument(
        "--teams",
        dest="teams_dir",
        default=DEFAULT_TEAMS_DIR,
        help=f"directory with team folders (default: {DEFAULT_TEAMS_DIR})",
    )
    parser.add_argument(
        "--templates",
        dest="templates_dir",
        default=DEFAULT_TEMPLATES_DIR,
        help=f"directory with task templates (default: {DEFAULT_TEMPLATES_DIR})",
    )
    parser.add_argument(
        "--preambles",
        dest="preambles_dir",
        default=DEFAULT_PREAMBLES_DIR,
        help=f"directory with Lua preambles (default: {DEFAULT_PREAMBLES_DIR})",
    )
    parser.add_argument(
        "--simulator",
        default=DEFAULT_SIMULATOR,
        help=f"ynwa-simulator binary (default: {DEFAULT_SIMULATOR})",
    )
    parser.add_argument(
        "--rounds",
        type=rounds,
        default=1,
        help="number of round-robin rounds, each containing all ordered pairs (default: 1)",
    )
    parser.add_argument(
        "--duration",
        type=positive_finite,
        default=DEFAULT_DURATION,
        help=f"match duration in seconds (default: {DEFAULT_DURATION})",
    )
    parser.add_argument(
        "--timestep",
        type=positive_finite,
        default=DEFAULT_TIMESTEP,
        help=f"simulation timestep in seconds (default: {DEFAULT_TIMESTEP})",
    )
    parser.add_argument(
        "--temperature",
        type=temperature,
        default=DEFAULT_TEMPERATURE,
        help=f"decision temperature in [0, 1] (default: {DEFAULT_TEMPERATURE})",
    )
    parser.add_argument(
        "--seed",
        type=seed,
        default=None,
        help="base seed making the whole tournament reproducible (default: random per match)",
    )
    parser.add_argument(
        "--output",
        type=Path,
        default=Path.home() / ".ynwa" / "tournaments",
        help="root output directory (default: ~/.ynwa/tournaments)",
    )
    parser.add_argument(
        "--name",
        default=None,
        help="run directory name (default: current timestamp)",
    )
    parser.add_argument(
        "--keep-recordings",
        action="store_true",
        help="keep match recordings under <run>/matches instead of discarding them",
    )

    args = parser.parse_args(argv)
    validate(parser, args)
    return args


def validate(parser, args) -> None:
    if len(args.team_ids) < 2:
        parser.error("at least two teams are required")

    teams_dir = Path(args.teams_dir)
    if not teams_dir.is_dir():
        parser.error(f"teams directory not found: {teams_dir}")

    templates_dir = Path(args.templates_dir)
    if not templates_dir.is_dir():
        parser.error(f"templates directory not found: {templates_dir}")

    missing = [team for team in args.team_ids if not (teams_dir / team).is_dir()]
    if missing:
        parser.error(f"team folder(s) not found under {teams_dir}: {', '.join(missing)}")

    if not Path(args.simulator).is_file():
        parser.error(f"simulator binary not found: {args.simulator}")


def build_schedule(team_ids, round_count):
    """One round holds every ordered pair of distinct teams; rounds repeat it."""
    return [
        Match(round=round_number, home=home, away=away)
        for round_number in range(1, round_count + 1)
        for home in team_ids
        for away in team_ids
        if home != away
    ]


def match_seeds(schedule, base_seed):
    if base_seed is None:
        return [secrets.randbits(64) for _ in schedule]
    generator = random.Random(base_seed)
    return [generator.getrandbits(64) for _ in schedule]


def run_simulator(args, match, match_seed, recording_path):
    command = [
        args.simulator,
        "--teams",
        args.teams_dir,
        "--templates",
        args.templates_dir,
        "--preambles",
        args.preambles_dir,
        "--team-a",
        match.home,
        "--team-b",
        match.away,
        "--duration",
        str(args.duration),
        "--timestep",
        str(args.timestep),
        "--temperature",
        str(args.temperature),
        "--seed",
        str(match_seed),
        "--out",
        str(recording_path),
    ]
    completed = subprocess.run(command, capture_output=True, text=True, check=False)
    if completed.returncode != 0:
        details = completed.stderr.strip()
        message = (
            f"{match.home} vs {match.away}: ynwa-simulator exited with "
            f"status {completed.returncode}"
        )
        if details:
            message = f"{message}: {details}"
        raise TournamentError(message)


def _stat_values(entry):
    if not isinstance(entry, dict):
        return {}
    values = entry.get("values", {})
    return values if isinstance(values, dict) else {}


def _normalize_stats(raw_values, default_keys, recording_path, label):
    normalized = {key: 0.0 for key in default_keys}
    if isinstance(raw_values, dict):
        for key, value in raw_values.items():
            try:
                normalized[str(key)] = float(value)
            except (TypeError, ValueError) as error:
                raise TournamentError(
                    f"recording has non-numeric {label} value for {key}: "
                    f"{recording_path}"
                ) from error
    return normalized


def read_match_summary(recording_path):
    """Reads the first and last non-empty recording lines into a match summary."""
    first_line = None
    last_line = None
    line_count = 0
    try:
        with recording_path.open("r", encoding="utf-8") as handle:
            for raw_line in handle:
                line = raw_line.strip()
                if not line:
                    continue
                line_count += 1
                if first_line is None:
                    first_line = line
                last_line = line
    except OSError as error:
        raise TournamentError(f"cannot read recording: {recording_path}") from error
    if first_line is None:
        raise TournamentError(f"recording is empty: {recording_path}")

    header = None
    if line_count > 1:
        try:
            header = json.loads(first_line)
        except json.JSONDecodeError as error:
            raise TournamentError(
                f"recording header is not JSON: {recording_path}"
            ) from error
        if not isinstance(header, dict):
            raise TournamentError(
                f"recording header is not a JSON object: {recording_path}"
            )

    try:
        footer = json.loads(last_line)
    except json.JSONDecodeError as error:
        raise TournamentError(f"recording footer is not JSON: {recording_path}") from error
    if not isinstance(footer, dict):
        raise TournamentError(
            f"recording footer is not a JSON object: {recording_path}"
        )

    try:
        team_stats = footer["team_stats"]
        home_raw = team_stats["A"]["values"]
        away_raw = team_stats["B"]["values"]
    except (KeyError, TypeError) as error:
        raise TournamentError(
            f"recording footer has no team_stats: {recording_path}"
        ) from error
    if not isinstance(home_raw, dict) or not isinstance(away_raw, dict):
        raise TournamentError(
            f"recording footer has no team_stats values: {recording_path}"
        )
    home_team_stats = _normalize_stats(
        home_raw, TEAM_ABSOLUTE_KEYS, recording_path, "team_stats"
    )
    away_team_stats = _normalize_stats(
        away_raw, TEAM_ABSOLUTE_KEYS, recording_path, "team_stats"
    )
    try:
        home_score = int(home_team_stats["score"])
        away_score = int(away_team_stats["score"])
        elapsed_time = float(footer.get("elapsed_time", 0.0))
    except (TypeError, ValueError) as error:
        raise TournamentError(
            f"recording footer has invalid score or elapsed_time: {recording_path}"
        ) from error

    config_players = []
    if header is not None:
        config = header.get("config", {})
        if isinstance(config, dict):
            raw_players = config.get("players", [])
            if isinstance(raw_players, list):
                config_players = raw_players
    raw_player_stats = footer.get("player_stats", [])
    if not isinstance(raw_player_stats, list):
        raise TournamentError(
            f"recording footer has invalid player_stats: {recording_path}"
        )

    home_players = []
    away_players = []
    for index, raw_player in enumerate(config_players):
        if not isinstance(raw_player, dict):
            continue
        team = raw_player.get("team")
        if team not in ("A", "B"):
            continue
        try:
            number = int(raw_player.get("number", 0))
        except (TypeError, ValueError) as error:
            raise TournamentError(
                f"recording header has invalid player number: {recording_path}"
            ) from error
        if index < len(raw_player_stats):
            raw_values = _stat_values(raw_player_stats[index])
        else:
            raw_values = {}
        stats = _normalize_stats(
            raw_values, PLAYER_ABSOLUTE_KEYS, recording_path, "player_stats"
        )
        player = PlayerMatchStats(number=number, stats=stats)
        if team == "A":
            home_players.append(player)
        else:
            away_players.append(player)

    return MatchSummary(
        home_score=home_score,
        away_score=away_score,
        elapsed_time=elapsed_time,
        home_team_stats=home_team_stats,
        away_team_stats=away_team_stats,
        home_players=home_players,
        away_players=away_players,
    )


def play_match(args, match, match_seed, recording_path):
    run_simulator(args, match, match_seed, recording_path)
    return read_match_summary(recording_path)


def play_tournament(args, schedule, seeds, run_dir):
    results = []
    for index, (match, match_seed) in enumerate(zip(schedule, seeds), start=1):
        if args.keep_recordings:
            matches_dir = run_dir / "matches"
            matches_dir.mkdir(parents=True, exist_ok=True)
            recording_path = (
                matches_dir / f"{index:04d}_{match.home}_vs_{match.away}.jsonl"
            )
            recording = f"matches/{recording_path.name}"
            summary = play_match(args, match, match_seed, recording_path)
        else:
            recording = NO_RECORDING
            with tempfile.TemporaryDirectory() as temporary_dir:
                recording_path = Path(temporary_dir) / "match.jsonl"
                summary = play_match(args, match, match_seed, recording_path)

        result = MatchResult(
            match,
            summary.home_score,
            summary.away_score,
            match_seed,
            recording,
            summary,
        )
        results.append(result)
        print(
            f"Round {match.round}: {match.home} {summary.home_score}-"
            f"{summary.away_score} {match.away} (seed {match_seed})"
        )
    return results


def compute_standings(team_ids, results):
    table = {team: Standing(team) for team in team_ids}
    for result in results:
        home = table[result.match.home]
        away = table[result.match.away]
        home.add_result(result.home_score, result.away_score)
        away.add_result(result.away_score, result.home_score)
    return sorted(
        table.values(),
        key=lambda standing: (
            -standing.points,
            -standing.goal_difference,
            -standing.goals_for,
            standing.team,
        ),
    )


def safe_pct(numerator, denominator):
    if denominator <= 0.0:
        return 0.0
    return 100.0 * numerator / denominator


def format_metric(value, format_kind):
    if format_kind == "pct":
        return f"{value:.1f}%"
    if format_kind in ("time", "decimal"):
        return f"{value:.1f}"
    if format_kind == "average":
        return f"{value:.2f}"
    return f"{value:.0f}"


def metric_value(source, metric, raw_value):
    if metric.denominator is None:
        return raw_value(source, metric.key)
    return safe_pct(
        raw_value(source, metric.numerator),
        raw_value(source, metric.denominator),
    )


def team_total_value(totals, key):
    if key == "elapsed_time":
        return totals.elapsed_time
    if key == "opponent_possession_time":
        return totals.opponent_possession_time
    if key == "goals_conceded":
        return totals.goals_conceded
    if key == "total_possession_time":
        return totals.stats.get("possession_time", 0.0) + totals.opponent_possession_time
    return totals.stats.get(key, 0.0)


def aggregate_team_totals(team_ids, results):
    totals = {team: TeamStatTotals(team) for team in team_ids}
    for result in results:
        summary = result.summary
        sides = (
            (
                totals.get(result.match.home),
                summary.home_team_stats,
                summary.away_team_stats,
            ),
            (
                totals.get(result.match.away),
                summary.away_team_stats,
                summary.home_team_stats,
            ),
        )
        for side, own_stats, opponent_stats in sides:
            if side is None:
                continue
            side.played += 1
            side.elapsed_time += summary.elapsed_time
            side.opponent_possession_time += float(
                opponent_stats.get("possession_time", 0.0)
            )
            side.goals_conceded += float(opponent_stats.get("score", 0.0))
            for key in TEAM_ABSOLUTE_KEYS:
                side.stats[key] += float(own_stats.get(key, 0.0))
    return totals


def team_percentages(totals):
    return {
        metric.key: metric_value(totals, metric, team_total_value)
        for metric in TEAM_PERCENTAGE_METRICS
    }


def team_averages(totals):
    if totals.played == 0:
        return {metric.key: 0.0 for metric in TEAM_TOTAL_METRICS}
    return {
        metric.key: team_total_value(totals, metric.key) / totals.played
        for metric in TEAM_TOTAL_METRICS
    }


def format_table(header, rows):
    columns = [header, *rows]
    widths = [
        max(len(str(column[index])) for column in columns)
        for index in range(len(header))
    ]
    lines = []
    for column in columns:
        cells = [
            str(value).ljust(widths[index]) if index == 0 else str(value).rjust(widths[index])
            for index, value in enumerate(column)
        ]
        lines.append("  ".join(cells).rstrip())
    return "\n".join(lines) + "\n"


def format_team_stats(standings, team_totals):
    ordered = [team_totals[standing.team] for standing in standings]
    sections = []
    matches_rows = tuple((totals.team, totals.played) for totals in ordered)
    sections.append(
        "Matches\n" + format_table(("team", "played"), matches_rows).rstrip()
    )
    for metric in TEAM_TOTAL_METRICS:
        rows = tuple(
            (
                totals.team,
                format_metric(team_total_value(totals, metric.key), metric.format),
                format_metric(team_averages(totals)[metric.key], "average"),
            )
            for totals in ordered
        )
        sections.append(
            f"{metric.key}\n"
            + format_table(("team", "total", "per_match"), rows).rstrip()
        )
    for metric in TEAM_PERCENTAGE_METRICS:
        rows = tuple(
            (
                totals.team,
                format_metric(
                    team_percentages(totals)[metric.key], metric.format
                ),
            )
            for totals in ordered
        )
        sections.append(
            f"{metric.key}\n" + format_table(("team", "pct"), rows).rstrip()
        )
    return "\n\n".join(sections) + "\n"


def write_team_stats_report(run_dir, standings, team_totals):
    (run_dir / "team_stats.txt").write_text(
        format_team_stats(standings, team_totals), encoding="utf-8"
    )


def player_total_value(player, key):
    if key == "goals_conceded":
        return player.goals_conceded
    return player.stats.get(key, 0.0)


def player_percentages(player):
    return {
        metric.key: metric_value(player, metric, player_total_value)
        for metric in PLAYER_PERCENTAGE_METRICS
    }


def aggregate_player_totals(results):
    totals = {}

    def add_player(team, player, goals_conceded):
        key = (team, player.number)
        total = totals.get(key)
        if total is None:
            total = PlayerStatTotals(team=team, number=player.number)
            totals[key] = total
        total.played += 1
        total.goals_conceded += goals_conceded
        for stat_key in PLAYER_ABSOLUTE_KEYS:
            total.stats[stat_key] += float(player.stats.get(stat_key, 0.0))

    for result in results:
        summary = result.summary
        for player in summary.home_players:
            add_player(result.match.home, player, summary.away_score)
        for player in summary.away_players:
            add_player(result.match.away, player, summary.home_score)
    return totals


def player_metric_eligible(player, metric):
    if metric.denominator is None:
        return True
    return player_total_value(player, metric.denominator) > 0.0


def rank_players(players, metric, top, limit=5):
    eligible = [
        player for player in players if player_metric_eligible(player, metric)
    ]

    def value(player):
        return metric_value(player, metric, player_total_value)

    if top:
        ordered = sorted(eligible, key=lambda p: (-value(p), p.team, p.number))
    else:
        ordered = sorted(eligible, key=lambda p: (value(p), p.team, p.number))
    return ordered[:limit]


def format_leaderboard(players, metric):
    if not players:
        return "(no eligible players)"
    rows = tuple(
        (
            player.team,
            player.number,
            format_metric(
                metric_value(player, metric, player_total_value), metric.format
            ),
        )
        for player in players
    )
    return format_table(("team", "number", "value"), rows).rstrip()


def format_player_stats(players):
    players = list(players)
    outfield = [player for player in players if player.number != 1]
    goalkeepers = sorted(
        (player for player in players if player.number == 1),
        key=lambda player: (player.team, player.number),
    )
    sections = []
    for metric in PLAYER_OUTFIELD_METRICS:
        top = rank_players(outfield, metric, top=True)
        bottom = rank_players(outfield, metric, top=False)
        sections.append(
            f"{metric.key}\nTop 5\n{format_leaderboard(top, metric)}\n\n"
            f"Bottom 5\n{format_leaderboard(bottom, metric)}"
        )
    if goalkeepers:
        header = (
            "team",
            "number",
            *(metric.key for metric in GOALKEEPER_METRICS),
        )
        rows = tuple(
            (
                goalkeeper.team,
                goalkeeper.number,
                *(
                    format_metric(
                        metric_value(
                            goalkeeper, metric, player_total_value
                        ),
                        metric.format,
                    )
                    for metric in GOALKEEPER_METRICS
                ),
            )
            for goalkeeper in goalkeepers
        )
        goalkeeper_table = format_table(header, rows).rstrip()
    else:
        goalkeeper_table = "(no goalkeepers)"
    sections.append(f"Goalkeepers\n{goalkeeper_table}")
    return "\n\n".join(sections) + "\n"


def write_player_stats_report(run_dir, player_totals):
    players = (
        player_totals.values()
        if isinstance(player_totals, dict)
        else player_totals
    )
    (run_dir / "player_stats.txt").write_text(
        format_player_stats(players), encoding="utf-8"
    )


def write_reports(run_dir, results, standings):
    result_rows = [
        (
            result.match.round,
            result.match.home,
            result.match.away,
            result.home_score,
            result.away_score,
            result.seed,
            result.recording,
        )
        for result in results
    ]
    standings_rows = [
        (
            standing.team,
            standing.played,
            standing.won,
            standing.drawn,
            standing.lost,
            standing.goals_for,
            standing.goals_against,
            standing.goal_difference,
            standing.points,
        )
        for standing in standings
    ]
    (run_dir / "results.txt").write_text(
        format_table(RESULTS_HEADER, result_rows), encoding="utf-8"
    )
    (run_dir / "standings.txt").write_text(
        format_table(STANDINGS_HEADER, standings_rows), encoding="utf-8"
    )


def main(argv=None):
    args = parse_args(argv)
    run_name = args.name or datetime.now().strftime("%Y%m%d-%H%M%S")
    run_dir = (Path(args.output).expanduser() / run_name).resolve()
    run_dir.mkdir(parents=True, exist_ok=True)

    schedule = build_schedule(args.team_ids, args.rounds)
    seeds = match_seeds(schedule, args.seed)

    try:
        results = play_tournament(args, schedule, seeds, run_dir)
    except TournamentError as error:
        print(f"Error: {error}", file=sys.stderr)
        return 1

    standings = compute_standings(args.team_ids, results)
    team_totals = aggregate_team_totals(args.team_ids, results)
    player_totals = aggregate_player_totals(results)
    write_reports(run_dir, results, standings)
    write_team_stats_report(run_dir, standings, team_totals)
    write_player_stats_report(run_dir, player_totals)
    print(f"Results: {run_dir / 'results.txt'}")
    print(f"Standings: {run_dir / 'standings.txt'}")
    print(f"Team stats: {run_dir / 'team_stats.txt'}")
    print(f"Player stats: {run_dir / 'player_stats.txt'}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
