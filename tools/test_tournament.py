#!/usr/bin/env python3
"""Validation tests for tools/tournament.py."""

import argparse
import json
import os
import stat
import sys
import tempfile
import unittest
from pathlib import Path

TOOLS_DIR = Path(__file__).resolve().parent
sys.path.insert(0, str(TOOLS_DIR))

import tournament  # noqa: E402


def write_fake_simulator(path: Path, argv_log: Path) -> None:
    path.write_text(
        "#!/usr/bin/env python3\n"
        "import json, sys\n"
        f"argv = sys.argv[1:]\n"
        f"open({str(argv_log)!r}, 'w').write(json.dumps(argv))\n"
        "out = argv[argv.index('--out') + 1]\n"
        "footer = {'team_stats': {'A': {'values': {'score': 1}}, 'B': {'values': {'score': 0}}}}\n"
        "open(out, 'w').write(json.dumps(footer) + '\\n')\n",
        encoding="utf-8",
    )
    path.chmod(path.stat().st_mode | stat.S_IEXEC)


def write_reporting_simulator(path: Path) -> None:
    path.write_text(
        """#!/usr/bin/env python3
import json
import sys

argv = sys.argv[1:]

def option(name):
    return argv[argv.index(name) + 1]

team_a = option('--team-a')
team_b = option('--team-b')
out = option('--out')

header = {
    'type': 'header',
    'config': {
        'team_a_display_name': 'Display ' + team_a,
        'team_b_display_name': 'Display ' + team_b,
        'players': [
            {'team': 'A', 'number': 1, 'name': team_a + '_keeper'},
            {'team': 'A', 'number': 9, 'name': team_a + '_striker'},
            {'team': 'B', 'number': 1, 'name': team_b + '_keeper'},
            {'team': 'B', 'number': 9, 'name': team_b + '_striker'},
        ],
    },
}

def team_values(score, base):
    return {
        'score': score,
        'possession_time': 55.0 + base,
        'play_time': 50.0 + base,
        'shots': 4 + base,
        'passes': 10 + base,
        'accurate_passes': 8 + base,
        'tackles': 2,
        'successful_tackles': 1,
        'dribbles': 3,
        'successful_dribbles': 2,
        'corners': 1,
        'throw_ins': 2,
        'goal_kicks': 3,
        'recoveries': 4,
        'turnovers': 5,
        'saves': 6,
    }

def player_values(goals, base):
    return {
        'touches': 10 + base,
        'possession_time': 20.0 + base,
        'distance_covered': 500.0 + base,
        'goals': goals,
        'assists': 1,
        'shots': 2,
        'passes': 5 + base,
        'accurate_passes': 4 + base,
        'passes_received': 3,
        'tackles': 2,
        'successful_tackles': 1,
        'dribbles': 1,
        'successful_dribbles': 1,
        'recoveries': 2,
        'turnovers': 1,
        'saves': 3,
    }

footer = {
    'type': 'footer',
    'elapsed_time': 120.0,
    'team_stats': {
        'A': {'values': team_values(2, 0)},
        'B': {'values': team_values(1, 5)},
    },
    'player_stats': [
        {'values': player_values(1, 0)},
        {'values': player_values(1, 2)},
        {'values': player_values(0, 5)},
        {'values': player_values(0, 7)},
    ],
}

with open(out, 'w', encoding='utf-8') as handle:
    handle.write(json.dumps(header) + '\\n')
    handle.write(json.dumps({'type': 'event', 'timestamp': 0.1, 'event': {}}) + '\\n')
    handle.write(json.dumps(footer) + '\\n')
""",
        encoding="utf-8",
    )
    path.chmod(path.stat().st_mode | stat.S_IEXEC)


def write_recording(path: Path, header, footer, events=()) -> None:
    lines = []
    if header is not None:
        lines.append(json.dumps(header))
    lines.extend(json.dumps(event) for event in events)
    lines.append(json.dumps(footer))
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")


def player_entry(team: str, number: int, name: str):
    return {"team": team, "number": number, "name": name}


def footer_payload(home_values, away_values, elapsed_time=120.0, player_stats=()):
    return {
        "type": "footer",
        "elapsed_time": elapsed_time,
        "team_stats": {
            "A": {"values": home_values},
            "B": {"values": away_values},
        },
        "player_stats": [{"values": values} for values in player_stats],
    }


def team_stat_values(values):
    stats = {key: 0.0 for key in tournament.TEAM_ABSOLUTE_KEYS}
    stats.update({key: float(value) for key, value in values.items()})
    return stats


def make_match_result(
    home,
    away,
    home_values,
    away_values,
    elapsed_time=120.0,
    home_players=(),
    away_players=(),
    round_number=1,
):
    summary = tournament.MatchSummary(
        home_score=int(home_values.get("score", 0)),
        away_score=int(away_values.get("score", 0)),
        elapsed_time=elapsed_time,
        home_team_stats=team_stat_values(home_values),
        away_team_stats=team_stat_values(away_values),
        home_players=list(home_players),
        away_players=list(away_players),
    )
    return tournament.MatchResult(
        tournament.Match(round_number, home, away),
        summary.home_score,
        summary.away_score,
        0,
        "-",
        summary,
    )


def two_match_team_results():
    match1 = make_match_result(
        "alpha",
        "beta",
        {
            "score": 2,
            "possession_time": 60.0,
            "play_time": 60.0,
            "shots": 4,
            "passes": 10,
            "accurate_passes": 8,
            "tackles": 2,
            "successful_tackles": 1,
            "dribbles": 3,
            "successful_dribbles": 2,
            "possession_pct": 99.0,
            "play_time_pct": 99.0,
            "pass_accuracy_pct": 99.0,
            "tackle_success_pct": 99.0,
            "dribble_success_pct": 99.0,
            "shot_conversion_pct": 99.0,
        },
        {
            "score": 1,
            "possession_time": 40.0,
            "play_time": 40.0,
            "shots": 5,
            "passes": 20,
            "accurate_passes": 10,
            "tackles": 2,
            "successful_tackles": 1,
            "dribbles": 2,
            "successful_dribbles": 0,
        },
        elapsed_time=100.0,
        round_number=1,
    )
    match2 = make_match_result(
        "beta",
        "alpha",
        {
            "score": 2,
            "possession_time": 70.0,
            "play_time": 70.0,
            "shots": 2,
            "passes": 20,
            "accurate_passes": 10,
            "tackles": 2,
            "successful_tackles": 1,
            "dribbles": 1,
            "successful_dribbles": 1,
        },
        {
            "score": 0,
            "possession_time": 30.0,
            "play_time": 30.0,
            "shots": 6,
            "passes": 30,
            "accurate_passes": 12,
            "tackles": 3,
            "successful_tackles": 0,
            "dribbles": 1,
            "successful_dribbles": 0,
        },
        elapsed_time=200.0,
        round_number=2,
    )
    return [match1, match2]


def player_stats_values(values):
    stats = {key: 0.0 for key in tournament.PLAYER_ABSOLUTE_KEYS}
    stats.update({key: float(value) for key, value in values.items()})
    return stats


def make_player(number, values=None):
    return tournament.PlayerMatchStats(
        number=number,
        stats=player_stats_values(values or {}),
    )


def player_leaderboard_rows(report, metric_key, label):
    lines = report.splitlines()
    start = lines.index(metric_key)
    label_index = lines.index(label, start + 1)
    content_index = label_index + 1
    if lines[content_index].strip() == "(no eligible players)":
        return []
    rows = []
    for line in lines[content_index:]:
        if not line.strip():
            break
        rows.append(line.split())
    header = rows[0]
    return [dict(zip(header, row)) for row in rows[1:]]


def goalkeeper_report_rows(report):
    lines = report.splitlines()
    start = lines.index("Goalkeepers")
    content_index = start + 1
    if lines[content_index].strip() == "(no goalkeepers)":
        return []
    rows = []
    for line in lines[content_index:]:
        if not line.strip():
            break
        rows.append(line.split())
    header = rows[0]
    return [dict(zip(header, row)) for row in rows[1:]]


def report_section_rows(report, title):
    lines = report.splitlines()
    start = lines.index(title)
    rows = []
    for line in lines[start + 1 :]:
        if not line.strip():
            break
        rows.append(line.split())
    return rows


def team_rows_by_team(report, title):
    rows = report_section_rows(report, title)
    header = rows[0]
    team_index = header.index("team")
    return header, {row[team_index]: row for row in rows[1:]}


OUTFIELD_METRIC_KEYS = (
    "touches",
    "possession_time",
    "distance_covered",
    "goals",
    "assists",
    "shots",
    "shot_conversion_pct",
    "passes",
    "accurate_passes",
    "pass_accuracy_pct",
    "passes_received",
    "tackles",
    "successful_tackles",
    "tackle_success_pct",
    "dribbles",
    "successful_dribbles",
    "dribble_success_pct",
    "recoveries",
    "turnovers",
)

PERCENTAGE_METRIC_KEYS = (
    ("pass_accuracy_pct", "accurate_passes", "passes"),
    ("tackle_success_pct", "successful_tackles", "tackles"),
    ("dribble_success_pct", "successful_dribbles", "dribbles"),
    ("shot_conversion_pct", "goals", "shots"),
)


def build_full_roster(team_index):
    players = [
        make_player(
            1,
            {"touches": 1000, "saves": 5, "passes": 1, "accurate_passes": 1},
        )
    ]
    for number in range(2, 12):
        base = team_index * 10 + number
        players.append(
            make_player(
                number,
                {
                    "touches": base,
                    "possession_time": float(base),
                    "distance_covered": float(base * 10),
                    "goals": number % 3,
                    "assists": number % 2,
                    "shots": number,
                    "passes": number + 1,
                    "accurate_passes": number,
                    "passes_received": number,
                    "tackles": number,
                    "successful_tackles": number - 1,
                    "dribbles": number,
                    "successful_dribbles": number - 1,
                    "recoveries": number,
                    "turnovers": number,
                },
            )
        )
    return players


class PlayerStatisticsTests(unittest.TestCase):
    def test_player_totals_merge_home_and_away_and_recompute_percentages(self):
        match1 = make_match_result(
            "alpha",
            "beta",
            {"score": 2},
            {"score": 1},
            elapsed_time=100.0,
            home_players=[
                make_player(
                    9,
                    {
                        "goals": 1,
                        "shots": 1,
                        "passes": 1,
                        "accurate_passes": 1,
                        "tackles": 1,
                        "successful_tackles": 1,
                        "dribbles": 1,
                        "successful_dribbles": 1,
                        "touches": 10,
                        "distance_covered": 100.0,
                        "pass_accuracy_pct": 99.0,
                        "tackle_success_pct": 99.0,
                        "dribble_success_pct": 99.0,
                        "shot_conversion_pct": 99.0,
                    },
                )
            ],
            round_number=1,
        )
        match2 = make_match_result(
            "beta",
            "alpha",
            {"score": 0},
            {"score": 1},
            elapsed_time=200.0,
            away_players=[
                make_player(
                    9,
                    {
                        "goals": 0,
                        "shots": 3,
                        "passes": 3,
                        "accurate_passes": 0,
                        "tackles": 2,
                        "successful_tackles": 0,
                        "dribbles": 2,
                        "successful_dribbles": 0,
                        "touches": 20,
                        "distance_covered": 200.0,
                    },
                )
            ],
            round_number=2,
        )

        players = tournament.aggregate_player_totals([match1, match2])
        self.assertEqual(list(players), [("alpha", 9)])
        player = players[("alpha", 9)]
        self.assertFalse(hasattr(player, "name"))
        self.assertEqual(player.played, 2)
        self.assertAlmostEqual(player.goals_conceded, 1.0)
        self.assertEqual(player.stats["goals"], 1.0)
        self.assertEqual(player.stats["shots"], 4.0)
        self.assertEqual(player.stats["passes"], 4.0)
        self.assertEqual(player.stats["accurate_passes"], 1.0)
        self.assertEqual(player.stats["tackles"], 3.0)
        self.assertEqual(player.stats["successful_tackles"], 1.0)
        self.assertEqual(player.stats["dribbles"], 3.0)
        self.assertEqual(player.stats["successful_dribbles"], 1.0)
        self.assertEqual(player.stats["touches"], 30.0)
        self.assertEqual(player.stats["distance_covered"], 300.0)
        percentages = tournament.player_percentages(player)
        self.assertAlmostEqual(percentages["pass_accuracy_pct"], 25.0)
        self.assertAlmostEqual(percentages["tackle_success_pct"], 100.0 / 3.0)
        self.assertAlmostEqual(percentages["dribble_success_pct"], 100.0 / 3.0)
        self.assertAlmostEqual(percentages["shot_conversion_pct"], 25.0)

    def test_outfield_leaderboards_cover_all_teams_with_5_rows_and_exclude_goalkeepers(self):
        alpha = build_full_roster(0)
        beta = build_full_roster(1)
        gamma = build_full_roster(2)
        results = [
            make_match_result(
                "alpha",
                "beta",
                {"score": 1},
                {"score": 0},
                home_players=alpha,
                away_players=beta,
                round_number=1,
            ),
            make_match_result(
                "beta",
                "gamma",
                {"score": 1},
                {"score": 0},
                home_players=beta,
                away_players=gamma,
                round_number=2,
            ),
            make_match_result(
                "gamma",
                "alpha",
                {"score": 1},
                {"score": 0},
                home_players=gamma,
                away_players=alpha,
                round_number=3,
            ),
        ]

        players = tournament.aggregate_player_totals(results)
        self.assertEqual(len(players), 33)
        self.assertEqual(players[("alpha", 2)].played, 2)
        report = tournament.format_player_stats(players.values())

        for metric_key in OUTFIELD_METRIC_KEYS:
            with self.subTest(metric=metric_key):
                top = player_leaderboard_rows(report, metric_key, "Top 5")
                bottom = player_leaderboard_rows(report, metric_key, "Bottom 5")
                self.assertEqual(len(top), 5)
                self.assertEqual(len(bottom), 5)
                self.assertTrue(all(row["number"] != "1" for row in top))
                self.assertTrue(all(row["number"] != "1" for row in bottom))

        top_touches = player_leaderboard_rows(report, "touches", "Top 5")
        bottom_touches = player_leaderboard_rows(report, "touches", "Bottom 5")
        self.assertEqual(
            [(row["team"], row["number"]) for row in top_touches],
            [
                ("gamma", "11"),
                ("gamma", "10"),
                ("gamma", "9"),
                ("gamma", "8"),
                ("gamma", "7"),
            ],
        )
        self.assertEqual(
            [(row["team"], row["number"]) for row in bottom_touches],
            [
                ("alpha", "2"),
                ("alpha", "3"),
                ("alpha", "4"),
                ("alpha", "5"),
                ("alpha", "6"),
            ],
        )

    def test_small_outfield_pool_renders_all_available_players(self):
        result = make_match_result(
            "alpha",
            "beta",
            {"score": 0},
            {"score": 0},
            home_players=[
                make_player(2, {"touches": 10}),
                make_player(3, {"touches": 20}),
            ],
            away_players=[
                make_player(2, {"touches": 30}),
                make_player(3, {"touches": 40}),
            ],
        )
        players = tournament.aggregate_player_totals([result])
        report = tournament.format_player_stats(players.values())

        top = player_leaderboard_rows(report, "touches", "Top 5")
        bottom = player_leaderboard_rows(report, "touches", "Bottom 5")
        self.assertEqual(len(top), 4)
        self.assertEqual(len(bottom), 4)
        self.assertEqual(
            [(row["team"], row["number"]) for row in top],
            [("beta", "3"), ("beta", "2"), ("alpha", "3"), ("alpha", "2")],
        )
        self.assertEqual(
            [(row["team"], row["number"]) for row in bottom],
            [("alpha", "2"), ("alpha", "3"), ("beta", "2"), ("beta", "3")],
        )
        self.assertNotIn("name", top[0])
        self.assertEqual(goalkeeper_report_rows(report), [])

    def test_percentage_leaderboards_exclude_zero_attempts_and_handle_empty_eligible(self):
        for metric_key, numerator_key, denominator_key in PERCENTAGE_METRIC_KEYS:
            with self.subTest(metric=metric_key):
                result = make_match_result(
                    "alpha",
                    "beta",
                    {"score": 0},
                    {"score": 0},
                    home_players=[
                        make_player(
                            2,
                            {numerator_key: 1, denominator_key: 1},
                        ),
                        make_player(
                            3,
                            {numerator_key: 0, denominator_key: 3},
                        ),
                        make_player(4, {}),
                    ],
                )
                players = tournament.aggregate_player_totals([result])
                report = tournament.format_player_stats(players.values())
                top = player_leaderboard_rows(report, metric_key, "Top 5")
                bottom = player_leaderboard_rows(report, metric_key, "Bottom 5")
                top_numbers = [row["number"] for row in top]
                bottom_numbers = [row["number"] for row in bottom]
                self.assertEqual(top_numbers, ["2", "3"])
                self.assertEqual(bottom_numbers, ["3", "2"])
                self.assertEqual(top[0]["value"], "100.0%")
                self.assertEqual(bottom[0]["value"], "0.0%")
                self.assertNotIn("4", top_numbers)
                self.assertNotIn("4", bottom_numbers)
                self.assertNotIn("name", top[0])

        empty_result = make_match_result(
            "alpha",
            "beta",
            {"score": 0},
            {"score": 0},
            home_players=[make_player(2, {})],
        )
        empty_players = tournament.aggregate_player_totals([empty_result])
        empty_report = tournament.format_player_stats(empty_players.values())
        for metric_key, _numerator, _denominator in PERCENTAGE_METRIC_KEYS:
            with self.subTest(metric=metric_key, empty=True):
                self.assertEqual(
                    player_leaderboard_rows(empty_report, metric_key, "Top 5"), []
                )
                self.assertEqual(
                    player_leaderboard_rows(empty_report, metric_key, "Bottom 5"), []
                )

    def test_goalkeeper_summary_sums_goals_conceded_from_home_and_away_and_is_separate(self):
        match1 = make_match_result(
            "alpha",
            "beta",
            {"score": 4},
            {"score": 1},
            home_players=[
                make_player(
                    1,
                    {
                        "saves": 2,
                        "touches": 10,
                        "passes": 5,
                        "accurate_passes": 4,
                        "recoveries": 3,
                        "distance_covered": 100.0,
                    },
                ),
                make_player(9, {"touches": 1}),
            ],
            away_players=[
                make_player(
                    1,
                    {
                        "saves": 3,
                        "touches": 12,
                        "passes": 6,
                        "accurate_passes": 4,
                        "recoveries": 2,
                        "distance_covered": 60.0,
                    },
                )
            ],
            round_number=1,
        )
        match2 = make_match_result(
            "beta",
            "alpha",
            {"score": 2},
            {"score": 0},
            home_players=[
                make_player(
                    1,
                    {
                        "saves": 1,
                        "touches": 8,
                        "passes": 4,
                        "accurate_passes": 2,
                        "recoveries": 2,
                        "distance_covered": 40.0,
                    },
                )
            ],
            away_players=[
                make_player(
                    1,
                    {
                        "saves": 1,
                        "touches": 8,
                        "passes": 3,
                        "accurate_passes": 2,
                        "recoveries": 1,
                        "distance_covered": 50.0,
                    },
                ),
                make_player(9, {"touches": 1}),
            ],
            round_number=2,
        )

        players = tournament.aggregate_player_totals([match1, match2])
        report = tournament.format_player_stats(players.values())
        goalkeepers = goalkeeper_report_rows(report)
        self.assertEqual([row["team"] for row in goalkeepers], ["alpha", "beta"])
        alpha = goalkeepers[0]
        self.assertEqual(alpha["number"], "1")
        self.assertNotIn("name", alpha)
        self.assertEqual(alpha["saves"], "3")
        self.assertEqual(alpha["goals_conceded"], "3")
        self.assertEqual(alpha["touches"], "18")
        self.assertEqual(alpha["passes"], "8")
        self.assertEqual(alpha["accurate_passes"], "6")
        self.assertEqual(alpha["pass_accuracy_pct"], "75.0%")
        self.assertEqual(alpha["recoveries"], "4")
        self.assertEqual(alpha["distance_covered"], "150.0")
        beta = goalkeepers[1]
        self.assertEqual(beta["goals_conceded"], "4")
        self.assertEqual(beta["saves"], "4")

        top_touches = player_leaderboard_rows(report, "touches", "Top 5")
        self.assertEqual(
            [(row["team"], row["number"]) for row in top_touches],
            [("alpha", "9")],
        )

    def test_player_leaderboard_ties_break_by_team_then_number_in_top_and_bottom(self):
        goals = {
            ("beta", 9): 5,
            ("alpha", 8): 5,
            ("gamma", 2): 5,
            ("gamma", 3): 1,
            ("beta", 4): 1,
            ("alpha", 11): 1,
            ("beta", 2): 1,
            ("alpha", 5): 1,
        }
        rosters = {}
        for team in ("alpha", "beta", "gamma"):
            rosters[team] = [
                make_player(number, {"goals": value})
                for (player_team, number), value in goals.items()
                if player_team == team
            ]
        results = [
            make_match_result(
                "alpha",
                "beta",
                {"score": 0},
                {"score": 0},
                home_players=rosters["alpha"],
                away_players=rosters["beta"],
                round_number=1,
            ),
            make_match_result(
                "beta",
                "gamma",
                {"score": 0},
                {"score": 0},
                home_players=rosters["beta"],
                away_players=rosters["gamma"],
                round_number=2,
            ),
            make_match_result(
                "gamma",
                "alpha",
                {"score": 0},
                {"score": 0},
                home_players=rosters["gamma"],
                away_players=rosters["alpha"],
                round_number=3,
            ),
        ]
        players = tournament.aggregate_player_totals(results)
        report = tournament.format_player_stats(players.values())

        top = player_leaderboard_rows(report, "goals", "Top 5")
        bottom = player_leaderboard_rows(report, "goals", "Bottom 5")
        self.assertEqual(
            [(row["team"], row["number"]) for row in top],
            [
                ("alpha", "8"),
                ("beta", "9"),
                ("gamma", "2"),
                ("alpha", "5"),
                ("alpha", "11"),
            ],
        )
        self.assertEqual(
            [(row["team"], row["number"]) for row in bottom],
            [
                ("alpha", "5"),
                ("alpha", "11"),
                ("beta", "2"),
                ("beta", "4"),
                ("gamma", "3"),
            ],
        )
        self.assertEqual(
            report, tournament.format_player_stats(players.values())
        )


class TeamStatisticsTests(unittest.TestCase):
    def test_team_totals_sum_home_and_away_matches_and_recompute_percentages(self):
        results = two_match_team_results()
        totals = tournament.aggregate_team_totals(["alpha", "beta"], results)

        alpha = totals["alpha"]
        self.assertEqual(alpha.played, 2)
        self.assertAlmostEqual(alpha.elapsed_time, 300.0)
        self.assertAlmostEqual(alpha.opponent_possession_time, 110.0)
        self.assertAlmostEqual(alpha.goals_conceded, 3.0)
        self.assertEqual(alpha.stats["score"], 2.0)
        self.assertEqual(alpha.stats["passes"], 40.0)
        self.assertEqual(alpha.stats["accurate_passes"], 20.0)
        self.assertEqual(alpha.stats["shots"], 10.0)
        self.assertEqual(alpha.stats["possession_time"], 90.0)
        self.assertEqual(alpha.stats["play_time"], 90.0)

        percentages = tournament.team_percentages(alpha)
        self.assertAlmostEqual(percentages["possession_pct"], 45.0)
        self.assertAlmostEqual(percentages["play_time_pct"], 30.0)
        self.assertAlmostEqual(percentages["pass_accuracy_pct"], 50.0)
        self.assertAlmostEqual(percentages["tackle_success_pct"], 20.0)
        self.assertAlmostEqual(percentages["dribble_success_pct"], 50.0)
        self.assertAlmostEqual(percentages["shot_conversion_pct"], 20.0)

        beta = totals["beta"]
        self.assertEqual(beta.played, 2)
        self.assertEqual(beta.stats["score"], 3.0)
        self.assertAlmostEqual(beta.opponent_possession_time, 90.0)
        self.assertAlmostEqual(beta.goals_conceded, 2.0)
        beta_percentages = tournament.team_percentages(beta)
        self.assertAlmostEqual(beta_percentages["possession_pct"], 55.0)
        self.assertAlmostEqual(beta_percentages["play_time_pct"], 110.0 / 3.0)
        self.assertAlmostEqual(beta_percentages["pass_accuracy_pct"], 50.0)

    def test_team_percentages_and_averages_guard_zero_denominators_and_no_matches(self):
        totals = tournament.aggregate_team_totals(["ghost"], [])
        ghost = totals["ghost"]
        self.assertEqual(ghost.played, 0)
        self.assertTrue(
            all(value == 0.0 for value in tournament.team_percentages(ghost).values())
        )
        self.assertTrue(
            all(value == 0.0 for value in tournament.team_averages(ghost).values())
        )

        zero_match = make_match_result(
            "alpha", "beta", {"score": 0}, {"score": 0}, elapsed_time=0.0
        )
        played = tournament.aggregate_team_totals(
            ["alpha", "beta"], [zero_match]
        )["alpha"]
        self.assertEqual(played.played, 1)
        self.assertTrue(
            all(value == 0.0 for value in tournament.team_percentages(played).values())
        )
        self.assertEqual(tournament.team_averages(played)["passes"], 0.0)

    def test_team_stats_report_uses_narrow_tables_ordered_by_standings(self):
        results = two_match_team_results()
        standings = tournament.compute_standings(["alpha", "beta"], results)
        self.assertEqual([standing.team for standing in standings], ["beta", "alpha"])
        totals = tournament.aggregate_team_totals(["alpha", "beta"], results)

        report = tournament.format_team_stats(standings, totals)

        titles = (
            "Matches",
            *(metric.key for metric in tournament.TEAM_TOTAL_METRICS),
            *(metric.key for metric in tournament.TEAM_PERCENTAGE_METRICS),
        )
        for title in titles:
            with self.subTest(title=title):
                rows = report_section_rows(report, title)
                header = rows[0]
                self.assertLessEqual(len(header), 4)
                team_index = header.index("team")
                self.assertEqual(
                    [row[team_index] for row in rows[1:]], ["beta", "alpha"]
                )

        matches_header, matches_rows = team_rows_by_team(report, "Matches")
        self.assertEqual(matches_header, ["team", "played"])
        self.assertEqual(
            dict(zip(matches_header, matches_rows["alpha"]))["played"], "2"
        )

        def metric_values(title, team):
            header, rows = team_rows_by_team(report, title)
            return dict(zip(header, rows[team]))

        score = metric_values("score", "alpha")
        self.assertEqual(score["total"], "2")
        self.assertEqual(score["per_match"], "1.00")
        elapsed = metric_values("elapsed_time", "alpha")
        self.assertEqual(elapsed["total"], "300.0")
        self.assertEqual(elapsed["per_match"], "150.00")
        possession = metric_values("possession_time", "alpha")
        self.assertEqual(possession["total"], "90.0")
        self.assertEqual(possession["per_match"], "45.00")
        opponent_possession = metric_values(
            "opponent_possession_time", "alpha"
        )
        self.assertEqual(opponent_possession["total"], "110.0")
        self.assertEqual(opponent_possession["per_match"], "55.00")
        play_time = metric_values("play_time", "alpha")
        self.assertEqual(play_time["total"], "90.0")
        self.assertEqual(play_time["per_match"], "45.00")
        conceded = metric_values("goals_conceded", "alpha")
        self.assertEqual(conceded["total"], "3")
        self.assertEqual(conceded["per_match"], "1.50")
        passes = metric_values("passes", "alpha")
        self.assertEqual(passes["total"], "40")
        self.assertEqual(passes["per_match"], "20.00")
        accurate_passes = metric_values("accurate_passes", "alpha")
        self.assertEqual(accurate_passes["total"], "20")
        self.assertEqual(accurate_passes["per_match"], "10.00")
        shots = metric_values("shots", "alpha")
        self.assertEqual(shots["total"], "10")
        self.assertEqual(shots["per_match"], "5.00")

        expected_percentages = {
            "possession_pct": "45.0%",
            "play_time_pct": "30.0%",
            "pass_accuracy_pct": "50.0%",
            "tackle_success_pct": "20.0%",
            "dribble_success_pct": "50.0%",
            "shot_conversion_pct": "20.0%",
        }
        for title, expected in expected_percentages.items():
            with self.subTest(percentage=title):
                values = metric_values(title, "alpha")
                self.assertEqual(values["pct"], expected)

        self.assertNotIn("\t", report)
        for line in report.splitlines():
            self.assertEqual(line, line.rstrip())


class TournamentCliTests(unittest.TestCase):
    def make_workspace(self, label: str):
        temp = tempfile.TemporaryDirectory(prefix=f"tournament_{label}_")
        root = Path(temp.name)
        teams = root / "teams"
        templates = root / "templates"
        (teams / "alpha").mkdir(parents=True)
        (teams / "beta").mkdir(parents=True)
        templates.mkdir()
        simulator = root / "fake-simulator"
        log = root / "argv.json"
        write_fake_simulator(simulator, log)
        return temp, root, teams, templates, simulator, log

    def parse_in_cwd(self, cwd: Path, argv):
        previous = os.getcwd()
        os.chdir(cwd)
        try:
            return tournament.parse_args(argv)
        finally:
            os.chdir(previous)

    def test_templates_defaults_to_templates_directory(self):
        temp, root, teams, _templates, simulator, _log = self.make_workspace("defaults")
        with temp:
            args = self.parse_in_cwd(
                root,
                ["alpha", "beta", "--teams", str(teams), "--simulator", str(simulator)],
            )
            self.assertEqual(args.templates_dir, tournament.DEFAULT_TEMPLATES_DIR)
            self.assertEqual(args.templates_dir, "templates")

    def test_rejects_missing_templates_directory(self):
        temp, root, teams, _templates, simulator, _log = self.make_workspace("missing")
        with temp:
            with self.assertRaises(SystemExit) as caught:
                tournament.parse_args(
                    [
                        "alpha",
                        "beta",
                        "--teams",
                        str(teams),
                        "--templates",
                        str(root / "missing-templates"),
                        "--simulator",
                        str(simulator),
                    ]
                )
            self.assertEqual(caught.exception.code, 2)

    def test_forwards_templates_to_simulator(self):
        temp, _root, teams, templates, simulator, log = self.make_workspace("forward")
        with temp:
            args = self.parse_in_cwd(
                _root,
                [
                    "alpha",
                    "beta",
                    "--teams",
                    str(teams),
                    "--templates",
                    str(templates),
                    "--simulator",
                    str(simulator),
                ],
            )
            recording = _root / "match.jsonl"
            match = tournament.Match(round=1, home="alpha", away="beta")
            summary = tournament.play_match(args, match, 42, recording)
            self.assertEqual(summary.home_score, 1)
            self.assertEqual(summary.away_score, 0)
            argv = json.loads(log.read_text(encoding="utf-8"))
            index = argv.index("--templates")
            self.assertEqual(argv[index + 1], str(templates))

    def test_aborts_on_nonzero_simulator_exit(self):
        temp, root, teams, templates, simulator, _log = self.make_workspace("failure")
        with temp:
            simulator.write_text(
                "#!/usr/bin/env python3\n"
                "import sys\n"
                "sys.stderr.write('boom\\n')\n"
                "sys.exit(3)\n",
                encoding="utf-8",
            )
            simulator.chmod(simulator.stat().st_mode | stat.S_IEXEC)
            output = root / "out"
            exit_code = tournament.main(
                [
                    "alpha",
                    "beta",
                    "--teams",
                    str(teams),
                    "--templates",
                    str(templates),
                    "--simulator",
                    str(simulator),
                    "--output",
                    str(output),
                    "--name",
                    "run",
                ]
            )
            self.assertNotEqual(exit_code, 0)
            self.assertFalse((output / "run" / "results.txt").exists())

    def test_main_writes_four_reports_with_and_without_keep_recordings(self):
        for keep in (False, True):
            with self.subTest(keep_recordings=keep):
                temp, root, teams, templates, simulator, _log = self.make_workspace(
                    f"reports_{'keep' if keep else 'discard'}"
                )
                with temp:
                    write_reporting_simulator(simulator)
                    output = root / "out"
                    argv = [
                        "alpha",
                        "beta",
                        "--teams",
                        str(teams),
                        "--templates",
                        str(templates),
                        "--simulator",
                        str(simulator),
                        "--output",
                        str(output),
                        "--name",
                        "run",
                    ]
                    if keep:
                        argv.append("--keep-recordings")
                    exit_code = tournament.main(argv)
                    self.assertEqual(exit_code, 0)

                    run_dir = output / "run"
                    report_names = (
                        "results.txt",
                        "standings.txt",
                        "team_stats.txt",
                        "player_stats.txt",
                    )
                    for name in report_names:
                        path = run_dir / name
                        self.assertTrue(path.is_file(), name)
                        text = path.read_text(encoding="utf-8")
                        self.assertTrue(text.strip(), name)
                        self.assertNotIn("\t", text, name)
                        for line in text.splitlines():
                            self.assertEqual(line, line.rstrip(), name)

                    results_lines = (run_dir / "results.txt").read_text(
                        encoding="utf-8"
                    ).splitlines()
                    self.assertEqual(len(results_lines), 3)
                    if keep:
                        self.assertTrue(
                            all(
                                "matches/" in line
                                for line in results_lines[1:]
                            )
                        )
                        matches = list((run_dir / "matches").iterdir())
                        self.assertEqual(len(matches), 2)
                    else:
                        self.assertTrue(
                            all(
                                line.endswith(" -")
                                for line in results_lines[1:]
                            )
                        )
                        self.assertFalse((run_dir / "matches").exists())

                    team_stats_text = (run_dir / "team_stats.txt").read_text(
                        encoding="utf-8"
                    )
                    player_stats_text = (run_dir / "player_stats.txt").read_text(
                        encoding="utf-8"
                    )
                    team_titles = (
                        "Matches",
                        *(
                            metric.key
                            for metric in tournament.TEAM_TOTAL_METRICS
                        ),
                        *(
                            metric.key
                            for metric in tournament.TEAM_PERCENTAGE_METRICS
                        ),
                    )
                    for title in team_titles:
                        with self.subTest(title=title, keep_recordings=keep):
                            rows = report_section_rows(team_stats_text, title)
                            self.assertLessEqual(len(rows[0]), 4)
                    self.assertIn("Top 5", player_stats_text)
                    self.assertIn("Bottom 5", player_stats_text)
                    self.assertIn("Goalkeepers", player_stats_text)
                    top_touches = player_leaderboard_rows(
                        player_stats_text, "touches", "Top 5"
                    )
                    self.assertTrue(top_touches)
                    self.assertNotIn("name", top_touches[0])
                    goalkeepers = goalkeeper_report_rows(player_stats_text)
                    self.assertTrue(goalkeepers)
                    self.assertNotIn("name", goalkeepers[0])
                    self.assertNotIn("_keeper", player_stats_text)
                    self.assertNotIn("_striker", player_stats_text)
                    for team in ("alpha", "beta"):
                        self.assertIn(team, team_stats_text)
                        self.assertIn(team, player_stats_text)
                    self.assertNotIn("Display alpha", team_stats_text)
                    self.assertNotIn("Display alpha", player_stats_text)


class RecordingSummaryTests(unittest.TestCase):
    def test_read_match_summary_extracts_header_footer_and_maps_teams(self):
        with tempfile.TemporaryDirectory() as temp:
            path = Path(temp) / "match.jsonl"
            header = {
                "type": "header",
                "config": {
                    "players": [
                        player_entry("A", 9, "Home Nine"),
                        player_entry("B", 1, "Away Keeper"),
                        player_entry("A", 4, "Home Four"),
                        player_entry("B", 10, "Away Ten"),
                    ]
                },
            }
            footer = footer_payload(
                {
                    "score": 2,
                    "possession_time": 55.0,
                    "passes": 100,
                    "pass_accuracy_pct": 99.0,
                },
                {"score": 1, "possession_time": 45.0},
                elapsed_time=90.5,
                player_stats=(
                    {"goals": 2, "touches": 30},
                    {"saves": 4},
                    {},
                    {"touches": 12, "goals": 1},
                ),
            )
            write_recording(
                path,
                header,
                footer,
                events=(
                    {"type": "event", "timestamp": 0.1, "event": {}},
                    {"type": "event", "timestamp": 0.2, "event": {}},
                ),
            )

            summary = tournament.read_match_summary(path)

            self.assertEqual(summary.home_score, 2)
            self.assertEqual(summary.away_score, 1)
            self.assertAlmostEqual(summary.elapsed_time, 90.5)
            self.assertEqual(summary.home_team_stats["score"], 2.0)
            self.assertEqual(summary.home_team_stats["possession_time"], 55.0)
            self.assertEqual(summary.home_team_stats["passes"], 100.0)
            self.assertEqual(summary.home_team_stats["shots"], 0.0)
            self.assertEqual(summary.home_team_stats["saves"], 0.0)
            self.assertEqual(summary.away_team_stats["passes"], 0.0)
            self.assertEqual(summary.away_team_stats["possession_time"], 45.0)
            self.assertEqual(
                [player.number for player in summary.home_players], [9, 4]
            )
            self.assertEqual(
                [player.number for player in summary.away_players], [1, 10]
            )
            self.assertFalse(hasattr(summary.home_players[0], "name"))
            self.assertEqual(summary.home_players[0].stats["goals"], 2.0)
            self.assertEqual(summary.home_players[0].stats["touches"], 30.0)
            self.assertEqual(summary.home_players[0].stats["passes"], 0.0)
            self.assertEqual(summary.home_players[1].stats["touches"], 0.0)
            self.assertEqual(summary.away_players[0].stats["saves"], 4.0)
            self.assertEqual(summary.away_players[1].stats["touches"], 12.0)

    def test_read_match_summary_reads_only_first_and_last_non_empty_lines(self):
        with tempfile.TemporaryDirectory() as temp:
            path = Path(temp) / "match.jsonl"
            header = {
                "type": "header",
                "config": {"players": [player_entry("A", 1, "Keeper")]},
            }
            footer = footer_payload({"score": 1}, {"score": 0}, player_stats=({},))
            path.write_text(
                json.dumps(header)
                + "\n"
                + "not a json event line\n"
                + "\n"
                + json.dumps(footer)
                + "\n",
                encoding="utf-8",
            )

            summary = tournament.read_match_summary(path)

            self.assertEqual(summary.home_score, 1)
            self.assertEqual([player.number for player in summary.home_players], [1])

    def test_read_match_summary_handles_footer_only_recording(self):
        with tempfile.TemporaryDirectory() as temp:
            path = Path(temp) / "match.jsonl"
            footer = footer_payload({"score": 2}, {"score": 3}, elapsed_time=45.0)
            write_recording(path, None, footer)

            summary = tournament.read_match_summary(path)

            self.assertEqual(summary.home_score, 2)
            self.assertEqual(summary.away_score, 3)
            self.assertAlmostEqual(summary.elapsed_time, 45.0)
            self.assertEqual(summary.home_players, [])
            self.assertEqual(summary.away_players, [])

    def test_read_match_summary_handles_mismatched_player_stats_lengths(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            header = {
                "type": "header",
                "config": {
                    "players": [
                        player_entry("A", 1, "Home Keeper"),
                        player_entry("B", 2, "Away Two"),
                    ]
                },
            }

            shorter_path = root / "shorter.jsonl"
            write_recording(
                shorter_path,
                header,
                footer_payload({"score": 0}, {"score": 0}, player_stats=(({"saves": 2},))),
            )
            shorter = tournament.read_match_summary(shorter_path)
            self.assertEqual(shorter.home_players[0].stats["saves"], 2.0)
            self.assertEqual(shorter.away_players[0].stats["saves"], 0.0)

            longer_path = root / "longer.jsonl"
            longer_header = {
                "type": "header",
                "config": {"players": [player_entry("A", 1, "Home Keeper")]},
            }
            write_recording(
                longer_path,
                longer_header,
                footer_payload(
                    {"score": 0},
                    {"score": 0},
                    player_stats=(({"saves": 1}, {"saves": 9})),
                ),
            )
            longer = tournament.read_match_summary(longer_path)
            self.assertEqual(len(longer.home_players), 1)
            self.assertEqual(longer.home_players[0].stats["saves"], 1.0)
            self.assertEqual(longer.away_players, [])

    def test_read_match_summary_error_paths(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            header = json.dumps({"type": "header", "config": {"players": []}})
            footer = json.dumps(footer_payload({"score": 1}, {"score": 0}))
            cases = {
                "empty": "",
                "whitespace": "\n\n",
                "malformed_header": "{broken\n" + footer + "\n",
                "malformed_footer": header + "\n{broken\n",
                "missing_team_stats": header
                + "\n"
                + json.dumps({"elapsed_time": 1.0})
                + "\n",
                "missing_team_b": header
                + "\n"
                + json.dumps({"team_stats": {"A": {"values": {}}}})
                + "\n",
            }
            for name, content in cases.items():
                with self.subTest(name=name):
                    path = root / f"{name}.jsonl"
                    path.write_text(content, encoding="utf-8")
                    with self.assertRaises(tournament.TournamentError):
                        tournament.read_match_summary(path)


if __name__ == "__main__":
    unittest.main()
