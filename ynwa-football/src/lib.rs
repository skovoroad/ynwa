//! YNWA Football - Football rules and world factory.
//!
//! This crate implements football-specific rules on top of `ynwa-core`:
//! - `field_builder` - standard football field with FIFA regulation zones
//! - `game_manager` - `FootballGameManager` system: stage transitions, player readiness
//! - `events` - goal detection, out-of-bounds, game end
//!
//! Entry point: `FootballWorldBuilder` creates a ready-to-use `World` from the team repository.

pub mod events;
pub mod field_builder;
pub mod game_manager;
pub mod replay;
pub mod statistics;

#[cfg(test)]
mod test_utils;

use field_builder::create_football_field;
use game_manager::FootballGameManager;
use ynwa_core::field::zones::ZoneGeometry;
use ynwa_core::game::{
    BallDef, Game, GameBuilder, GameConfig, GameStage, PlayerDef, RefereeDef, ScriptingConfig,
};
use ynwa_core::region::GridCell;
use ynwa_core::repository::{TeamRecord, TeamRepository};
use ynwa_core::rng::{DefaultRngManager, RngConfig, RngManager};
use ynwa_core::systems::decision::ScriptedDecisionMaker;
use ynwa_core::systems::{
    ActionSystem, BallPossessionSystem, DecisionSystem, PhysicsSystem, PlayerReactionSystem,
};
use ynwa_core::team::Team;
use ynwa_core::world::World;

pub use replay::{
    create_football_replay_world, create_football_replay_world_from_state, decode_football_events,
    ReplaySetupBallPlacer,
};

/// Non-determinism temperature of the playable game (stage 1: hardcoded, not yet configurable).
const PLAYER_RNG_TEMPERATURE: f32 = 0.7;

/// Default pitch grid dimensions (26 columns × 40 rows) used to compile FootballScript
/// `region` literals. Callers pass this into [`ynwa_repository::FsCompiledTeamRepository`].
pub const DEFAULT_GRID_DIMENSIONS: ynwa_core::region::GridDimensions =
    ynwa_core::region::GridDimensions {
        columns: 26,
        rows: 40,
    };

fn create_player_rng_manager() -> Box<dyn RngManager> {
    Box::new(DefaultRngManager::new(RngConfig::new(
        PLAYER_RNG_TEMPERATURE,
        None,
    )))
}

fn get_ball_initial_position(field: &ynwa_core::field::Field) -> ynwa_core::field::zones::Point3D {
    let center_spot_zone = field
        .get_zone("center_spot", None)
        .expect("Football field must have center_spot zone");

    match &center_spot_zone.geometry {
        ZoneGeometry::Point(point) => point.position,
        _ => panic!("center_spot must be a Point zone"),
    }
}

fn build_player_defs(
    team: Team,
    record: &TeamRecord,
    grid_dims: ynwa_core::region::GridDimensions,
) -> Result<Vec<PlayerDef>, String> {
    record
        .players
        .iter()
        .map(|p| {
            let parse_and_orient = |key: &str, notation: &str| -> Result<GridCell, String> {
                let cell = GridCell::from_grid_notation(notation, grid_dims).map_err(|e| {
                    format!(
                        "player {}: invalid position '{}' for '{}': {}",
                        p.tactical.number, notation, key, e
                    )
                })?;
                // Team B positions are in own orientation; flip to absolute field coordinates.
                if team == Team::B {
                    cell.flip_orientation(grid_dims).map_err(|e| {
                        format!(
                            "player {}: flip error for '{}': {}",
                            p.tactical.number, key, e
                        )
                    })
                } else {
                    Ok(cell)
                }
            };

            let script = p.script.clone();

            let mut tactical_positions = std::collections::HashMap::new();
            let mut set_piece_roles = std::collections::HashSet::new();

            for (key, pos) in &p.tactical.play_positions {
                tactical_positions.insert(key.clone(), parse_and_orient(key, pos)?);
            }

            for (key, pos) in &p.tactical.set_piece_positions {
                if pos == "on_ball" {
                    set_piece_roles.insert(key.clone());
                    continue;
                }
                tactical_positions.insert(key.clone(), parse_and_orient(key, pos)?);
            }

            let def = PlayerDef::new(
                team,
                p.tactical.number,
                p.static_data.name.clone(),
                script,
                tactical_positions,
            )
            .with_reaction_rate(p.static_data.skills.reaction_rate)
            .with_speed_rate(p.static_data.skills.speed_rate)
            .with_tackle_rate(p.static_data.skills.tackle_rate)
            .with_shot_power(p.static_data.skills.shot_power)
            .with_shot_accuracy(p.static_data.skills.shot_accuracy)
            .with_set_piece_roles(set_piece_roles);

            Ok(def)
        })
        .collect()
}

/// Complete set of play position keys every player must declare in `[play_positions]`.
pub const PLAY_POSITION_KEYS: &[&str] = &["basic", "attack", "defence"];

fn validate_play_position_keys(team_record: &TeamRecord, team_label: &str) -> Result<(), String> {
    for player in &team_record.players {
        for key in PLAY_POSITION_KEYS {
            if !player.tactical.play_positions.contains_key(*key) {
                return Err(format!(
                    "team {}: player {}: missing play position key '{}'",
                    team_label, player.tactical.number, key
                ));
            }
        }
    }
    Ok(())
}

/// Complete set of set-piece keys every player must declare in `[set_piece_positions]`.
/// Keys mirror the setup reasons emitted by `FootballGameManager`, with own/opp and
/// left/right variants so the engine can pick the exact region for each situation.
pub const SET_PIECE_KEYS: &[&str] = &[
    "kick off own",
    "kick off opp",
    "goal kick own",
    "goal kick opp",
    "corner own left",
    "corner own right",
    "corner opp left",
    "corner opp right",
];

fn validate_set_piece_keys(team_record: &TeamRecord, team_label: &str) -> Result<(), String> {
    for player in &team_record.players {
        for key in SET_PIECE_KEYS {
            if !player.tactical.set_piece_positions.contains_key(*key) {
                return Err(format!(
                    "team {}: player {}: missing set-piece key '{}'",
                    team_label, player.tactical.number, key
                ));
            }
        }
    }
    Ok(())
}

/// Keys for which exactly one player must have `"on_ball"` — the 4 fixed set-piece
/// situations where *our* team takes the ball.  All `opp` keys are purely positional
/// (the ball belongs to the opponent), so `"on_ball"` is forbidden there.
const ON_BALL_REQUIRED_KEYS: &[&str] = &[
    "kick off own",
    "goal kick own",
    "corner own left",
    "corner own right",
];

/// Validates on_ball assignments:
/// - every `own` key must have exactly one `on_ball` player
/// - every `opp` key must have zero `on_ball` players
fn validate_on_ball(team_record: &TeamRecord, team_label: &str) -> Result<(), String> {
    let mut counts: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
    for player in &team_record.players {
        for (key, val) in &player.tactical.set_piece_positions {
            if val == "on_ball" {
                *counts.entry(key.as_str()).or_insert(0) += 1;
            }
        }
    }
    // Every own key must have exactly one on_ball player.
    for key in ON_BALL_REQUIRED_KEYS {
        let count = counts.get(key).copied().unwrap_or(0);
        if count != 1 {
            return Err(format!(
                "team {}: set-piece '{}' has {} on_ball players, expected exactly 1",
                team_label, key, count
            ));
        }
    }
    // No opp key may carry on_ball — the ball belongs to the opponent.
    for (key, &count) in &counts {
        if !ON_BALL_REQUIRED_KEYS.contains(key) && count > 0 {
            return Err(format!(
                "team {}: set-piece '{}' has {} on_ball player(s), expected 0 for opp key",
                team_label, key, count
            ));
        }
    }
    Ok(())
}

/// Adds the football system stack with the given decision system.
fn add_football_systems(world: &mut World, decision_system: DecisionSystem) {
    world.add_system(Box::new(FootballGameManager::new()));
    world.add_system(Box::new(PlayerReactionSystem));
    world.add_system(Box::new(BallPossessionSystem::new()));
    world.add_system(Box::new(decision_system));
    world.add_system(Box::new(ActionSystem::new()));
    world.add_system(Box::new(PhysicsSystem::new()));
}

/// Builds a football [`World`] from a team repository and Lua preambles.
///
/// Defaults mirror the playable game: RNG temperature `0.7` and `Setup("kick off")`.
pub struct FootballWorldBuilder<'a> {
    repo: &'a dyn TeamRepository,
    preambles_path: &'a std::path::Path,
    team_a_id: &'a str,
    team_b_id: &'a str,
    rng: Box<dyn RngManager>,
    stage: GameStage,
    placeholder_fallback: bool,
}

impl<'a> FootballWorldBuilder<'a> {
    pub fn new(repo: &'a dyn TeamRepository, preambles_path: &'a std::path::Path) -> Self {
        Self {
            repo,
            preambles_path,
            team_a_id: "team_a",
            team_b_id: "team_b",
            rng: create_player_rng_manager(),
            stage: GameStage::Setup("kick off".to_string()),
            placeholder_fallback: false,
        }
    }

    /// Selects the repository identifiers loaded as `Team::A` and `Team::B`.
    pub fn with_teams(mut self, team_a_id: &'a str, team_b_id: &'a str) -> Self {
        self.team_a_id = team_a_id;
        self.team_b_id = team_b_id;
        self
    }

    pub fn with_rng(mut self, rng: Box<dyn RngManager>) -> Self {
        self.rng = rng;
        self
    }

    pub fn with_stage(mut self, stage: GameStage) -> Self {
        self.stage = stage;
        self
    }

    /// When enabled, a failed scripted decision engine falls back to the placeholder decision
    /// system instead of failing the build.
    pub fn with_placeholder_fallback(mut self) -> Self {
        self.placeholder_fallback = true;
        self
    }

    /// Builds the world, failing on any repository, tactics, scripting or preamble error.
    pub fn build(self) -> Result<World, String> {
        let placeholder_fallback = self.placeholder_fallback;
        let game = self.create_game()?;
        let mut world = World::new(game);

        let decision_system = match ScriptedDecisionMaker::new(world.game()) {
            Ok(scripted) => DecisionSystem::new().with_decision_maker(Box::new(scripted)),
            Err(error) if placeholder_fallback => {
                eprintln!(
                    "Warning: failed to initialize ScriptedDecisionMaker: {}. Using placeholder.",
                    error
                );
                DecisionSystem::new()
            }
            Err(error) => {
                return Err(format!(
                    "Failed to initialize ScriptedDecisionMaker: {}",
                    error
                ));
            }
        };

        add_football_systems(&mut world, decision_system);
        Ok(world)
    }

    fn create_game(self) -> Result<Game, String> {
        let FootballWorldBuilder {
            repo,
            preambles_path,
            team_a_id,
            team_b_id,
            rng,
            stage,
            ..
        } = self;

        let field = create_football_field();
        let grid_dims = field.grid_dimensions();

        let team_a_record = repo.load_team(team_a_id)?;
        let team_b_record = repo.load_team(team_b_id)?;

        validate_on_ball(&team_a_record, team_a_id)?;
        validate_on_ball(&team_b_record, team_b_id)?;
        validate_set_piece_keys(&team_a_record, team_a_id)?;
        validate_set_piece_keys(&team_b_record, team_b_id)?;
        validate_play_position_keys(&team_a_record, team_a_id)?;
        validate_play_position_keys(&team_b_record, team_b_id)?;

        let mut players = build_player_defs(Team::A, &team_a_record, grid_dims)?;
        players.extend(build_player_defs(Team::B, &team_b_record, grid_dims)?);

        let load_preamble = |name: &str| {
            let path = preambles_path.join(name);
            std::fs::read_to_string(&path)
                .map_err(|e| format!("Failed to read preamble '{}': {}", path.display(), e))
        };

        let game_config = GameConfig {
            team_a_id: team_a_id.to_string(),
            team_b_id: team_b_id.to_string(),
            team_a_display_name: team_a_record.display_name.clone(),
            team_b_display_name: team_b_record.display_name.clone(),
            field: field.clone(),
            players,
            ball: BallDef {
                initial_position: get_ball_initial_position(&field),
            },
            referees: vec![RefereeDef::default()],
            scripting: ScriptingConfig {
                core_preamble: load_preamble("core.lua")?,
                stdlib_preamble: load_preamble("stdlib.lua")?,
                team_a_preamble: team_a_record.preamble,
                team_b_preamble: team_b_record.preamble,
            },
        };

        // The initial kick-off is a standard set piece taken by Team A.
        let restart_team = match &stage {
            GameStage::Setup(reason) if reason == "kick off" => Some(Team::A),
            _ => None,
        };
        Ok(GameBuilder::new(game_config, rng)
            .with_stage(stage)
            .with_restart_team(restart_team)
            .build())
    }
}

#[cfg(test)]
#[path = "tests/field_builder_tests.rs"]
mod field_builder_tests;
#[cfg(test)]
#[path = "tests/journal_integration_tests.rs"]
mod journal_integration_tests;
#[cfg(test)]
#[path = "tests/lockstep_tests.rs"]
mod lockstep_tests;
#[cfg(test)]
#[path = "tests/replay_tests.rs"]
mod replay_tests;
#[cfg(test)]
#[path = "tests/serde_tests.rs"]
mod serde_tests;
#[cfg(test)]
#[path = "tests/serialization_tests.rs"]
mod serialization_tests;
#[cfg(test)]
#[path = "tests/world_builder_tests.rs"]
mod world_builder_tests;
#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::deterministic_rng;
    use uom::si::length::meter;
    use ynwa_core::game::TACTICAL_POSITION_BASIC;
    use ynwa_core::team::Team;

    fn create_football_game_config() -> GameConfig {
        let field = create_football_field();
        let ball_initial_position = get_ball_initial_position(&field);

        let mut players = Vec::new();
        for i in 0..11 {
            let row = i + 1;
            let basic = GridCell::new(1, row).unwrap();

            players.push(PlayerDef::new(
                Team::A,
                i + 1,
                format!("Player A{}", i + 1),
                "function make_decision() return {} end".to_string(),
                std::collections::HashMap::from([(TACTICAL_POSITION_BASIC.to_string(), basic)]),
            ));
        }
        for i in 0..11 {
            let row = i + 1;
            let basic = GridCell::new(25, row).unwrap();

            players.push(PlayerDef::new(
                Team::B,
                i + 1,
                format!("Player B{}", i + 1),
                "function make_decision() return {} end".to_string(),
                std::collections::HashMap::from([(TACTICAL_POSITION_BASIC.to_string(), basic)]),
            ));
        }

        GameConfig {
            field,
            players,
            ball: BallDef {
                initial_position: ball_initial_position,
            },
            referees: vec![RefereeDef::default()],
            team_a_id: "team_a".to_string(),
            team_b_id: "team_b".to_string(),
            team_a_display_name: "Team A".to_string(),
            team_b_display_name: "Team B".to_string(),
            scripting: ynwa_core::game::ScriptingConfig::empty(),
        }
    }

    pub fn create_test_world() -> World {
        let game_config = create_football_game_config();
        let game = GameBuilder::new(game_config, deterministic_rng())
            .with_stage(GameStage::Setup("Prepare".to_string()))
            .build();
        let mut world = World::new(game);
        let scripted = ScriptedDecisionMaker::new(world.game())
            .expect("test world decision engine must initialize");
        add_football_systems(
            &mut world,
            DecisionSystem::new().with_decision_maker(Box::new(scripted)),
        );
        world
    }

    #[test]
    fn test_create_football_world() {
        let world = create_test_world();

        assert_eq!(world.game().config().players.len(), 22);
        assert_eq!(world.game().state().elapsed_time, 0.0);
    }

    #[test]
    fn test_ball_initial_position_at_center_spot() {
        let world = create_test_world();
        let game = world.game();

        let center_spot = game
            .config()
            .field
            .get_zone("center_spot", None)
            .expect("Football field must have center_spot");

        let expected_position = match &center_spot.geometry {
            ynwa_core::field::zones::ZoneGeometry::Point(point) => &point.position,
            _ => panic!("center_spot must be a Point zone"),
        };

        let ball_position = &game.state().ball_state.position;
        assert_eq!(
            ball_position.x.get::<meter>(),
            expected_position.x.get::<meter>()
        );
        assert_eq!(
            ball_position.y.get::<meter>(),
            expected_position.y.get::<meter>()
        );
        assert_eq!(
            ball_position.z.get::<meter>(),
            expected_position.z.get::<meter>()
        );
    }

    #[test]
    fn test_create_football_world_from_repository() {
        let teams_path = std::path::Path::new("../teams");
        let preambles_path = std::path::Path::new("../ynwa-scripts/preambles");
        if !teams_path.exists() {
            println!("Skipping test - teams directory not found");
            return;
        }

        let config = ynwa_repository::analysis_config(crate::DEFAULT_GRID_DIMENSIONS);
        let repo = ynwa_repository::FsCompiledTeamRepository::new(
            ynwa_repository::FsTeamStorage::new(teams_path),
            config,
        );
        let world = FootballWorldBuilder::new(&repo, preambles_path)
            .with_teams("arsenal", "bournemouth")
            .with_placeholder_fallback()
            .build()
            .expect("Failed to create world from repository");

        assert_eq!(world.game().config().players.len(), 22);
    }

    #[test]
    fn build_player_defs_registers_play_and_set_piece_positions() {
        use ynwa_core::repository::{
            PlayerRecord, PlayerSkills, PlayerStatic, PlayerTactical, TeamRecord,
        };

        let field = create_football_field();
        let grid_dims = field.grid_dimensions();

        let tactical = PlayerTactical {
            number: 1,
            play_positions: [
                ("basic".to_string(), "A1".to_string()),
                ("attack".to_string(), "A2".to_string()),
                ("defence".to_string(), "A3".to_string()),
            ]
            .into(),
            set_piece_positions: [
                ("kick off own".to_string(), "A1".to_string()),
                ("kick off opp".to_string(), "B1".to_string()),
                ("goal kick own".to_string(), "B2".to_string()),
                ("corner own left".to_string(), "C3".to_string()),
            ]
            .into(),
        };
        let record = TeamRecord {
            display_name: String::new(),
            preamble: String::new(),
            players: vec![PlayerRecord {
                static_data: PlayerStatic {
                    name: "P".to_string(),
                    skills: PlayerSkills {
                        reaction_rate: 50,
                        speed_rate: 50,
                        tackle_rate: 50,
                        shot_power: 50,
                        shot_accuracy: 50,
                    },
                },
                tactical,
                script: String::new(),
            }],
        };

        let defs = build_player_defs(Team::A, &record, grid_dims).unwrap();

        assert_eq!(
            defs[0].tactical_positions["basic"],
            GridCell::new(1, 1).unwrap()
        );
        assert_eq!(
            defs[0].tactical_positions["attack"],
            GridCell::new(1, 2).unwrap()
        );
        assert_eq!(
            defs[0].tactical_positions["defence"],
            GridCell::new(1, 3).unwrap()
        );

        assert_eq!(
            defs[0].tactical_positions["kick off own"],
            GridCell::new(1, 1).unwrap()
        );
        assert_eq!(
            defs[0].tactical_positions["kick off opp"],
            GridCell::new(2, 1).unwrap()
        );
        assert_eq!(
            defs[0].tactical_positions["goal kick own"],
            GridCell::new(2, 2).unwrap()
        );
        assert_eq!(
            defs[0].tactical_positions["corner own left"],
            GridCell::new(3, 3).unwrap()
        );

        // absent keys produce no position
        assert!(!defs[0].tactical_positions.contains_key("goal kick opp"));
        assert!(!defs[0].tactical_positions.contains_key("corner own right"));

        // set_piece_roles is empty when no "on_ball" values present
        assert!(defs[0].set_piece_roles.is_empty());
    }

    #[test]
    fn build_player_defs_on_ball_goes_to_roles_not_positions() {
        use ynwa_core::repository::{
            PlayerRecord, PlayerSkills, PlayerStatic, PlayerTactical, TeamRecord,
        };

        let field = create_football_field();
        let grid_dims = field.grid_dimensions();

        let tactical = PlayerTactical {
            number: 9,
            play_positions: [
                ("basic".to_string(), "A1".to_string()),
                ("attack".to_string(), "A1".to_string()),
                ("defence".to_string(), "A1".to_string()),
            ]
            .into(),
            set_piece_positions: [
                ("kick off".to_string(), "A1".to_string()),
                ("goal kick own".to_string(), "on_ball".to_string()),
                ("corner own left".to_string(), "B2".to_string()),
            ]
            .into(),
        };
        let record = TeamRecord {
            display_name: String::new(),
            preamble: String::new(),
            players: vec![PlayerRecord {
                static_data: PlayerStatic {
                    name: "P".to_string(),
                    skills: PlayerSkills {
                        reaction_rate: 50,
                        speed_rate: 50,
                        tackle_rate: 50,
                        shot_power: 50,
                        shot_accuracy: 50,
                    },
                },
                tactical,
                script: String::new(),
            }],
        };

        let defs = build_player_defs(Team::A, &record, grid_dims).unwrap();

        // "on_ball" value → key in set_piece_roles, not in tactical_positions
        assert!(defs[0].set_piece_roles.contains("goal kick own"));
        assert!(!defs[0].tactical_positions.contains_key("goal kick own"));

        // other set_piece entries still go to tactical_positions
        assert!(defs[0].tactical_positions.contains_key("corner own left"));
        assert!(
            defs[0].set_piece_roles.is_empty()
                || !defs[0].set_piece_roles.contains("corner own left")
        );
    }

    #[test]
    fn build_player_defs_positions_flipped_for_team_b() {
        use ynwa_core::repository::{
            PlayerRecord, PlayerSkills, PlayerStatic, PlayerTactical, TeamRecord,
        };

        let field = create_football_field();
        let grid_dims = field.grid_dimensions();

        let tactical = PlayerTactical {
            number: 1,
            play_positions: [
                ("basic".to_string(), "A1".to_string()),
                ("attack".to_string(), "A1".to_string()),
                ("defence".to_string(), "A1".to_string()),
            ]
            .into(),
            set_piece_positions: [
                ("kick off".to_string(), "A1".to_string()),
                ("goal kick own".to_string(), "C5".to_string()),
            ]
            .into(),
        };
        let record = TeamRecord {
            display_name: String::new(),
            preamble: String::new(),
            players: vec![PlayerRecord {
                static_data: PlayerStatic {
                    name: "P".to_string(),
                    skills: PlayerSkills {
                        reaction_rate: 50,
                        speed_rate: 50,
                        tackle_rate: 50,
                        shot_power: 50,
                        shot_accuracy: 50,
                    },
                },
                tactical,
                script: String::new(),
            }],
        };

        let defs_a = build_player_defs(Team::A, &record, grid_dims).unwrap();
        let defs_b = build_player_defs(Team::B, &record, grid_dims).unwrap();

        // play_positions are present in both
        for key in ["basic", "attack", "defence"] {
            assert!(defs_a[0].tactical_positions.contains_key(key));
            assert!(defs_b[0].tactical_positions.contains_key(key));
        }

        let cell_a = defs_a[0].tactical_positions["goal kick own"];
        let cell_b = defs_b[0].tactical_positions["goal kick own"];
        assert_eq!(cell_b, cell_a.flip_orientation(grid_dims).unwrap());
    }

    fn make_single_player_record(
        play_positions: &[(&str, &str)],
        set_piece_positions: &[(&str, &str)],
    ) -> TeamRecord {
        use ynwa_core::repository::{
            PlayerRecord, PlayerSkills, PlayerStatic, PlayerTactical, TeamRecord,
        };
        TeamRecord {
            display_name: String::new(),
            preamble: String::new(),
            players: vec![PlayerRecord {
                static_data: PlayerStatic {
                    name: "P".to_string(),
                    skills: PlayerSkills {
                        reaction_rate: 50,
                        speed_rate: 50,
                        tackle_rate: 50,
                        shot_power: 50,
                        shot_accuracy: 50,
                    },
                },
                tactical: PlayerTactical {
                    number: 1,
                    play_positions: play_positions
                        .iter()
                        .map(|(k, v)| (k.to_string(), v.to_string()))
                        .collect(),
                    set_piece_positions: set_piece_positions
                        .iter()
                        .map(|(k, v)| (k.to_string(), v.to_string()))
                        .collect(),
                },
                script: String::new(),
            }],
        }
    }

    #[test]
    fn build_player_defs_rejects_multi_cell_ranges() {
        let grid_dims = create_football_field().grid_dimensions();
        let valid_play = [("basic", "A1"), ("attack", "A1"), ("defence", "A1")];
        let valid_set_piece = [("kick off own", "A1"), ("kick off opp", "A1")];
        type Case<'a> = (&'a [(&'a str, &'a str)], &'a [(&'a str, &'a str)], &'a str);
        let cases: [Case; 4] = [
            (
                &[("basic", "A1:B2"), ("attack", "A1"), ("defence", "A1")],
                &valid_set_piece,
                "A1:B2",
            ),
            (
                &[("basic", "A1"), ("attack", "M1:N1"), ("defence", "A1")],
                &valid_set_piece,
                "M1:N1",
            ),
            (
                &[("basic", "A1"), ("attack", "A1"), ("defence", "A1:A1")],
                &valid_set_piece,
                "A1:A1",
            ),
            (
                &valid_play,
                &[("kick off own", "A1"), ("kick off opp", "M1:N1")],
                "M1:N1",
            ),
        ];

        for (play, set_piece, bad_notation) in cases {
            let record = make_single_player_record(play, set_piece);
            let error = build_player_defs(Team::A, &record, grid_dims)
                .expect_err("multi-cell range must be rejected");
            assert!(
                error.contains("player 1"),
                "error must name the player: {error}"
            );
            assert!(
                error.contains(bad_notation),
                "error must include the invalid notation '{bad_notation}': {error}"
            );
        }
    }

    #[test]
    fn build_player_defs_does_not_alias_kick_off_opp_as_start() {
        let grid_dims = create_football_field().grid_dimensions();
        let record = make_single_player_record(
            &[("basic", "A1"), ("attack", "A1"), ("defence", "A1")],
            &[("kick off own", "A1"), ("kick off opp", "B1")],
        );

        let defs = build_player_defs(Team::A, &record, grid_dims).unwrap();

        assert!(defs[0].tactical_positions.contains_key("kick off opp"));
        assert!(
            !defs[0].tactical_positions.contains_key("start"),
            "\"kick off opp\" must not be aliased as \"start\""
        );
    }

    #[test]
    fn validate_play_position_keys_ok() {
        let record =
            make_single_player_record(&[("basic", "A1"), ("attack", "A1"), ("defence", "A1")], &[]);
        assert!(validate_play_position_keys(&record, "team_a").is_ok());
    }

    #[test]
    fn validate_play_position_keys_missing_key() {
        for missing in PLAY_POSITION_KEYS {
            let play: Vec<(&str, &str)> = PLAY_POSITION_KEYS
                .iter()
                .filter(|key| *key != missing)
                .map(|key| (*key, "A1"))
                .collect();
            let record = make_single_player_record(&play, &[]);

            let error = validate_play_position_keys(&record, "team_a").unwrap_err();
            assert!(
                error.contains(missing),
                "error must name the missing key '{missing}': {error}"
            );
            assert!(
                error.contains("team_a"),
                "error must name the team: {error}"
            );
            assert!(
                error.contains("player 1"),
                "error must name the player: {error}"
            );
        }
    }

    fn make_team_record(players_positions: &[&[(&str, &str)]]) -> TeamRecord {
        use ynwa_core::repository::{
            PlayerRecord, PlayerSkills, PlayerStatic, PlayerTactical, TeamRecord,
        };
        TeamRecord {
            display_name: String::new(),
            preamble: String::new(),
            players: players_positions
                .iter()
                .enumerate()
                .map(|(i, positions)| PlayerRecord {
                    static_data: PlayerStatic {
                        name: "P".to_string(),
                        skills: PlayerSkills {
                            reaction_rate: 50,
                            speed_rate: 50,
                            tackle_rate: 50,
                            shot_power: 50,
                            shot_accuracy: 50,
                        },
                    },
                    tactical: PlayerTactical {
                        number: i as u32 + 1,
                        play_positions: Default::default(),
                        set_piece_positions: positions
                            .iter()
                            .map(|(k, v)| (k.to_string(), v.to_string()))
                            .collect(),
                    },
                    script: String::new(),
                })
                .collect(),
        }
    }

    #[test]
    fn validate_on_ball_ok() {
        // Player 0 has on_ball for all 8 own keys; player 1 has grid cells for everything.
        // All opp keys are purely positional (no on_ball).
        let opp_keys = SET_PIECE_KEYS
            .iter()
            .filter(|k| !ON_BALL_REQUIRED_KEYS.contains(*k));
        let required: Vec<(&str, &str)> = ON_BALL_REQUIRED_KEYS
            .iter()
            .map(|k| (*k, "on_ball"))
            .chain(opp_keys.clone().map(|k| (*k, "A1")))
            .collect();
        let positional: Vec<(&str, &str)> = ON_BALL_REQUIRED_KEYS
            .iter()
            .map(|k| (*k, "A1"))
            .chain(opp_keys.map(|k| (*k, "A1")))
            .collect();
        let record = make_team_record(&[&required, &positional]);
        assert!(validate_on_ball(&record, "team_a").is_ok());
    }

    #[test]
    fn validate_on_ball_duplicate() {
        let record = make_team_record(&[
            &[("kick off own", "on_ball"), ("kick off opp", "A1")],
            &[("kick off own", "on_ball"), ("kick off opp", "A1")],
        ]);
        let err = validate_on_ball(&record, "team_a").unwrap_err();
        assert!(
            err.contains("kick off own"),
            "error should mention the key: {}",
            err
        );
        assert!(
            err.contains("team_a"),
            "error should mention the team: {}",
            err
        );
    }

    #[test]
    fn validate_on_ball_missing() {
        let record = make_team_record(&[
            &[("kick off own", "A1"), ("kick off opp", "A1")],
            &[("kick off own", "A1"), ("kick off opp", "A1")],
        ]);
        let err = validate_on_ball(&record, "team_a").unwrap_err();
        assert!(
            err.contains("kick off own"),
            "error should mention the key: {}",
            err
        );
    }

    #[test]
    fn validate_on_ball_opp_key_must_not_have_on_ball() {
        // Any opp key with on_ball is an error.
        // Build a record with all own keys valid, then add goal kick opp = on_ball.
        let with_opp_on_ball: Vec<(&str, &str)> = ON_BALL_REQUIRED_KEYS
            .iter()
            .map(|k| (*k, "on_ball"))
            .chain(std::iter::once(("goal kick opp", "on_ball"))) // forbidden
            .collect();
        let positional: Vec<(&str, &str)> = ON_BALL_REQUIRED_KEYS
            .iter()
            .map(|k| (*k, "A1"))
            .chain(std::iter::once(("goal kick opp", "A1")))
            .collect();
        let record = make_team_record(&[&with_opp_on_ball, &positional]);
        let err = validate_on_ball(&record, "team_a").unwrap_err();
        assert!(
            err.contains("goal kick opp"),
            "error should mention the opp key: {}",
            err
        );
    }

    /// Build a team record where every player has all 16 SET_PIECE_KEYS.
    /// The first player has `on_ball` for every key; the rest have a grid cell.
    fn make_complete_set_piece_record() -> TeamRecord {
        let all_keys_player_0: Vec<(&str, &str)> =
            SET_PIECE_KEYS.iter().map(|k| (*k, "on_ball")).collect();
        let all_keys_player_1: Vec<(&str, &str)> =
            SET_PIECE_KEYS.iter().map(|k| (*k, "A1")).collect();
        make_team_record(&[&all_keys_player_0, &all_keys_player_1])
    }

    #[test]
    fn validate_set_piece_keys_ok() {
        let record = make_complete_set_piece_record();
        assert!(validate_set_piece_keys(&record, "team_a").is_ok());
    }

    #[test]
    fn validate_set_piece_keys_missing_key() {
        // Build a record that has all keys except "goal kick opp" for player #2.
        let all_keys_player_0: Vec<(&str, &str)> =
            SET_PIECE_KEYS.iter().map(|k| (*k, "on_ball")).collect();
        let incomplete: Vec<(&str, &str)> = SET_PIECE_KEYS
            .iter()
            .filter(|k| **k != "goal kick opp")
            .map(|k| (*k, "A1"))
            .collect();
        let record = make_team_record(&[&all_keys_player_0, &incomplete]);
        let err = validate_set_piece_keys(&record, "team_a").unwrap_err();
        assert!(
            err.contains("goal kick opp"),
            "error should mention the missing key: {}",
            err
        );
        assert!(
            err.contains("team_a"),
            "error should mention the team: {}",
            err
        );
    }

    #[test]
    fn set_piece_keys_are_the_eight_fixed_keys() {
        assert_eq!(
            SET_PIECE_KEYS,
            &[
                "kick off own",
                "kick off opp",
                "goal kick own",
                "goal kick opp",
                "corner own left",
                "corner own right",
                "corner opp left",
                "corner opp right",
            ],
            "only the 8 fixed set-piece keys remain mandatory"
        );
        assert!(
            SET_PIECE_KEYS
                .iter()
                .all(|key| !key.starts_with("throw in")),
            "floating throw-in positions must be delegated to scripts, not tactical keys"
        );
    }

    #[test]
    fn on_ball_required_keys_are_the_four_own_fixed_keys() {
        assert_eq!(
            ON_BALL_REQUIRED_KEYS,
            &[
                "kick off own",
                "goal kick own",
                "corner own left",
                "corner own right",
            ],
            "exactly the 4 own fixed keys require an on_ball player"
        );
        assert!(
            ON_BALL_REQUIRED_KEYS
                .iter()
                .all(|key| !key.starts_with("throw in")),
            "throw-in keys must not require an on_ball role"
        );
        for opp_key in [
            "kick off opp",
            "goal kick opp",
            "corner opp left",
            "corner opp right",
        ] {
            assert!(
                !ON_BALL_REQUIRED_KEYS.contains(&opp_key),
                "opp key '{opp_key}' must not require on_ball"
            );
        }
    }
}
