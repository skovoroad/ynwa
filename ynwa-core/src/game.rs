use crate::field::zones::{Point3D, Velocity3D};
use crate::field::Field;
use crate::journal::{JournalEvent, JournalSink, NullJournalSink};
use crate::region::{GridCell, Region};
use crate::state_spec::{PartialBallSpec, PartialStateSpec};
use crate::team::Team;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use uom::si::length::meter;

/// Named numeric statistics. Keys are game-specific (defined by game managers, not core).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct StatSet {
    #[serde(serialize_with = "crate::sorted_collections::map")]
    values: HashMap<String, f64>,
}

impl StatSet {
    pub fn get(&self, key: &str) -> f64 {
        *self.values.get(key).unwrap_or(&0.0)
    }

    pub fn set(&mut self, key: &str, value: f64) {
        self.values.insert(key.to_string(), value);
    }

    pub fn increment(&mut self, key: &str, delta: f64) {
        *self.values.entry(key.to_string()).or_insert(0.0) += delta;
    }

    pub fn iter(&self) -> impl Iterator<Item = (&str, f64)> {
        self.values
            .iter()
            .map(|(key, value)| (key.as_str(), *value))
    }
}

// Design: PlayerState, BallState, RefereeState are separate despite similar fields (position, velocity).
// Reason: Different systems handle them differently (physics, AI, rules). Shared trait would add
// complexity without benefit since we iterate by type, not across all entities.

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum DecisionTarget {
    Region(Region),
    Point(Point3D),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Decision {
    Run(DecisionTarget),
    Stop,
    Kick { target: Point3D, speed: f32 }, // Reference kick speed in m/s
    Shoot,
}

/// Decision lifecycle of a single player. Encodes the three former flag fields
/// (`current_decision`, `decision_processed`, `needs_decision`) as one value so that
/// invalid combinations are unrepresentable.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum DecisionState {
    /// No decision and no script call requested.
    #[default]
    Idle,
    /// Waiting for `DecisionSystem` to invoke `DecisionMaker`.
    Requested,
    /// Decision assigned (by the manager or `DecisionSystem`), waiting for `ActionSystem` to apply it once.
    Pending(Decision),
    /// Decision applied by `ActionSystem` and currently executing.
    Active(Decision),
}

/// Tactical position key required in `PlayerDef::tactical_positions` when starting in
/// `GameStage::Play` or `GameStage::Restart`. Contract between core and game-specific layers
/// (e.g. `ynwa-football`).
pub const TACTICAL_POSITION_BASIC: &str = "basic";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlayerDef {
    pub team: Team,
    pub number: u32,
    pub name: String,
    pub reaction_rate: u32,
    pub speed_rate: u32,
    pub tackle_rate: u32,
    pub shot_power: u32,
    pub shot_accuracy: u32,
    pub script: String,
    #[serde(serialize_with = "crate::sorted_collections::map")]
    pub tactical_positions: HashMap<String, GridCell>,
    /// Set-piece types this player is the designated taker for (e.g. `"goal kick own"`).
    #[serde(serialize_with = "crate::sorted_collections::set")]
    pub set_piece_roles: HashSet<String>,
}

impl PlayerDef {
    pub fn new(
        team: Team,
        number: u32,
        name: String,
        script: String,
        tactical_positions: HashMap<String, GridCell>,
    ) -> Self {
        Self {
            team,
            number,
            name,
            reaction_rate: 50,
            speed_rate: 50,
            tackle_rate: 50,
            shot_power: 50,
            shot_accuracy: 50,
            script,
            tactical_positions,
            set_piece_roles: HashSet::new(),
        }
    }

    pub fn with_reaction_rate(mut self, rate: u32) -> Self {
        self.reaction_rate = rate;
        self
    }

    pub fn with_speed_rate(mut self, rate: u32) -> Self {
        self.speed_rate = rate;
        self
    }

    pub fn with_tackle_rate(mut self, rate: u32) -> Self {
        self.tackle_rate = rate;
        self
    }

    pub fn with_shot_power(mut self, power: u32) -> Self {
        self.shot_power = power;
        self
    }

    pub fn with_shot_accuracy(mut self, accuracy: u32) -> Self {
        self.shot_accuracy = accuracy;
        self
    }

    pub fn with_set_piece_roles(mut self, roles: HashSet<String>) -> Self {
        self.set_piece_roles = roles;
        self
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct BallDef {
    pub initial_position: Point3D,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RefereeDef {}

/// Sport-agnostic motion telemetry accumulated for a player.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PlayerTelemetry {
    pub play_distance: uom::si::f32::Length,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlayerState {
    pub position: Point3D,
    pub velocity: Velocity3D,
    pub last_decision_time: f32,
    pub decision: DecisionState,
    pub decision_reason: Option<String>, // Short explanation of why this decision was made
    pub last_error: Option<String>,
    pub is_ready: bool, // True when player has reached their Setup target (decision is Stop)
    pub telemetry: PlayerTelemetry,
}

impl PlayerState {
    /// The currently assigned or executing decision, if any.
    pub fn current_decision(&self) -> Option<&Decision> {
        match &self.decision {
            DecisionState::Pending(decision) | DecisionState::Active(decision) => Some(decision),
            DecisionState::Idle | DecisionState::Requested => None,
        }
    }
}

impl Default for PlayerState {
    fn default() -> Self {
        Self {
            position: Point3D::default(),
            velocity: Velocity3D::default(),
            last_decision_time: 0.0,
            decision: DecisionState::default(),
            decision_reason: None,
            last_error: None,
            is_ready: false,
            telemetry: PlayerTelemetry::default(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BallState {
    pub position: Point3D,
    pub velocity: Velocity3D,
    /// Index of player possessing the ball, or None if ball is free
    pub possessed_by: Option<usize>,
    /// Earliest timestamp at which a possession contest may run again
    pub possession_cooldown_until: f32,
    /// Team that last possessed the ball, or None if ball was never possessed
    pub last_possessing_team: Option<Team>,
}

impl Default for BallState {
    fn default() -> Self {
        Self {
            position: Point3D::default(),
            velocity: Velocity3D::default(),
            possessed_by: None,
            possession_cooldown_until: 0.0,
            last_possessing_team: None,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RefereeState {
    pub position: Point3D,
    pub velocity: Velocity3D,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScriptingConfig {
    pub core_preamble: String,
    pub stdlib_preamble: String,
}

impl ScriptingConfig {
    pub fn empty() -> Self {
        Self {
            core_preamble: String::new(),
            stdlib_preamble: String::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum GameStage {
    Play,
    Setup(String),
    Restart(String),
}

impl Default for GameStage {
    fn default() -> Self {
        GameStage::Setup("kick off".to_string())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GameConfig {
    pub team_a_id: String,
    pub team_b_id: String,
    pub team_a_display_name: String,
    pub team_b_display_name: String,
    pub field: Field,
    pub players: Vec<PlayerDef>,
    pub ball: BallDef,
    pub referees: Vec<RefereeDef>,
    pub scripting: ScriptingConfig,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GameState {
    pub elapsed_time: f32,
    pub step_count: u64,
    pub stage: GameStage,
    pub player_states: Vec<PlayerState>,
    pub ball_state: BallState,
    pub referee_states: Vec<RefereeState>,
    /// Indexed by Team. Populated by game-specific managers (e.g. FootballGameManager).
    #[serde(serialize_with = "crate::sorted_collections::map")]
    pub team_stats: HashMap<Team, StatSet>,
    /// Parallel to player_states: player_stats[i] corresponds to player_states[i].
    pub player_stats: Vec<StatSet>,
    /// Ball placement point for current Setup stage. None means use ball.initial_position.
    pub restart_position: Option<Point3D>,
    /// Team that initiates play at current Setup stage restart. None for "start".
    pub restart_team: Option<Team>,
}

pub struct Game {
    config: GameConfig,
    pub state: GameState,
    rng_manager: Box<dyn crate::rng::RngManager>,
    journal_sink: Box<dyn JournalSink>,
}

pub struct GameBuilder {
    config: GameConfig,
    rng: Box<dyn crate::rng::RngManager>,
    stage: GameStage,
    restart_team: Option<Team>,
}

impl GameBuilder {
    pub fn new(config: GameConfig, rng: Box<dyn crate::rng::RngManager>) -> Self {
        Self {
            config,
            rng,
            stage: GameStage::default(),
            restart_team: None,
        }
    }

    pub fn with_stage(mut self, stage: GameStage) -> Self {
        self.stage = stage;
        self
    }

    pub fn with_restart_team(mut self, team: Option<Team>) -> Self {
        self.restart_team = team;
        self
    }

    pub fn build(self) -> Game {
        let GameBuilder {
            config,
            rng,
            stage,
            restart_team,
        } = self;
        let player_states = config
            .players
            .iter()
            .enumerate()
            .map(|(idx, _player_def)| {
                let position = match &stage {
                    GameStage::Setup(_) => {
                        // Players start off the side of the field (x = -5), centered along field length (Z axis)
                        let field_length = config.field.length().get::<meter>();
                        Point3D::from_meters(-5.0, 0.0, field_length / 2.0)
                    }
                    GameStage::Play | GameStage::Restart(_) => {
                        let basic_cell = config.players[idx]
                            .tactical_positions
                            .get(TACTICAL_POSITION_BASIC)
                            .expect("Player must have 'basic' tactical position");
                        basic_cell.center(
                            config.field.grid_dimensions(),
                            config.field.width().get::<meter>(),
                        )
                    }
                };

                let decision = match &stage {
                    GameStage::Setup(_) | GameStage::Restart(_) => DecisionState::Idle,
                    GameStage::Play => DecisionState::Requested,
                };

                PlayerState {
                    position,
                    velocity: Velocity3D::default(),
                    last_decision_time: 0.0,
                    decision,
                    decision_reason: None,
                    last_error: None,
                    is_ready: false,
                    telemetry: PlayerTelemetry::default(),
                }
            })
            .collect();
        let referee_states = config
            .referees
            .iter()
            .map(|_| RefereeState::default())
            .collect();

        let team_stats = config
            .players
            .iter()
            .map(|p| p.team)
            .collect::<std::collections::HashSet<_>>()
            .into_iter()
            .map(|t| (t, StatSet::default()))
            .collect();

        Game {
            state: GameState {
                elapsed_time: 0.0,
                step_count: 0,
                stage,
                player_states,
                ball_state: BallState {
                    position: config.ball.initial_position,
                    velocity: Velocity3D::default(),
                    possessed_by: None,
                    possession_cooldown_until: 0.0, // Pickup is allowed from the first tick
                    last_possessing_team: None,     // Neutral at game start
                },
                referee_states,
                team_stats,
                player_stats: vec![StatSet::default(); config.players.len()],
                restart_position: None,
                restart_team,
            },
            config,
            rng_manager: rng,
            journal_sink: Box::new(NullJournalSink),
        }
    }
}

impl Game {
    pub fn rng_manager(&self) -> &dyn crate::rng::RngManager {
        self.rng_manager.as_ref()
    }

    /// Writes an event to the journal sink. `timestamp` is the absolute step time.
    pub fn record(&mut self, timestamp: f32, event: JournalEvent) {
        self.journal_sink.push(timestamp, event);
    }

    /// Hands the ball to `owner`: updates `possessed_by`, `last_possessing_team`, and records the
    /// matching `PossessionChange` atomically. Cooldown policy belongs to the systems that
    /// contest or release the ball, not to this ownership assignment.
    pub fn assign_possession(&mut self, owner: usize, timestamp: f32) {
        let team = self.config.players[owner].team;
        let number = self.config.players[owner].number;
        self.state.ball_state.possessed_by = Some(owner);
        self.state.ball_state.last_possessing_team = Some(team);
        self.record(
            timestamp,
            JournalEvent::PossessionChange {
                possessed_by: Some(owner),
                possessed_by_team: Some(team),
                possessed_by_number: Some(number),
                last_possessing_team: Some(team),
            },
        );
    }

    /// Attaches a recording sink; replaces the no-op default.
    pub fn set_journal_sink(&mut self, sink: Box<dyn JournalSink>) {
        self.journal_sink = sink;
    }

    /// Detaches the current sink, restoring the no-op default, and finalizes the recording.
    pub fn finish_journal(&mut self) -> Result<(), String> {
        let sink = std::mem::replace(&mut self.journal_sink, Box::new(NullJournalSink));
        sink.finish(&self.state)
    }

    pub fn step(&mut self, timestep: f32) {
        self.state.elapsed_time += timestep;
        self.state.step_count += 1;
    }

    pub fn state(&self) -> &GameState {
        &self.state
    }

    pub fn config(&self) -> &GameConfig {
        &self.config
    }

    /// Replaces the whole state with `state`, after validating it against the configuration.
    ///
    /// Unlike [`apply_state_spec`](Self::apply_state_spec), which merges the fields present in a
    /// partial spec into the current state, this replaces the state entirely: `state` must be a
    /// complete snapshot, such as the one captured by `RecordHeader::from_game`.
    pub fn apply_state(&mut self, state: GameState) -> Result<(), String> {
        let player_count = self.config.players.len();
        let referee_count = self.config.referees.len();

        if state.player_states.len() != player_count {
            return Err(format!(
                "player_states length {} does not match config player count {}",
                state.player_states.len(),
                player_count
            ));
        }
        if state.player_stats.len() != player_count {
            return Err(format!(
                "player_stats length {} does not match config player count {}",
                state.player_stats.len(),
                player_count
            ));
        }
        if state.referee_states.len() != referee_count {
            return Err(format!(
                "referee_states length {} does not match config referee count {}",
                state.referee_states.len(),
                referee_count
            ));
        }
        if let Some(possessed_by) = state.ball_state.possessed_by {
            if possessed_by >= player_count {
                return Err(format!(
                    "possessed_by index {} is out of bounds (player count {})",
                    possessed_by, player_count
                ));
            }
        }
        let config_teams: HashSet<Team> = self.config.players.iter().map(|p| p.team).collect();
        for team in state.team_stats.keys() {
            if !config_teams.contains(team) {
                return Err(format!(
                    "team_stats contains team {:?} which is not present in config",
                    team
                ));
            }
        }

        self.state = state;
        Ok(())
    }

    /// Applies the fields present in `spec`, leaving absent ones untouched.
    /// Out-of-bounds player indices are rejected.
    pub fn apply_state_spec(&mut self, spec: &PartialStateSpec) -> Result<(), String> {
        if let Some(stage) = &spec.stage {
            self.state.stage = stage.clone();
        }
        if let Some(ball) = &spec.ball {
            self.apply_ball_spec(ball)?;
        }
        for player in &spec.players {
            self.set_player_position(player.index, player.position)?;
        }
        if let Some(setup) = &spec.setup {
            if let Some(position) = setup.restart_position {
                self.state.restart_position = Some(position);
            }
            if let Some(team) = setup.restart_team {
                self.state.restart_team = Some(team);
            }
        }
        if let Some(score) = &spec.score {
            self.state
                .team_stats
                .entry(Team::A)
                .or_default()
                .set("score", score.a as f64);
            self.state
                .team_stats
                .entry(Team::B)
                .or_default()
                .set("score", score.b as f64);
        }
        assert!(
            !matches!(self.state.stage, GameStage::Setup(_))
                || self
                    .state
                    .player_states
                    .iter()
                    .all(|player_state| !matches!(player_state.decision, DecisionState::Requested)),
            "players must not be `DecisionState::Requested` while the game is in `Setup`; \
             reset decisions before applying a Setup stage"
        );
        Ok(())
    }

    fn apply_ball_spec(&mut self, ball: &PartialBallSpec) -> Result<(), String> {
        if let Some(position) = ball.position {
            self.state.ball_state.position = position;
        }
        if let Some(velocity) = ball.velocity {
            self.state.ball_state.velocity = velocity;
        }
        if let Some(possessed_by) = ball.possessed_by {
            self.validate_player_index(possessed_by)?;
            self.state.ball_state.possessed_by = Some(possessed_by);
        }
        if let Some(team) = ball.last_possessing_team {
            self.state.ball_state.last_possessing_team = Some(team);
        }
        Ok(())
    }

    fn set_player_position(&mut self, index: usize, position: Point3D) -> Result<(), String> {
        self.validate_player_index(index)?;
        self.state.player_states[index].position = position;
        Ok(())
    }

    fn validate_player_index(&self, index: usize) -> Result<(), String> {
        let count = self.state.player_states.len();
        if index >= count {
            return Err(format!(
                "player index {} is out of bounds (player count {})",
                index, count
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "tests/game_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "tests/state_spec_tests.rs"]
mod state_spec_tests;
