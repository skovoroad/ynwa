//! Helpers shared by unit tests.

use crate::events::{check_events, FootballEvent};
use crate::game_manager::FootballGameManager;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use uom::si::length::meter;
use uom::si::velocity::meter_per_second;
use ynwa_core::field::zones::{Point3D, Velocity3D};
use ynwa_core::field::Field;
use ynwa_core::game::{
    BallDef, Decision, DecisionTarget, Game, GameBuilder, GameConfig, GameStage, GameState,
    PlayerDef, RefereeDef, ScriptingConfig, TACTICAL_POSITION_BASIC,
};
use ynwa_core::journal::{CollectJournalRecorder, JournalEntry};
use ynwa_core::region::GridCell;
use ynwa_core::rng::{DefaultRngManager, RngConfig, RngManager};
use ynwa_core::systems::{
    ActionSystem, BallPossessionSystem, DecisionError, DecisionMaker, DecisionSystem,
    MotionTelemetrySystem, PhysicsSystem, PlayerReactionSystem,
};
use ynwa_core::team::Team;
use ynwa_core::world::World;

/// Fixed step and length of the short game recorded by the journal and replay tests.
pub(crate) const TIMESTEP: f32 = 0.1;
pub(crate) const STEPS: u64 = 150;

/// Random source with the given temperature and seed; temperature `0.0` is fully reproducible.
pub(crate) fn rng_with(temperature: f32, seed: u64) -> Box<dyn RngManager> {
    Box::new(DefaultRngManager::new(RngConfig::new(
        temperature,
        Some(seed),
    )))
}

/// Deterministic manager: zero variation, fixed seed.
pub(crate) fn deterministic_rng() -> Box<dyn RngManager> {
    rng_with(0.0, 42)
}

/// Attaches an accumulating journal recorder to the game and returns its shared event buffer.
pub(crate) fn attach_journal(game: &mut Game) -> Rc<RefCell<Vec<JournalEntry>>> {
    let entries = Rc::new(RefCell::new(Vec::new()));
    game.set_journal_sink(Box::new(CollectJournalRecorder::new(Rc::clone(&entries))));
    entries
}

/// One striker near the centre spot: chases the ball and kicks it at the far sideline.
pub(crate) fn single_player_config() -> GameConfig {
    let field = Field::from_meters(100.0, 60.0, 26, 16);
    let centre_cell = GridCell::new(12, 8).unwrap();

    let player = PlayerDef::new(
        Team::A,
        1,
        "Runner".to_string(),
        String::new(),
        HashMap::from([
            (TACTICAL_POSITION_BASIC.to_string(), centre_cell),
            ("kick off opp".to_string(), centre_cell),
        ]),
    )
    .with_reaction_rate(100)
    .with_speed_rate(100)
    .with_shot_power(100)
    .with_shot_accuracy(100);

    GameConfig {
        field,
        players: vec![player],
        ball: BallDef {
            initial_position: Point3D::from_meters(50.0, 0.0, 30.0),
        },
        referees: vec![RefereeDef::default()],
        team_a_id: "team_a".to_string(),
        team_b_id: "team_b".to_string(),
        team_a_display_name: "Team A".to_string(),
        team_b_display_name: "Team B".to_string(),
        scripting: ScriptingConfig::empty(),
    }
}

/// Drives the player to the ball and kicks it over the sideline.
pub(crate) struct ChaseAndKick;

impl DecisionMaker for ChaseAndKick {
    fn make_decision(
        &mut self,
        game: &Game,
        player_index: usize,
    ) -> Result<(Decision, Option<String>), DecisionError> {
        let decision = if game.state.ball_state.possessed_by == Some(player_index) {
            Decision::Kick {
                target: Point3D::from_meters(0.0, 0.0, 30.0),
                speed: 20.0,
            }
        } else {
            Decision::Run(DecisionTarget::Point(game.state.ball_state.position))
        };
        Ok((decision, Some("test".to_string())))
    }
}

/// Full football pipeline with an attached accumulating journal; used to record a playthrough.
pub(crate) fn build_recording_world_with(
    config: GameConfig,
    stage: GameStage,
    decision_maker: Box<dyn DecisionMaker>,
) -> (World, Rc<RefCell<Vec<JournalEntry>>>) {
    build_recording_world_with_rng(config, stage, decision_maker, deterministic_rng())
}

/// Like [`build_recording_world_with`], but with an explicit random source.
pub(crate) fn build_recording_world_with_rng(
    config: GameConfig,
    stage: GameStage,
    decision_maker: Box<dyn DecisionMaker>,
    rng: Box<dyn RngManager>,
) -> (World, Rc<RefCell<Vec<JournalEntry>>>) {
    let game = GameBuilder::new(config, rng).with_stage(stage).build();
    let mut world = World::new(game);
    world.add_system(Box::new(FootballGameManager::new()));
    world.add_system(Box::new(PlayerReactionSystem));
    world.add_system(Box::new(BallPossessionSystem::new()));
    world.add_system(Box::new(
        DecisionSystem::new().with_decision_maker(decision_maker),
    ));
    world.add_system(Box::new(ActionSystem::new()));
    world.add_system(Box::new(PhysicsSystem::new()));
    world.add_system(Box::new(MotionTelemetrySystem::new()));

    let collection = attach_journal(world.game_mut());
    (world, collection)
}

/// The short single-player game recorded by the journal and replay tests.
pub(crate) fn build_recording_world() -> (World, Rc<RefCell<Vec<JournalEntry>>>) {
    build_recording_world_with(
        single_player_config(),
        GameStage::Setup("kick off".to_string()),
        Box::new(ChaseAndKick),
    )
}

/// Snapshots the contract state before each step, reporting `check_events` on `Play` snapshots
/// only — mirroring `FootballGameManager`, which checks events in the `Play` branch alone.
pub(crate) fn run_lockstep(
    world: &mut World,
    steps: u64,
) -> (Vec<GameState>, Vec<(f32, FootballEvent)>) {
    let mut before = Vec::new();
    let mut detected = Vec::new();
    for _ in 0..steps {
        let state = world.game().state().clone();
        if matches!(state.stage, GameStage::Play) {
            if let Some(event) = check_events(world.game()) {
                detected.push((state.elapsed_time + TIMESTEP, event));
            }
        }
        before.push(state);
        world.step(TIMESTEP);
    }
    (before, detected)
}

/// Tolerance for comparing floating-point contract fields between a run and its replay.
const TOLERANCE: f32 = 1e-4;

/// Asserts the replay contract: every physically significant field must match.
pub(crate) fn assert_equivalent(expected: &GameState, actual: &GameState) {
    assert!(
        close(expected.elapsed_time, actual.elapsed_time),
        "elapsed_time: {} != {}",
        expected.elapsed_time,
        actual.elapsed_time
    );
    assert_eq!(expected.stage, actual.stage, "stage");
    assert_eq!(
        expected.player_states.len(),
        actual.player_states.len(),
        "player count"
    );
    for (index, (expected_player, actual_player)) in expected
        .player_states
        .iter()
        .zip(&actual.player_states)
        .enumerate()
    {
        assert!(
            close_point(&expected_player.position, &actual_player.position),
            "player {index} position"
        );
        assert!(
            close_velocity(&expected_player.velocity, &actual_player.velocity),
            "player {index} velocity"
        );
        assert!(
            close(
                expected_player.telemetry.play_distance.get::<meter>(),
                actual_player.telemetry.play_distance.get::<meter>(),
            ),
            "player {index} telemetry play_distance"
        );
    }
    assert!(
        close_point(&expected.ball_state.position, &actual.ball_state.position),
        "ball position"
    );
    assert!(
        close_velocity(&expected.ball_state.velocity, &actual.ball_state.velocity),
        "ball velocity"
    );
    assert_eq!(
        expected.ball_state.possessed_by, actual.ball_state.possessed_by,
        "possessed_by"
    );
    assert_eq!(
        expected.ball_state.last_possessing_team, actual.ball_state.last_possessing_team,
        "last_possessing_team"
    );
    assert!(
        close_optional_point(expected.restart_position, actual.restart_position),
        "restart_position"
    );
    assert_eq!(expected.restart_team, actual.restart_team, "restart_team");
    assert_eq!(expected.team_stats, actual.team_stats, "team_stats");
}

fn close(expected: f32, actual: f32) -> bool {
    (expected - actual).abs() <= TOLERANCE
}

fn close_point(expected: &Point3D, actual: &Point3D) -> bool {
    close(expected.x.get::<meter>(), actual.x.get::<meter>())
        && close(expected.y.get::<meter>(), actual.y.get::<meter>())
        && close(expected.z.get::<meter>(), actual.z.get::<meter>())
}

fn close_velocity(expected: &Velocity3D, actual: &Velocity3D) -> bool {
    close(
        expected.x.get::<meter_per_second>(),
        actual.x.get::<meter_per_second>(),
    ) && close(
        expected.y.get::<meter_per_second>(),
        actual.y.get::<meter_per_second>(),
    ) && close(
        expected.z.get::<meter_per_second>(),
        actual.z.get::<meter_per_second>(),
    )
}

fn close_optional_point(expected: Option<Point3D>, actual: Option<Point3D>) -> bool {
    match (expected, actual) {
        (None, None) => true,
        (Some(expected), Some(actual)) => close_point(&expected, &actual),
        _ => false,
    }
}
