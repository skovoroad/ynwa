//! Step-by-step (lockstep) equivalence between a recorded run and its replay.
//!
//! The stage-4 integration tests compare only the final state, so an event applied one tick late or
//! a divergence that self-corrects by the end would go unnoticed. Here both runs advance one step
//! at a time and their contract state is compared on every step.

use crate::events::FootballEvent;
use crate::field_builder::create_football_field;
use crate::replay::{create_football_replay_world, decode_football_events};
use crate::test_utils::{assert_equivalent, build_recording_world_with, run_lockstep, TIMESTEP};
use std::collections::{HashMap, HashSet};
use uom::si::length::meter;
use ynwa_core::field::zones::{Point3D, Velocity3D};
use ynwa_core::game::{
    BallDef, Decision, DecisionTarget, Game, GameConfig, GameStage, PlayerDef, RefereeDef,
    ScriptingConfig, REGION_START_POSITION,
};
use ynwa_core::record::{Record, RecordHeader};
use ynwa_core::region::GridCell;
use ynwa_core::systems::{DecisionError, DecisionMaker};
use ynwa_core::team::Team;

const LOCKSTEP_STEPS: u64 = 150;

/// One striker on the ball near the centre. Every set-piece key is both a region and a role, so the
/// lone player always takes the restart and the game never stalls in `Setup`.
fn lockstep_config() -> GameConfig {
    let field = create_football_field();
    let grid_dims = field.grid_dimensions();
    let start_region = grid_dims
        .create_region(
            GridCell::new(13, 20).unwrap(),
            GridCell::new(13, 20).unwrap(),
        )
        .unwrap();
    let ball_position = start_region.center(grid_dims, field.width().get::<meter>());

    let make_player = |team: Team, number: u32| {
        let mut regions = HashMap::new();
        regions.insert(REGION_START_POSITION.to_string(), start_region.clone());
        let mut set_piece_roles = HashSet::new();
        for key in crate::SET_PIECE_KEYS {
            regions.insert((*key).to_string(), start_region.clone());
            set_piece_roles.insert((*key).to_string());
        }
        PlayerDef::new(
            team,
            number,
            format!("Player {number}"),
            String::new(),
            regions,
        )
        .with_reaction_rate(100)
        .with_speed_rate(100)
        .with_shot_power(100)
        .with_shot_accuracy(100)
        .with_set_piece_roles(set_piece_roles)
    };

    GameConfig {
        field,
        players: vec![make_player(Team::A, 1), make_player(Team::B, 1)],
        ball: BallDef {
            initial_position: ball_position,
        },
        referees: vec![RefereeDef::default()],
        team_a_id: "team_a".to_string(),
        team_b_id: "team_b".to_string(),
        team_a_display_name: "Team A".to_string(),
        team_b_display_name: "Team B".to_string(),
        scripting: ScriptingConfig::empty(),
    }
}

/// Kicks the first possession at the opponent goal and every later possession out of play, so a
/// single run yields both a `Goal` and a `Touchline`.
struct GoalThenTouchline {
    kicks: u32,
}

impl DecisionMaker for GoalThenTouchline {
    fn make_decision(
        &mut self,
        game: &Game,
        player_index: usize,
    ) -> Result<(Decision, Option<String>), DecisionError> {
        if game.state.ball_state.possessed_by != Some(player_index) {
            return Ok((
                Decision::Run(DecisionTarget::Point(game.state.ball_state.position)),
                Some("chase".to_string()),
            ));
        }

        self.kicks += 1;
        let field = &game.config().field;
        let target = if self.kicks == 1 {
            Point3D::from_meters(
                field.width().get::<meter>() / 2.0,
                0.0,
                field.length().get::<meter>(),
            )
        } else {
            Point3D::from_meters(
                field.width().get::<meter>() + 30.0,
                0.0,
                field.length().get::<meter>() / 2.0,
            )
        };
        Ok((
            Decision::Kick {
                target,
                speed: 20.0,
            },
            Some(format!("kick {}", self.kicks)),
        ))
    }
}

#[test]
fn lockstep_matches_on_every_step() {
    let config = lockstep_config();
    let (mut world, collection) = build_recording_world_with(
        config,
        GameStage::Play,
        Box::new(GoalThenTouchline { kicks: 0 }),
    );
    let header = RecordHeader::from_game(world.game(), TIMESTEP);

    let (original_before, original_events) = run_lockstep(&mut world, LOCKSTEP_STEPS);
    world.game_mut().finish_journal().unwrap();
    let original_final = world.game().state().clone();

    let record = Record::from_final_state(header, &original_final, collection.borrow().to_vec());
    assert_eq!(
        record.footer.total_steps, LOCKSTEP_STEPS,
        "the footer must carry the recorded step count"
    );
    let total_steps = record.footer.total_steps;
    let journal_events = decode_football_events(&record.journal);

    let mut replay = create_football_replay_world(record).unwrap();
    let (replay_before, replay_events) = run_lockstep(&mut replay, total_steps);
    let replay_final = replay.game().state().clone();

    for (original, replayed) in original_before.iter().zip(&replay_before) {
        assert_equivalent(original, replayed);
    }
    assert_equivalent(&original_final, &replay_final);

    assert_eq!(
        original_events, replay_events,
        "check_events must agree on every Play snapshot"
    );
    assert_eq!(
        original_events, journal_events,
        "detected events must match the decoded journal"
    );

    assert!(
        journal_events
            .iter()
            .any(|(_, event)| matches!(event, FootballEvent::Goal(_))),
        "scenario must score a goal: {journal_events:?}"
    );
    assert!(
        journal_events
            .iter()
            .any(|(_, event)| matches!(event, FootballEvent::Touchline(..))),
        "scenario must put the ball out of play: {journal_events:?}"
    );
}

/// Records a run that starts far from what `GameBuilder::new().build()` builds: the ball lies off its configured
/// spot and rolls, and both the ball and the player already have velocity. The replay must start
/// from that snapshot and stay in lockstep with the original.
#[test]
fn lockstep_matches_from_non_standard_initial_state() {
    let config = lockstep_config();
    let (mut world, collection) = build_recording_world_with(
        config,
        GameStage::Play,
        Box::new(GoalThenTouchline { kicks: 0 }),
    );
    {
        let state = &mut world.game_mut().state;
        state.ball_state.position = Point3D::from_meters(30.0, 0.0, 40.0);
        state.ball_state.velocity = Velocity3D::from_meters_per_second(3.0, 0.0, 3.0);
        state.player_states[0].position = Point3D::from_meters(10.0, 0.0, 20.0);
        state.player_states[0].velocity = Velocity3D::from_meters_per_second(-2.0, 0.0, 1.0);
    }
    let header = RecordHeader::from_game(world.game(), TIMESTEP);
    let recorded_start = header.initial_state.clone();

    let (original_before, original_events) = run_lockstep(&mut world, LOCKSTEP_STEPS);
    world.game_mut().finish_journal().unwrap();
    let original_final = world.game().state().clone();

    let record = Record::from_final_state(header, &original_final, collection.borrow().to_vec());
    let journal_events = decode_football_events(&record.journal);

    let mut replay = create_football_replay_world(record).unwrap();
    assert_eq!(
        replay.game().state(),
        &recorded_start,
        "replay must start from the recorded snapshot"
    );
    let (replay_before, replay_events) = run_lockstep(&mut replay, LOCKSTEP_STEPS);

    for (original, replayed) in original_before.iter().zip(&replay_before) {
        assert_equivalent(original, replayed);
    }
    assert_equivalent(&original_final, replay.game().state());
    assert_eq!(
        original_events, replay_events,
        "check_events must agree on every Play snapshot"
    );
    assert_eq!(
        original_events, journal_events,
        "detected events must match the decoded journal"
    );
    assert!(
        !journal_events.is_empty(),
        "scenario must produce events from the non-standard start"
    );
}
