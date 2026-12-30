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
            score = tournament.play_match(args, match, 42, recording)
            self.assertEqual(score, (1, 0))
            argv = json.loads(log.read_text(encoding="utf-8"))
            index = argv.index("--templates")
            self.assertEqual(argv[index + 1], str(templates))


if __name__ == "__main__":
    unittest.main()
