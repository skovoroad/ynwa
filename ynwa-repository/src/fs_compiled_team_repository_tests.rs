use ynwa_core::repository::{PlayerStatic, PlayerTactical, TeamRepository};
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
            reaction_rate: 50,
            speed_rate: 50,
            tackle_rate: 50,
            shot_power: 50,
            shot_accuracy: 50,
        },
        tactical: PlayerTactical {
            number,
            play_positions: Default::default(),
            set_piece_positions: Default::default(),
        },
        handlers: PlayerSource::new(|_| handler.to_string()),
    }
}

fn valid_team() -> FsTeamData {
    FsTeamData {
        display_name: "Valid Team".to_string(),
        preamble: "block main\ndecision: stop\nend block\n".to_string(),
        players: std::array::from_fn(|index| player(index as u32 + 1, "use main")),
    }
}

#[test]
fn compiles_a_valid_synthetic_team() {
    let tmp = tempfile::tempdir().unwrap();
    let storage = FsTeamStorage::new(tmp.path());
    storage.save_team("valid_team", &valid_team()).unwrap();

    let repository = FsCompiledTeamRepository::new(storage, config());
    let record = repository.load_team("valid_team").unwrap();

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
    storage.save_team("broken_team", &team).unwrap();

    let repository = FsCompiledTeamRepository::new(storage, config());
    let error = repository
        .load_team("broken_team")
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
