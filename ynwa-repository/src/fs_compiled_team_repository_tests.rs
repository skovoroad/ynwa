use ynwa_core::repository::{PlayerSkills, PlayerStatic, PlayerTactical, TeamRepository};
use ynwa_fs_compiler::codegen::HandlerKind;
use ynwa_fs_compiler::registry::StdlibRegistry;
use ynwa_fs_compiler::sema::{AnalysisConfig, GridDimensions};
use ynwa_fs_compiler::team::PlayerSource;

use crate::fs_compiled_team_repository::FsCompiledTeamRepository;
use crate::fs_team_storage::{FsPlayerData, FsTeamData, FsTeamStorage};

fn config() -> AnalysisConfig {
    AnalysisConfig {
        registry: StdlibRegistry::builtin(),
        grid: GridDimensions {
            columns: 26,
            rows: 40,
        },
    }
}

fn player(number: u32, handler: &str) -> FsPlayerData {
    FsPlayerData {
        static_data: PlayerStatic {
            name: format!("Player {number}"),
            skills: PlayerSkills {
                reaction_rate: 50,
                speed_rate: 50,
                tackle_rate: 50,
                shot_power: 50,
                shot_accuracy: 50,
            },
        },
        tactical: PlayerTactical {
            number,
            play_positions: Default::default(),
            set_piece_positions: Default::default(),
        },
        handlers: PlayerSource::new(number, |_| handler.to_string()),
    }
}

fn valid_team() -> FsTeamData {
    FsTeamData {
        display_name: "Valid Team".to_string(),
        skill_budget: Some(500),
        preamble: "block main\ndecision: stop\nend block\n".to_string(),
        players: (1..=11).map(|number| player(number, "use main")).collect(),
    }
}

#[test]
fn compiles_a_valid_synthetic_team() {
    let tmp = tempfile::tempdir().unwrap();
    let storage = FsTeamStorage::new(tmp.path());
    storage.save_team("Valid Team", &valid_team()).unwrap();

    let repository = FsCompiledTeamRepository::new(storage, config());
    let record = repository.load_team("Valid Team").unwrap();

    assert_eq!(record.display_name, "Valid Team");
    assert!(
        record.preamble.contains("_fs_blk_main"),
        "preamble: {}",
        record.preamble
    );
    assert_eq!(record.players.len(), 11);

    for player in &record.players {
        for kind in HandlerKind::ALL {
            assert!(
                player
                    .script
                    .contains(&format!("function {}()", kind.as_str())),
                "missing handler {}() in player script",
                kind.as_str()
            );
        }
    }
}

#[test]
fn reports_formatted_diagnostics_for_uncompilable_drafts() {
    let tmp = tempfile::tempdir().unwrap();
    let storage = FsTeamStorage::new(tmp.path());

    let mut team = valid_team();
    team.players[2] = player(3, "decision: bogus_action");
    storage.save_team("Broken Team", &team).unwrap();

    let repository = FsCompiledTeamRepository::new(storage, config());
    let error = repository
        .load_team("Broken Team")
        .err()
        .expect("must fail");

    assert!(
        error.contains("player 3 / i_have_ball"),
        "error should name the failing handler: {error}"
    );
    assert!(
        error.contains("unknown action `bogus_action`"),
        "error should carry the diagnostic message: {error}"
    );
}

#[test]
fn all_workspace_teams_load_and_compile() {
    let teams_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .join("teams");
    let storage = FsTeamStorage::new(&teams_path);
    let repository = FsCompiledTeamRepository::new(storage, config());

    for team_id in ["arsenal", "bournemouth", "coventry", "derby"] {
        let record = repository
            .load_team(team_id)
            .unwrap_or_else(|error| panic!("{team_id}: {error}"));
        assert_eq!(record.players.len(), 11, "{team_id}");
    }
}

fn partial_team(numbers: &[u32], handler: &str) -> FsTeamData {
    FsTeamData {
        display_name: "Partial Team".to_string(),
        skill_budget: Some(500),
        preamble: String::new(),
        players: numbers
            .iter()
            .map(|&number| player(number, handler))
            .collect(),
    }
}

#[test]
fn partial_repository_compiles_partial_rosters_with_default_stop_handlers() {
    let tmp = tempfile::tempdir().unwrap();
    let storage = FsTeamStorage::new_partial(tmp.path());
    storage
        .save_team(
            "Partial Team",
            &partial_team(&[1, 3], "decision: stop because \"observed\""),
        )
        .unwrap();
    let handler_dir = tmp.path().join("Partial Team/players/01");
    for kind in [
        HandlerKind::IHaveBall,
        HandlerKind::TeamHasBall,
        HandlerKind::IHaveSetPiece,
    ] {
        std::fs::remove_file(handler_dir.join(format!("{}.fs", kind.as_str()))).unwrap();
    }

    let repository = FsCompiledTeamRepository::new(storage, config());
    let record = repository.load_team("Partial Team").unwrap();

    assert_eq!(record.players.len(), 2);
    let numbers: Vec<u32> = record
        .players
        .iter()
        .map(|player| player.tactical.number)
        .collect();
    assert_eq!(numbers, [1, 3]);
    for player in &record.players {
        for kind in HandlerKind::ALL {
            assert!(
                player
                    .script
                    .contains(&format!("function {}()", kind.as_str())),
                "missing handler {}() in player script",
                kind.as_str()
            );
        }
    }
    assert!(
        record.players[0]
            .script
            .contains("function i_have_ball()\n    return stop()"),
        "omitted handler must compile to stop()",
    );
}

#[test]
fn strict_repository_rejects_partial_team() {
    let tmp = tempfile::tempdir().unwrap();
    let partial = FsTeamStorage::new_partial(tmp.path());
    partial
        .save_team("Partial Team", &partial_team(&[1], "decision: stop"))
        .unwrap();

    let repository = FsCompiledTeamRepository::new(FsTeamStorage::new(tmp.path()), config());
    assert!(repository.load_team("Partial Team").is_err());
}

#[test]
fn partial_repository_reports_compile_errors() {
    let tmp = tempfile::tempdir().unwrap();
    let storage = FsTeamStorage::new_partial(tmp.path());
    storage
        .save_team(
            "Broken Partial",
            &partial_team(&[2], "decision: bogus_action"),
        )
        .unwrap();

    let repository = FsCompiledTeamRepository::new(storage, config());
    let error = repository
        .load_team("Broken Partial")
        .err()
        .expect("must fail");
    assert!(
        error.contains("player 2 / i_have_ball"),
        "error should name the failing handler: {error}"
    );
    assert!(
        error.contains("unknown action `bogus_action`"),
        "error should carry the diagnostic message: {error}"
    );
}
