use std::fs;

use ynwa_core::repository::{PlayerStatic, PlayerTactical};
use ynwa_fs_compiler::codegen::HandlerKind;
use ynwa_fs_compiler::team::PlayerSource;

use crate::fs_team_storage::{FsPlayerData, FsTeamData, FsTeamEntry, FsTeamStorage};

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
        reaction_rate,
        speed_rate,
        tackle_rate,
        shot_power,
        shot_accuracy,
    }
}

fn static_with_rate(field: usize, rate: u32) -> PlayerStatic {
    let mut data = static_data("Player", 50, 50, 50, 50, 50);
    match field {
        0 => data.reaction_rate = rate,
        1 => data.speed_rate = rate,
        2 => data.tackle_rate = rate,
        3 => data.shot_power = rate,
        4 => data.shot_accuracy = rate,
        _ => unreachable!("five static rates"),
    }
    data
}

fn tactical(number: u32) -> PlayerTactical {
    PlayerTactical {
        number,
        play_positions: [("attack".to_string(), "A1".to_string())].into(),
        set_piece_positions: [("kick off own".to_string(), "A1".to_string())].into(),
    }
}

fn player(number: u32, handler: &str) -> FsPlayerData {
    FsPlayerData {
        static_data: static_data(&format!("Player {number}"), 50, 50, 50, 50, 50),
        tactical: tactical(number),
        handlers: PlayerSource::new(|_| handler.to_string()),
    }
}

fn team(display_name: &str, preamble: &str) -> FsTeamData {
    FsTeamData {
        display_name: display_name.to_string(),
        preamble: preamble.to_string(),
        players: std::array::from_fn(|index| player(index as u32 + 1, "decision: stop")),
    }
}

fn assert_team_eq(actual: &FsTeamData, expected: &FsTeamData) {
    assert_eq!(actual.display_name, expected.display_name);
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
            actual_player.static_data.reaction_rate, expected_player.static_data.reaction_rate,
            "{label}: reaction_rate"
        );
        assert_eq!(
            actual_player.static_data.speed_rate, expected_player.static_data.speed_rate,
            "{label}: speed_rate"
        );
        assert_eq!(
            actual_player.static_data.tackle_rate, expected_player.static_data.tackle_rate,
            "{label}: tackle_rate"
        );
        assert_eq!(
            actual_player.static_data.shot_power, expected_player.static_data.shot_power,
            "{label}: shot_power"
        );
        assert_eq!(
            actual_player.static_data.shot_accuracy, expected_player.static_data.shot_accuracy,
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
        preamble: "this is not valid footballscript !!!".to_string(),
        players: std::array::from_fn(|index| {
            player(index as u32 + 1, "also not valid footballscript")
        }),
    };

    storage.save_team("draft_team", &draft).unwrap();
    let loaded = storage.load_team("draft_team").unwrap();
    assert_team_eq(&loaded, &draft);
}

#[test]
fn save_team_rejects_empty_player_name() {
    let tmp = tempfile::tempdir().unwrap();
    let storage = FsTeamStorage::new(tmp.path());
    let mut data = team("Team", "");
    data.players[0].static_data.name = String::new();

    assert!(storage.save_team("t", &data).is_err());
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
    for team_id in ["../x", "..", ".", "", "a/b", "a\\b"] {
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
