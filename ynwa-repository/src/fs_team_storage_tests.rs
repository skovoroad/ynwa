use std::fs;

use ynwa_core::repository::{PlayerSkills, PlayerStatic, PlayerTactical};
use ynwa_fs_compiler::codegen::HandlerKind;
use ynwa_fs_compiler::team::PlayerSource;

use crate::fs_team_storage::{
    FsPlayerData, FsPlayerStaticUpdate, FsStorageError, FsTeamData, FsTeamEntry, FsTeamStorage,
};

fn static_data(
    name: &str,
    reaction_rate: u32,
    speed_rate: u32,
    tackle_rate: u32,
    shot_power: u32,
    shot_accuracy: u32,
) -> PlayerStatic {
    PlayerStatic {
        name: name.to_string(),
        skills: PlayerSkills {
            reaction_rate,
            speed_rate,
            tackle_rate,
            shot_power,
            shot_accuracy,
        },
    }
}

fn static_with_rate(field: usize, rate: u32) -> PlayerStatic {
    let mut data = static_data("Player", 50, 50, 50, 50, 50);
    match field {
        0 => data.skills.reaction_rate = rate,
        1 => data.skills.speed_rate = rate,
        2 => data.skills.tackle_rate = rate,
        3 => data.skills.shot_power = rate,
        4 => data.skills.shot_accuracy = rate,
        _ => unreachable!("five static rates"),
    }
    data
}

fn tactical(number: u32) -> PlayerTactical {
    PlayerTactical {
        number,
        play_positions: [
            ("basic".to_string(), "A1".to_string()),
            ("attack".to_string(), "A2".to_string()),
            ("defence".to_string(), "A3".to_string()),
        ]
        .into(),
        set_piece_positions: [("kick off own".to_string(), "A1".to_string())].into(),
    }
}

fn player(number: u32, handler: &str) -> FsPlayerData {
    FsPlayerData {
        static_data: static_data(&format!("Player {number}"), 50, 50, 50, 50, 50),
        tactical: tactical(number),
        handlers: PlayerSource::new(number, |_| handler.to_string()),
    }
}

fn team(display_name: &str, preamble: &str) -> FsTeamData {
    FsTeamData {
        display_name: display_name.to_string(),
        skill_budget: Some(500),
        preamble: preamble.to_string(),
        players: (1..=11)
            .map(|number| player(number, "decision: stop"))
            .collect(),
    }
}

fn assert_team_eq(actual: &FsTeamData, expected: &FsTeamData) {
    assert_eq!(actual.display_name, expected.display_name);
    assert_eq!(actual.skill_budget, expected.skill_budget);
    assert_eq!(actual.preamble, expected.preamble);
    for (index, (actual_player, expected_player)) in actual
        .players
        .iter()
        .zip(expected.players.iter())
        .enumerate()
    {
        let label = format!("player {}", index + 1);
        assert_eq!(
            actual_player.static_data.name, expected_player.static_data.name,
            "{label}: name"
        );
        assert_eq!(
            actual_player.static_data.skills.reaction_rate,
            expected_player.static_data.skills.reaction_rate,
            "{label}: reaction_rate"
        );
        assert_eq!(
            actual_player.static_data.skills.speed_rate,
            expected_player.static_data.skills.speed_rate,
            "{label}: speed_rate"
        );
        assert_eq!(
            actual_player.static_data.skills.tackle_rate,
            expected_player.static_data.skills.tackle_rate,
            "{label}: tackle_rate"
        );
        assert_eq!(
            actual_player.static_data.skills.shot_power,
            expected_player.static_data.skills.shot_power,
            "{label}: shot_power"
        );
        assert_eq!(
            actual_player.static_data.skills.shot_accuracy,
            expected_player.static_data.skills.shot_accuracy,
            "{label}: shot_accuracy"
        );
        assert_eq!(
            actual_player.tactical.number, expected_player.tactical.number,
            "{label}: number"
        );
        assert_eq!(
            actual_player.tactical.play_positions, expected_player.tactical.play_positions,
            "{label}: play_positions"
        );
        assert_eq!(
            actual_player.tactical.set_piece_positions,
            expected_player.tactical.set_piece_positions,
            "{label}: set_piece_positions"
        );
        assert_eq!(
            actual_player.handlers, expected_player.handlers,
            "{label}: handlers"
        );
    }
}

#[test]
fn list_teams_sorts_by_id_and_reads_display_name() {
    let tmp = tempfile::tempdir().unwrap();
    let storage = FsTeamStorage::new(tmp.path());

    storage.save_team("zeta", &team("Zeta United", "")).unwrap();
    storage
        .save_team("alpha", &team("Alpha Rovers", ""))
        .unwrap();

    let entries = storage.list_teams().unwrap();
    assert_eq!(
        entries,
        vec![
            FsTeamEntry {
                id: "alpha".to_string(),
                display_name: "Alpha Rovers".to_string(),
            },
            FsTeamEntry {
                id: "zeta".to_string(),
                display_name: "Zeta United".to_string(),
            },
        ]
    );
}

#[test]
fn list_teams_defaults_display_name_to_team_id() {
    let tmp = tempfile::tempdir().unwrap();
    fs::create_dir_all(tmp.path().join("no_meta")).unwrap();
    let storage = FsTeamStorage::new(tmp.path());

    let entries = storage.list_teams().unwrap();
    assert_eq!(
        entries,
        vec![FsTeamEntry {
            id: "no_meta".to_string(),
            display_name: "no_meta".to_string(),
        }]
    );
}

#[test]
fn save_load_round_trip_including_uncompilable_draft() {
    let tmp = tempfile::tempdir().unwrap();
    let storage = FsTeamStorage::new(tmp.path());

    let draft = FsTeamData {
        display_name: "Draft Team".to_string(),
        skill_budget: Some(500),
        preamble: "this is not valid footballscript !!!".to_string(),
        players: (1..=11)
            .map(|number| player(number, "also not valid footballscript"))
            .collect(),
    };

    storage.save_team("Draft Team", &draft).unwrap();
    let loaded = storage.load_team("Draft Team").unwrap();
    assert_team_eq(&loaded, &draft);
}

#[test]
fn save_load_round_trips_empty_player_name() {
    let tmp = tempfile::tempdir().unwrap();
    let storage = FsTeamStorage::new(tmp.path());
    let mut data = team("Team", "");
    data.players[0].static_data.name = String::new();

    storage.save_team("t", &data).unwrap();
    let loaded = storage.load_team("t").unwrap();

    assert_team_eq(&loaded, &data);
    assert!(loaded.players[0].static_data.name.is_empty());
}

#[test]
fn save_team_rejects_rates_outside_10_to_100() {
    for field in 0..5 {
        for rate in [0, 9, 101] {
            let tmp = tempfile::tempdir().unwrap();
            let storage = FsTeamStorage::new(tmp.path());
            let mut data = team("Team", "");
            data.players[0].static_data = static_with_rate(field, rate);

            assert!(
                storage.save_team("t", &data).is_err(),
                "field {field} rate {rate} must be rejected"
            );
        }
    }
}

#[test]
fn save_team_accepts_boundary_rates() {
    let tmp = tempfile::tempdir().unwrap();
    let storage = FsTeamStorage::new(tmp.path());

    for field in 0..5 {
        let mut data = team("Team", "");
        data.players[0].static_data = static_with_rate(field, 10);
        storage.save_team("low", &data).unwrap();

        let mut data = team("Team", "");
        data.players[0].static_data = static_with_rate(field, 100);
        storage.save_team("high", &data).unwrap();
    }
}

#[test]
fn save_team_rejects_invalid_team_id() {
    for team_id in [
        "../x",
        "..",
        ".",
        "",
        " ",
        "a/b",
        "a\\b",
        "Arsenal!",
        "Команда",
    ] {
        let tmp = tempfile::tempdir().unwrap();
        let storage = FsTeamStorage::new(tmp.path());
        let data = team("Team", "");

        assert!(
            storage.save_team(team_id, &data).is_err(),
            "team_id {team_id:?} must be rejected"
        );
    }
}

#[test]
fn team_ids_with_allowed_characters_round_trip() {
    for team_id in [
        "Arsenal",
        "Team 2",
        "ABC 123",
        "Arsenal 2024",
        "team_1",
        "team-2",
        "Team_A-2 2024",
    ] {
        let tmp = tempfile::tempdir().unwrap();
        let storage = FsTeamStorage::new(tmp.path());
        let data = team("Team", "");

        storage.save_team(team_id, &data).unwrap();
        let loaded = storage.load_team(team_id).unwrap();

        assert_eq!(
            loaded.display_name, data.display_name,
            "team_id {team_id:?}"
        );
    }
}

#[test]
fn save_team_rejects_player_number_out_of_1_to_11() {
    for number in [0, 12] {
        let tmp = tempfile::tempdir().unwrap();
        let storage = FsTeamStorage::new(tmp.path());
        let mut data = team("Team", "");
        data.players[0].tactical.number = number;

        assert!(
            storage.save_team("t", &data).is_err(),
            "number {number} must be rejected"
        );
    }
}

#[test]
fn load_team_requires_preamble_fs() {
    let tmp = tempfile::tempdir().unwrap();
    let storage = FsTeamStorage::new(tmp.path());
    storage.save_team("t", &team("Team", "")).unwrap();
    fs::remove_file(tmp.path().join("t/preamble.fs")).unwrap();

    let error = storage.load_team("t").err().expect("must fail");
    assert!(
        error.contains("preamble.fs"),
        "error should name preamble.fs: {error}"
    );
}

#[test]
fn load_team_requires_every_handler_file() {
    for kind in HandlerKind::ALL {
        let tmp = tempfile::tempdir().unwrap();
        let storage = FsTeamStorage::new(tmp.path());
        storage.save_team("t", &team("Team", "")).unwrap();
        fs::remove_file(
            tmp.path()
                .join(format!("t/players/01/{}.fs", kind.as_str())),
        )
        .unwrap();

        let error = storage.load_team("t").err().expect("must fail");
        assert!(
            error.contains(&format!("{}.fs", kind.as_str())),
            "error should name {}.fs: {error}",
            kind.as_str()
        );
    }
}

#[test]
fn load_team_requires_eleven_players() {
    let tmp = tempfile::tempdir().unwrap();
    let storage = FsTeamStorage::new(tmp.path());
    storage.save_team("t", &team("Team", "")).unwrap();
    fs::remove_dir_all(tmp.path().join("t/players/05")).unwrap();

    let error = storage.load_team("t").err().expect("must fail");
    assert!(
        error.contains("players/05"),
        "error should name the missing player directory: {error}"
    );
}

#[test]
fn load_team_rejects_player_number_mismatch() {
    let tmp = tempfile::tempdir().unwrap();
    let storage = FsTeamStorage::new(tmp.path());
    storage.save_team("t", &team("Team", "")).unwrap();
    fs::write(tmp.path().join("t/players/03/tactical.toml"), "number = 1").unwrap();

    let error = storage.load_team("t").err().expect("must fail");
    assert!(error.contains("number"), "unexpected error: {error}");
}

fn partial_team(display_name: &str, numbers: &[u32], handler: &str) -> FsTeamData {
    FsTeamData {
        display_name: display_name.to_string(),
        skill_budget: Some(500),
        preamble: String::new(),
        players: numbers
            .iter()
            .map(|&number| player(number, handler))
            .collect(),
    }
}

fn write_minimal_player_dir(team_dir: &std::path::Path, dir_name: &str, number: u32) {
    let player_dir = team_dir.join("players").join(dir_name);
    fs::create_dir_all(&player_dir).unwrap();
    fs::write(
        player_dir.join("static.toml"),
        "name = \"Player\"\nreaction_rate = 50\nspeed_rate = 50\ntackle_rate = 50\nshot_power = 50\nshot_accuracy = 50",
    )
    .unwrap();
    fs::write(
        player_dir.join("tactical.toml"),
        format!("number = {number}"),
    )
    .unwrap();
}

#[test]
fn partial_fixture_uses_same_team_id_rule_as_strict() {
    let tmp = tempfile::tempdir().unwrap();
    let storage = FsTeamStorage::new_partial(tmp.path());
    let data = partial_team("Team A", &[1], "decision: stop");

    for team_id in ["team_a", "team-2", "Team A"] {
        storage.save_team(team_id, &data).unwrap();
        assert!(
            storage.load_team(team_id).is_ok(),
            "team_id {team_id:?} must be accepted"
        );
    }

    for team_id in [
        "",
        " ",
        ".",
        "..",
        "../other",
        "a/b",
        "a\\b",
        "Arsenal!",
        "Команда",
    ] {
        assert!(
            storage.save_team(team_id, &data).is_err(),
            "team_id {team_id:?} must be rejected"
        );
        assert!(
            storage.load_team(team_id).is_err(),
            "team_id {team_id:?} must be rejected"
        );
    }
}

#[test]
fn partial_load_applies_defaults_for_missing_handlers_and_preamble() {
    let tmp = tempfile::tempdir().unwrap();
    let storage = FsTeamStorage::new_partial(tmp.path());
    storage
        .save_team("t", &partial_team("Partial", &[1, 2], "decision: stop"))
        .unwrap();
    fs::remove_file(tmp.path().join("t/preamble.fs")).unwrap();
    for kind in HandlerKind::ALL {
        fs::remove_file(
            tmp.path()
                .join(format!("t/players/01/{}.fs", kind.as_str())),
        )
        .unwrap();
    }

    let loaded = storage.load_team("t").unwrap();
    assert_eq!(loaded.preamble, "");
    assert_eq!(loaded.players.len(), 2);
    assert_eq!(loaded.players[0].tactical.number, 1);
    for kind in HandlerKind::ALL {
        assert_eq!(
            loaded.players[0].handlers.handler(kind),
            "decision: stop\n",
            "handler {} must default to decision: stop",
            kind.as_str()
        );
    }
}

#[test]
fn partial_load_supports_one_to_four_players_and_non_contiguous_numbers() {
    for numbers in [vec![1], vec![1, 2], vec![1, 2, 3, 4], vec![1, 3, 7, 11]] {
        let tmp = tempfile::tempdir().unwrap();
        let storage = FsTeamStorage::new_partial(tmp.path());
        let mut data = partial_team("Partial", &numbers, "decision: stop");
        let first = numbers[0];
        data.players[0].handlers = PlayerSource::new(first, |kind| {
            if kind == HandlerKind::IHaveBall {
                "decision: stop because \"custom\"".to_string()
            } else {
                "decision: stop".to_string()
            }
        });
        storage.save_team("t", &data).unwrap();

        let loaded = storage.load_team("t").unwrap();
        let loaded_numbers: Vec<u32> = loaded
            .players
            .iter()
            .map(|player| player.tactical.number)
            .collect();
        assert_eq!(loaded_numbers, numbers);
        assert_eq!(
            loaded.players[0].handlers.handler(HandlerKind::IHaveBall),
            "decision: stop because \"custom\""
        );
    }
}

#[test]
fn partial_load_rejects_empty_roster() {
    let tmp = tempfile::tempdir().unwrap();
    let storage = FsTeamStorage::new_partial(tmp.path());

    fs::create_dir_all(tmp.path().join("t")).unwrap();
    assert!(
        storage.load_team("t").is_err(),
        "missing players directory must fail"
    );

    fs::create_dir_all(tmp.path().join("t/players")).unwrap();
    assert!(
        storage.load_team("t").is_err(),
        "empty players directory must fail"
    );
}

#[test]
fn partial_load_rejects_duplicate_player_numbers() {
    let tmp = tempfile::tempdir().unwrap();
    let team_dir = tmp.path().join("t");
    write_minimal_player_dir(&team_dir, "01", 1);
    write_minimal_player_dir(&team_dir, "1", 1);
    let storage = FsTeamStorage::new_partial(tmp.path());

    let error = storage.load_team("t").err().expect("must fail");
    assert!(
        error.contains("duplicate") || error.contains("Duplicate"),
        "unexpected error: {error}"
    );
}

#[test]
fn partial_load_rejects_invalid_static_and_tactical_toml() {
    let tmp = tempfile::tempdir().unwrap();
    let storage = FsTeamStorage::new_partial(tmp.path());
    storage
        .save_team("t", &partial_team("Partial", &[1], "decision: stop"))
        .unwrap();

    let static_path = tmp.path().join("t/players/01/static.toml");
    let original_static = fs::read_to_string(&static_path).unwrap();
    fs::write(
        &static_path,
        original_static.replace("reaction_rate = 50", "reaction_rate = 9"),
    )
    .unwrap();
    assert!(storage.load_team("t").is_err());
    fs::write(&static_path, &original_static).unwrap();

    fs::write(&static_path, "not valid toml ][").unwrap();
    assert!(storage.load_team("t").is_err());
    fs::write(&static_path, &original_static).unwrap();

    let tactical_path = tmp.path().join("t/players/01/tactical.toml");
    fs::remove_file(&tactical_path).unwrap();
    assert!(storage.load_team("t").is_err());
}

#[test]
fn partial_save_rejects_empty_or_out_of_range_or_duplicate_numbers() {
    for numbers in [vec![], vec![0], vec![12], vec![1, 1]] {
        let tmp = tempfile::tempdir().unwrap();
        let storage = FsTeamStorage::new_partial(tmp.path());
        let data = partial_team("Partial", &numbers, "decision: stop");
        assert!(
            storage.save_team("t", &data).is_err(),
            "numbers {numbers:?} must be rejected"
        );
    }
}

#[test]
fn strict_load_rejects_partial_rosters() {
    let tmp = tempfile::tempdir().unwrap();
    let partial = FsTeamStorage::new_partial(tmp.path());
    partial
        .save_team("t", &partial_team("Partial", &[1], "decision: stop"))
        .unwrap();

    let strict = FsTeamStorage::new(tmp.path());
    let error = strict.load_team("t").err().expect("must fail");
    assert!(
        error.contains("players/02") || error.contains("11"),
        "unexpected error: {error}"
    );
}

#[test]
fn load_team_rejects_invalid_team_id() {
    for team_id in [
        "",
        " ",
        ".",
        "..",
        "../other",
        "a/b",
        "a\\b",
        "Arsenal!",
        "Команда",
    ] {
        let tmp = tempfile::tempdir().unwrap();
        let storage = FsTeamStorage::new(tmp.path());

        let error = storage.load_team(team_id).err().expect("must fail");
        assert!(
            error.contains("invalid team_id"),
            "team_id {team_id:?} must be rejected as invalid, got: {error}"
        );
    }
}

#[test]
fn load_team_reports_nonexistent_team() {
    let tmp = tempfile::tempdir().unwrap();

    assert!(FsTeamStorage::new(tmp.path()).load_team("missing").is_err());
    assert!(FsTeamStorage::new_partial(tmp.path())
        .load_team("missing")
        .is_err());
}

#[test]
fn strict_load_errors_on_missing_players_dir() {
    let tmp = tempfile::tempdir().unwrap();
    let team_dir = tmp.path().join("t");
    fs::create_dir_all(&team_dir).unwrap();
    fs::write(team_dir.join("preamble.fs"), "").unwrap();

    assert!(FsTeamStorage::new(tmp.path()).load_team("t").is_err());
}

#[test]
fn load_team_returns_players_sorted_by_number_and_defaults_display_name() {
    let tmp = tempfile::tempdir().unwrap();
    let team_dir = tmp.path().join("Custom Id");
    for dir_name in ["03", "01", "02"] {
        let number: u32 = dir_name.parse().unwrap();
        write_minimal_player_dir(&team_dir, dir_name, number);
    }
    let storage = FsTeamStorage::new_partial(tmp.path());

    let loaded = storage.load_team("Custom Id").unwrap();
    assert_eq!(loaded.display_name, "Custom Id");
    let numbers: Vec<u32> = loaded
        .players
        .iter()
        .map(|player| player.tactical.number)
        .collect();
    assert_eq!(numbers, [1, 2, 3]);
    assert!(loaded.players[0].tactical.play_positions.is_empty());
    assert!(loaded.players[0].tactical.set_piece_positions.is_empty());
}

#[test]
fn load_team_parses_multiple_set_piece_positions() {
    let tmp = tempfile::tempdir().unwrap();
    let team_dir = tmp.path().join("t");
    write_minimal_player_dir(&team_dir, "01", 1);
    fs::write(
        team_dir.join("players/01/tactical.toml"),
        "number = 1\n\n[set_piece_positions]\n\"goal kick own\" = \"B2\"\n\"goal kick opp\" = \"C3\"\n\"corner own left\" = \"D4\"\n",
    )
    .unwrap();

    let storage = FsTeamStorage::new_partial(tmp.path());
    let loaded = storage.load_team("t").unwrap();

    let positions = &loaded.players[0].tactical.set_piece_positions;
    assert_eq!(
        positions.get("goal kick own").map(String::as_str),
        Some("B2")
    );
    assert_eq!(
        positions.get("goal kick opp").map(String::as_str),
        Some("C3")
    );
    assert_eq!(
        positions.get("corner own left").map(String::as_str),
        Some("D4")
    );
    assert!(!positions.contains_key("corner own right"));
}

#[test]
fn skill_budget_round_trips_numeric_and_unlimited_values_in_meta_toml() {
    let cases = [
        (Some(300u32), "skill_budget = 300"),
        (Some(500u32), "skill_budget = 500"),
        (None, "skill_budget = \"unlimited\""),
    ];

    for (budget, expected_line) in cases {
        let tmp = tempfile::tempdir().unwrap();
        let storage = FsTeamStorage::new(tmp.path());
        let mut data = team("Team", "");
        data.skill_budget = budget;

        storage.save_team("t", &data).unwrap();

        let meta = fs::read_to_string(tmp.path().join("t/meta.toml")).unwrap();
        assert!(
            meta.lines().any(|line| line.trim() == expected_line),
            "meta.toml must contain {expected_line:?}, got:\n{meta}"
        );
        let loaded = storage.load_team("t").unwrap();
        assert_eq!(loaded.skill_budget, budget);
        assert_team_eq(&loaded, &data);
    }
}

#[test]
fn load_team_rejects_missing_or_invalid_skill_budget_in_meta_toml() {
    let invalid_meta_files = [
        "display_name = \"Team\"\n",
        "display_name = \"Team\"\nskill_budget = \"unlimited!\"\n",
        "display_name = \"Team\"\nskill_budget = \"500\"\n",
        "display_name = \"Team\"\nskill_budget = -1\n",
        "display_name = \"Team\"\nskill_budget = true\n",
        "display_name = \"Team\"\nskill_budget = [500]\n",
    ];

    for meta in invalid_meta_files {
        let tmp = tempfile::tempdir().unwrap();
        let storage = FsTeamStorage::new(tmp.path());
        storage.save_team("t", &team("Team", "")).unwrap();
        fs::write(tmp.path().join("t/meta.toml"), meta).unwrap();

        let error = storage.load_team("t").err().expect("must reject meta.toml");
        assert!(
            error.contains("meta.toml"),
            "error should name meta.toml for {meta:?}: {error}"
        );
    }
}

#[test]
fn save_team_skills_updates_only_static_attributes_and_preserves_other_files() {
    let tmp = tempfile::tempdir().unwrap();
    let storage = FsTeamStorage::new(tmp.path());
    let mut data = team("Team Name", "let preamble = 1");
    data.skill_budget = Some(750);
    data.players[0].static_data = static_data("Goalkeeper", 90, 50, 50, 50, 50);
    data.players[8].static_data = static_data("Striker", 50, 70, 40, 80, 60);
    storage.save_team("t", &data).unwrap();

    let untouched_paths = [
        "t/meta.toml",
        "t/preamble.fs",
        "t/players/02/static.toml",
        "t/players/01/tactical.toml",
        "t/players/01/i_have_ball.fs",
        "t/players/01/opponent_has_set_piece.fs",
        "t/players/09/tactical.toml",
    ];
    let before: Vec<(String, Vec<u8>)> = untouched_paths
        .iter()
        .map(|path| (path.to_string(), fs::read(tmp.path().join(path)).unwrap()))
        .collect();

    let updates = [
        FsPlayerStaticUpdate {
            number: 1,
            skills: PlayerSkills {
                reaction_rate: 70,
                speed_rate: 60,
                tackle_rate: 50,
                shot_power: 40,
                shot_accuracy: 30,
            },
        },
        FsPlayerStaticUpdate {
            number: 9,
            skills: PlayerSkills {
                reaction_rate: 80,
                speed_rate: 90,
                tackle_rate: 60,
                shot_power: 100,
                shot_accuracy: 70,
            },
        },
    ];
    storage.save_team_skills("t", &updates).unwrap();

    for (path, expected) in &before {
        assert_eq!(
            &fs::read(tmp.path().join(path)).unwrap(),
            expected,
            "{path} must stay untouched"
        );
    }

    let loaded = storage.load_team("t").unwrap();
    assert_eq!(loaded.skill_budget, Some(750));
    assert_eq!(loaded.display_name, "Team Name");
    assert_eq!(loaded.preamble, "let preamble = 1");
    assert_eq!(loaded.players[0].static_data.name, "Goalkeeper");
    assert_eq!(loaded.players[0].static_data.skills.reaction_rate, 70);
    assert_eq!(loaded.players[0].static_data.skills.speed_rate, 60);
    assert_eq!(loaded.players[0].static_data.skills.tackle_rate, 50);
    assert_eq!(loaded.players[0].static_data.skills.shot_power, 40);
    assert_eq!(loaded.players[0].static_data.skills.shot_accuracy, 30);
    assert_eq!(loaded.players[8].static_data.name, "Striker");
    assert_eq!(loaded.players[8].static_data.skills.reaction_rate, 80);
    assert_eq!(loaded.players[8].static_data.skills.speed_rate, 90);
    assert_eq!(loaded.players[8].static_data.skills.tackle_rate, 60);
    assert_eq!(loaded.players[8].static_data.skills.shot_power, 100);
    assert_eq!(loaded.players[8].static_data.skills.shot_accuracy, 70);
    assert_eq!(loaded.players[1].static_data.skills.reaction_rate, 50);
}

#[test]
fn save_team_skills_rejects_invalid_inputs() {
    let tmp = tempfile::tempdir().unwrap();
    let storage = FsTeamStorage::new(tmp.path());
    storage.save_team("t", &team("Team", "")).unwrap();

    let valid_update = FsPlayerStaticUpdate {
        number: 1,
        skills: PlayerSkills {
            reaction_rate: 50,
            speed_rate: 50,
            tackle_rate: 50,
            shot_power: 50,
            shot_accuracy: 50,
        },
    };

    assert!(storage
        .save_team_skills("../escape", std::slice::from_ref(&valid_update))
        .is_err());
    for number in [0u32, 12] {
        let update = FsPlayerStaticUpdate {
            number,
            ..valid_update.clone()
        };
        assert!(
            storage.save_team_skills("t", &[update]).is_err(),
            "number {number} must be rejected"
        );
    }
    let duplicate = [
        FsPlayerStaticUpdate {
            number: 1,
            skills: PlayerSkills {
                reaction_rate: 60,
                ..valid_update.skills
            },
        },
        FsPlayerStaticUpdate {
            number: 1,
            skills: PlayerSkills {
                reaction_rate: 70,
                ..valid_update.skills
            },
        },
    ];
    assert!(storage.save_team_skills("t", &duplicate).is_err());
    for rate in [0u32, 9, 101, 55] {
        let update = FsPlayerStaticUpdate {
            number: 1,
            skills: PlayerSkills {
                reaction_rate: rate,
                ..valid_update.skills
            },
        };
        assert!(
            storage.save_team_skills("t", &[update]).is_err(),
            "rate {rate} must be rejected"
        );
    }
    let missing = FsPlayerStaticUpdate {
        number: 11,
        ..valid_update.clone()
    };
    assert!(storage.save_team_skills("missing", &[missing]).is_err());
}

#[test]
fn built_in_teams_load_with_valid_budgets_and_discrete_step_10_skills() {
    let teams_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../teams");
    let storage = FsTeamStorage::new(&teams_dir);

    let entries = storage.list_teams().unwrap();
    assert_eq!(
        entries.len(),
        8,
        "expected 8 built-in teams, got: {:?}",
        entries
            .iter()
            .map(|entry| entry.id.as_str())
            .collect::<Vec<_>>()
    );
    for entry in entries {
        let team = storage
            .load_team(&entry.id)
            .unwrap_or_else(|error| panic!("{}: {error}", entry.id));
        assert_eq!(
            team.skill_budget,
            Some(500),
            "{}: built-in team must have skill_budget = 500",
            entry.id
        );
        assert_eq!(team.players.len(), 11, "{}", entry.id);
        for player in &team.players {
            let number = player.tactical.number;
            for (label, rate) in [
                ("reaction_rate", player.static_data.skills.reaction_rate),
                ("speed_rate", player.static_data.skills.speed_rate),
                ("tackle_rate", player.static_data.skills.tackle_rate),
                ("shot_power", player.static_data.skills.shot_power),
                ("shot_accuracy", player.static_data.skills.shot_accuracy),
            ] {
                assert!(
                    (10..=100).contains(&rate) && rate % 10 == 0,
                    "{}: player {number} {label} = {rate} must be a discrete multiple of 10",
                    entry.id
                );
            }
        }
    }
}

#[test]
fn save_team_rejects_skill_budget_change_on_existing_team() {
    let cases = [
        (Some(500u32), Some(300u32)),
        (Some(500), None),
        (None, Some(500)),
    ];

    for (persisted, attempted) in cases {
        let tmp = tempfile::tempdir().unwrap();
        let storage = FsTeamStorage::new(tmp.path());
        let mut original = team("Team", "");
        original.skill_budget = persisted;
        storage.save_team("t", &original).unwrap();
        let meta_before = fs::read(tmp.path().join("t/meta.toml")).unwrap();

        let mut changed = original;
        changed.skill_budget = attempted;
        let error = storage.save_team("t", &changed).unwrap_err();

        assert!(
            matches!(error, FsStorageError::InvalidInput(_)),
            "persisted {persisted:?} -> attempted {attempted:?}: expected InvalidInput, got {error:?}"
        );
        assert_eq!(
            fs::read(tmp.path().join("t/meta.toml")).unwrap(),
            meta_before,
            "persisted {persisted:?} -> attempted {attempted:?}: meta.toml must not change"
        );
    }
}

#[test]
fn save_team_reports_corrupted_meta_toml_as_storage_error() {
    let tmp = tempfile::tempdir().unwrap();
    let storage = FsTeamStorage::new(tmp.path());
    storage.save_team("t", &team("Team", "")).unwrap();
    fs::write(tmp.path().join("t/meta.toml"), "not valid toml ][").unwrap();

    let error = storage.save_team("t", &team("Team", "")).unwrap_err();
    assert!(
        matches!(error, FsStorageError::Storage(_)),
        "expected Storage error, got {error:?}"
    );
}
