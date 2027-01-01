//! Tests for [`FootballWorldBuilder`](crate::FootballWorldBuilder): strict build error policy.

use crate::test_utils::deterministic_rng;
use crate::FootballWorldBuilder;
use std::cell::RefCell;
use std::rc::Rc;
use uom::si::length::meter;
use ynwa_core::game::{Game, GameStage};
use ynwa_core::repository::{TeamRecord, TeamRepository};
use ynwa_core::system::System;
use ynwa_core::team::Team;
use ynwa_repository::{FsCompiledTeamRepository, FsTeamStorage, TaskTemplateStorage};

/// Serves the real `arsenal` data for any requested id, deriving a display name from that id and
/// recording every request so tests can assert which identifiers were loaded.
struct RecordingRepository<'a> {
    inner: &'a FsCompiledTeamRepository,
    requested: RefCell<Vec<String>>,
    strip_set_piece_positions: bool,
}

impl TeamRepository for RecordingRepository<'_> {
    fn load_team(&self, team_id: &str) -> Result<TeamRecord, String> {
        self.requested.borrow_mut().push(team_id.to_string());
        let mut record = self.inner.load_team("arsenal")?;
        record.display_name = format!("Display {}", team_id);
        if self.strip_set_piece_positions {
            for player in &mut record.players {
                player.tactical.set_piece_positions.clear();
            }
        }
        Ok(record)
    }
}

fn recording_repository(
    inner: &FsCompiledTeamRepository,
    strip_set_piece_positions: bool,
) -> RecordingRepository<'_> {
    RecordingRepository {
        inner,
        requested: RefCell::new(Vec::new()),
        strip_set_piece_positions,
    }
}

/// Fixture repository committed with the project. Fails loudly when absent so the tests can never
/// silently pass without exercising the builder.
fn real_repository() -> FsCompiledTeamRepository {
    let teams_path = std::path::Path::new("../teams");
    assert!(
        teams_path.exists(),
        "fixture repository not found at {}",
        teams_path.display()
    );
    let config = ynwa_repository::analysis_config(crate::DEFAULT_GRID_DIMENSIONS);
    FsCompiledTeamRepository::new(
        FsTeamStorage::new(teams_path),
        TaskTemplateStorage::new("../templates"),
        config,
    )
}

fn preambles_path() -> &'static std::path::Path {
    std::path::Path::new("../ynwa-scripts/preambles")
}

/// Canonical roster ids of the workspace `teams/` folder.
const REAL_TEAM_A: &str = "arsenal";
const REAL_TEAM_B: &str = "bournemouth";

fn builder<'a>(
    repo: &'a dyn TeamRepository,
    preambles: &'a std::path::Path,
) -> FootballWorldBuilder<'a> {
    FootballWorldBuilder::new(repo, preambles).with_teams(REAL_TEAM_A, REAL_TEAM_B)
}

#[test]
fn strict_build_fails_on_missing_preamble() {
    let repo = real_repository();
    let missing = std::path::Path::new("../ynwa-scripts/absent");

    let error = builder(&repo, missing)
        .with_rng(deterministic_rng())
        .build()
        .map(|_| ())
        .unwrap_err();

    assert!(error.contains("core.lua"), "unexpected error: {}", error);
}

#[test]
fn custom_team_ids_are_loaded_and_stored_in_config() {
    let repo = real_repository();
    let recording = recording_repository(&repo, false);

    let world = FootballWorldBuilder::new(&recording, preambles_path())
        .with_rng(deterministic_rng())
        .with_teams("pressing", "counter")
        .build()
        .expect("custom team ids must build");

    assert_eq!(
        *recording.requested.borrow(),
        vec!["pressing".to_string(), "counter".to_string()]
    );
    let config = world.game().config();
    assert_eq!(config.team_a_id, "pressing");
    assert_eq!(config.team_b_id, "counter");
    assert_eq!(config.team_a_display_name, "Display pressing");
    assert_eq!(config.team_b_display_name, "Display counter");
    assert_eq!(config.players.len(), 22);
}

#[test]
fn a_team_can_play_against_itself() {
    let repo = real_repository();
    let recording = recording_repository(&repo, false);

    let world = FootballWorldBuilder::new(&recording, preambles_path())
        .with_rng(deterministic_rng())
        .with_teams("pressing", "pressing")
        .build()
        .expect("a team must be able to play against itself");

    assert_eq!(
        *recording.requested.borrow(),
        vec!["pressing".to_string(), "pressing".to_string()]
    );
    let config = world.game().config();
    assert_eq!(config.team_a_id, "pressing");
    assert_eq!(config.team_b_id, "pressing");
    assert_eq!(config.team_a_display_name, "Display pressing");
    assert_eq!(config.team_b_display_name, "Display pressing");
    assert_eq!(config.players.len(), 22);
}

#[test]
fn validation_errors_reference_custom_team_ids() {
    let repo = real_repository();
    let broken = recording_repository(&repo, true);

    let error = FootballWorldBuilder::new(&broken, preambles_path())
        .with_rng(deterministic_rng())
        .with_teams("broken_a", "broken_b")
        .build()
        .map(|_| ())
        .unwrap_err();

    assert!(
        error.contains("team broken_a"),
        "unexpected error: {}",
        error
    );
}

#[test]
fn build_applies_requested_stage() {
    let repo = real_repository();

    let world = builder(&repo, preambles_path())
        .with_rng(deterministic_rng())
        .with_stage(GameStage::Play)
        .build()
        .expect("valid repository must build");

    assert_eq!(world.game().config().players.len(), 22);
    assert_eq!(world.game().state().stage, GameStage::Play);
}

struct PreStepProbe {
    observations: Rc<RefCell<Vec<(f32, f32, u64)>>>,
}

impl System for PreStepProbe {
    fn update(&mut self, game: &mut Game, timestamp: f32) {
        self.observations.borrow_mut().push((
            timestamp,
            game.state.elapsed_time,
            game.state.step_count,
        ));
    }
}

#[test]
fn live_match_world_observes_pre_step_state_and_accumulates_telemetry_same_step() {
    let repo = real_repository();
    let mut world = builder(&repo, preambles_path())
        .with_rng(deterministic_rng())
        .with_stage(GameStage::Play)
        .build()
        .expect("valid repository must build");
    let observations = Rc::new(RefCell::new(Vec::new()));
    world.add_system(Box::new(PreStepProbe {
        observations: Rc::clone(&observations),
    }));

    world.step(0.1);
    {
        let observed = observations.borrow();
        assert_eq!(observed.len(), 1);
        assert!((observed[0].0 - 0.1).abs() < 1e-4);
        assert_eq!(observed[0].1, 0.0);
        assert_eq!(observed[0].2, 0);
    }
    assert!((world.game().state().elapsed_time - 0.1).abs() < 1e-4);
    assert_eq!(world.game().state().step_count, 1);
    assert!(
        world.game().state().player_states.iter().any(|state| state
            .telemetry
            .play_distance
            .get::<meter>()
            > 0.0),
        "decisions and motion telemetry must propagate within the same live step"
    );

    world.step(0.1);
    {
        let observed = observations.borrow();
        assert_eq!(observed.len(), 2);
        assert!((observed[1].0 - 0.2).abs() < 1e-4);
        assert!((observed[1].1 - 0.1).abs() < 1e-4);
        assert_eq!(observed[1].2, 1);
    }
}

#[test]
fn build_sets_restart_team_for_initial_kick_off() {
    let repo = real_repository();

    let world = builder(&repo, preambles_path())
        .with_rng(deterministic_rng())
        .build()
        .expect("valid repository must build");

    assert_eq!(
        world.game().state().stage,
        GameStage::Setup("kick off".to_string())
    );
    assert_eq!(world.game().state().restart_team, Some(Team::A));
}
