mod cli;
mod contest_feedback;
mod goal_feedback;
mod input;
mod renderer;
mod simulation;
mod ui;

use macroquad::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;
use uom::si::length::meter;
use ynwa_core::team::Team;
use ynwa_core::{
    CollectJournalRecorder, GameStage, GameState, JournalEntry, Record, RecordHeader,
    TeeJournalSink, World,
};
use ynwa_football::events::FootballEvent;
use ynwa_football::statistics::{
    apply_match_stats_to_state, compute_match_stats, MatchStats, StatsAccumulator,
};
use ynwa_football::{
    create_football_replay_world_from_state, decode_football_events, FootballWorldBuilder,
};
use ynwa_recording::{
    json_journal_file_reader, json_journal_file_writer, FileJournalRecorder, RecordReader,
};
use ynwa_repository::{
    analysis_config, FsCompiledTeamRepository, FsTeamStorage, TaskTemplateStorage,
};

use cli::{games_dir, next_record_path, parse, Cli, Mode};
use contest_feedback::contest_pings;
use goal_feedback::{celebration_active, crossed_goal, flash_active, goal_team};
use input::{handle_input, poll_replay_seek, EventPanelInput, EventPanelScroll, SeekDirection};
use renderer::{render_field, GoalNetTint};
use simulation::SimulationControl;
use ui::{draw_control_panel, draw_separator, event_panel_visible_rows};

/// Real-time tempo of play and recording (simulation steps per second).
const PLAYBACK_RATE: f32 = 60.0;

/// Wall-clock multiplier applied while the game is in the `Setup` stage.
const SETUP_SPEEDUP: f32 = 4.0;

/// Wall-clock goal celebration: the scored-into net and the moment the freeze started.
struct GoalCelebration {
    team: Team,
    wall_start: f64,
}

impl GoalCelebration {
    fn age(&self) -> f32 {
        (get_time() - self.wall_start) as f32
    }
}

/// Seek length and replay bounds used by the replay seek helpers.
#[derive(Clone, Copy)]
struct SeekBounds {
    seek_steps: u64,
    total_steps: u64,
}

fn window_conf() -> Conf {
    Conf {
        window_title: "YNWA - Football Manager".to_owned(),
        fullscreen: true,
        window_resizable: true,
        high_dpi: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cli = match parse(&args) {
        Ok(cli) => cli,
        Err(message) => exit_with_error(&message),
    };

    let mut is_fullscreen = false;
    set_fullscreen(is_fullscreen);

    match cli.mode {
        Mode::Play => run_play(&cli, &mut is_fullscreen).await,
        Mode::Record => run_record(&cli, &mut is_fullscreen).await,
        Mode::Replay(_) => run_replay(&cli, &mut is_fullscreen).await,
    }
}

async fn run_play(cli: &Cli, is_fullscreen: &mut bool) {
    let repo = team_repository(cli);
    let mut world = load_or_exit(load_world(cli, &repo), "load game");
    print_loaded(&world);

    let events = Rc::new(RefCell::new(Vec::new()));
    world
        .game_mut()
        .set_journal_sink(Box::new(CollectJournalRecorder::new(Rc::clone(&events))));

    let field_ratio = field_width_ratio(&world);
    let mut simulation = SimulationControl::new(PLAYBACK_RATE);
    let mut event_scroll = EventPanelScroll::default();
    let mut celebration: Option<GoalCelebration> = None;
    let mut stats = StatsFeed::new();

    loop {
        if handle_input(
            &mut simulation,
            is_fullscreen,
            Some(EventPanelInput {
                scroll: &mut event_scroll,
                total_entries: events.borrow().len(),
                visible_rows: event_panel_visible_rows(),
            }),
        ) {
            break;
        }

        if celebration
            .as_ref()
            .is_some_and(|active| !celebration_active(active.age()))
        {
            celebration = None;
        }

        if celebration.is_none() {
            if let Some(team) = advance(&mut world, &mut simulation, cli.duration, &events) {
                celebration = Some(GoalCelebration {
                    team,
                    wall_start: get_time(),
                });
            }
        }

        {
            let entries = events.borrow();
            stats.observe_new(&entries);
            let match_stats = stats.snapshot(world.game().state().elapsed_time);
            render_scene(
                &world,
                &simulation,
                field_ratio,
                cli.show_ball_control_sector,
                PanelView {
                    events: &entries,
                    stats: &match_stats,
                    event_scroll: event_scroll.offset(),
                },
                celebration.as_ref(),
            );
        }

        next_frame().await
    }
}

async fn run_record(cli: &Cli, is_fullscreen: &mut bool) {
    let repo = team_repository(cli);
    let mut world = load_or_exit(load_world(cli, &repo), "load game");
    print_loaded(&world);

    let field_ratio = field_width_ratio(&world);
    let mut simulation = SimulationControl::new(PLAYBACK_RATE);
    let timestep = simulation.timestep();

    let dir = load_or_exit(
        games_dir(cli.out_dir.as_deref()),
        "prepare recordings directory",
    );
    let path = load_or_exit(next_record_path(&dir), "choose recording path");
    let writer = load_or_exit(json_journal_file_writer(&path), "create recording file");
    let header = RecordHeader::from_game(world.game(), timestep);
    let events = Rc::new(RefCell::new(Vec::new()));
    world
        .game_mut()
        .set_journal_sink(Box::new(TeeJournalSink::new(
            Box::new(FileJournalRecorder::new(Box::new(writer), &header)),
            Box::new(CollectJournalRecorder::new(Rc::clone(&events))),
        )));
    println!("Recording to {}", path.display());

    let mut event_scroll = EventPanelScroll::default();
    let mut finalized = false;
    let mut celebration: Option<GoalCelebration> = None;
    let mut stats = StatsFeed::new();
    loop {
        if handle_input(
            &mut simulation,
            is_fullscreen,
            Some(EventPanelInput {
                scroll: &mut event_scroll,
                total_entries: events.borrow().len(),
                visible_rows: event_panel_visible_rows(),
            }),
        ) {
            if !finalized {
                // Closed early: leave the file a valid JSON Lines prefix.
                let _ = finalize_recording(&mut world, &events.borrow());
            }
            break;
        }

        if celebration
            .as_ref()
            .is_some_and(|active| !celebration_active(active.age()))
        {
            celebration = None;
        }

        if !finalized && celebration.is_none() {
            if let Some(team) = advance(&mut world, &mut simulation, cli.duration, &events) {
                celebration = Some(GoalCelebration {
                    team,
                    wall_start: get_time(),
                });
            }

            if world.game().state().elapsed_time >= cli.duration {
                load_or_exit(
                    finalize_recording(&mut world, &events.borrow()),
                    "finalize recording",
                );
                println!("Recording saved to {}", path.display());
                finalized = true;
            }
        }

        {
            let entries = events.borrow();
            stats.observe_new(&entries);
            let match_stats = stats.snapshot(world.game().state().elapsed_time);
            render_scene(
                &world,
                &simulation,
                field_ratio,
                cli.show_ball_control_sector,
                PanelView {
                    events: &entries,
                    stats: &match_stats,
                    event_scroll: event_scroll.offset(),
                },
                celebration.as_ref(),
            );
        }

        next_frame().await
    }
}

async fn run_replay(cli: &Cli, is_fullscreen: &mut bool) {
    let path = match &cli.mode {
        Mode::Replay(path) => path,
        Mode::Play | Mode::Record => unreachable!("run_replay only handles Replay mode"),
    };
    let mut reader = load_or_exit(json_journal_file_reader(path), "open recording");
    let record = load_or_exit(reader.read(), "read recording");

    let timestep = record.header.timestep;
    let total_steps = replay_steps(&record, timestep);
    if total_steps == 0 {
        eprintln!("Warning: recording contains no replayable steps");
    } else if record.footer.total_steps == 0 {
        eprintln!(
            "Warning: recording has no footer (interrupted?); replaying {} steps up to the last event",
            total_steps
        );
    }

    let mut world = load_or_exit(
        create_football_replay_world_from_state(
            record.header.config.clone(),
            record.header.initial_state.clone(),
            record.journal.clone(),
            0,
        ),
        "create replay world",
    );

    println!("Replaying {} ({} steps)", path.display(), total_steps);

    let field_ratio = field_width_ratio(&world);
    let mut simulation = SimulationControl::for_replay(timestep, total_steps);
    let seek_steps = (5.0 / timestep).round() as u64;
    let mut checkpoints = vec![(0u64, record.header.initial_state.clone())];
    let mut event_cursor = 0usize;
    let mut event_scroll = EventPanelScroll::default();
    let mut celebration: Option<GoalCelebration> = None;
    let mut stats = StatsFeed::new();

    let goals: Vec<(f32, Team)> = decode_football_events(&record.journal)
        .into_iter()
        .filter_map(|(timestamp, event)| match event {
            FootballEvent::Goal(team) => Some((timestamp, team)),
            _ => None,
        })
        .collect();
    let goal_timestamps: Vec<f32> = goals.iter().map(|(timestamp, _)| *timestamp).collect();

    loop {
        if handle_input(
            &mut simulation,
            is_fullscreen,
            Some(EventPanelInput {
                scroll: &mut event_scroll,
                total_entries: event_cursor,
                visible_rows: event_panel_visible_rows(),
            }),
        ) {
            break;
        }

        if celebration
            .as_ref()
            .is_some_and(|active| !celebration_active(active.age()))
        {
            celebration = None;
        }

        if celebration.is_some() {
            // Freeze during the celebration: no stepping and no seeking.
        } else if let Some(direction) = poll_replay_seek() {
            let crossed = seek_replay(
                &mut world,
                &mut simulation,
                &record,
                &mut checkpoints,
                direction,
                SeekBounds {
                    seek_steps,
                    total_steps,
                },
                &goal_timestamps,
            );
            if let Some(timestamp) = crossed {
                celebration = Some(GoalCelebration {
                    team: goal_team_at(&goals, timestamp),
                    wall_start: get_time(),
                });
            }
            event_cursor = record
                .journal
                .partition_point(|entry| entry.timestamp <= world.game().state().elapsed_time);
            event_scroll = EventPanelScroll::default();
            stats = StatsFeed::new();
        } else {
            let crossed = advance_replay(
                &mut world,
                &mut simulation,
                &mut checkpoints,
                seek_steps,
                &goal_timestamps,
            );
            if let Some(timestamp) = crossed {
                celebration = Some(GoalCelebration {
                    team: goal_team_at(&goals, timestamp),
                    wall_start: get_time(),
                });
            }
            let elapsed = world.game().state().elapsed_time;
            while event_cursor < record.journal.len()
                && record.journal[event_cursor].timestamp <= elapsed
            {
                event_cursor += 1;
            }
        }

        let visible = &record.journal[..event_cursor];
        stats.observe_new(visible);
        let match_stats = stats.snapshot(world.game().state().elapsed_time);
        render_scene(
            &world,
            &simulation,
            field_ratio,
            cli.show_ball_control_sector,
            PanelView {
                events: visible,
                stats: &match_stats,
                event_scroll: event_scroll.offset(),
            },
            celebration.as_ref(),
        );

        next_frame().await
    }
}

fn team_repository(cli: &Cli) -> FsCompiledTeamRepository {
    FsCompiledTeamRepository::new(
        FsTeamStorage::new(&cli.teams_path),
        TaskTemplateStorage::new(&cli.templates_path),
        analysis_config(ynwa_football::DEFAULT_GRID_DIMENSIONS),
    )
}

fn load_world(cli: &Cli, repo: &FsCompiledTeamRepository) -> Result<World, String> {
    FootballWorldBuilder::new(repo, &cli.preambles_path)
        .with_teams(&cli.team_a_id, &cli.team_b_id)
        .build()
}

/// Materializes the journal-derived statistics into the final state, then finalizes the journal.
fn finalize_recording(world: &mut World, events: &[JournalEntry]) -> Result<(), String> {
    let stats = compute_match_stats(events, world.game().state().elapsed_time);
    apply_match_stats_to_state(&mut world.game_mut().state, &stats);
    world.game_mut().finish_journal()
}

/// Number of steps to replay.
///
/// A normally finished recording carries the count in its footer. A recording interrupted while
/// being written has no footer, so it is replayed up to its last recorded event instead.
fn replay_steps(recording: &Record, timestep: f32) -> u64 {
    if recording.footer.total_steps > 0 {
        return recording.footer.total_steps;
    }
    if timestep <= 0.0 {
        return 0;
    }
    let last_timestamp = recording
        .journal
        .last()
        .map_or(0.0, |entry| entry.timestamp);
    (last_timestamp / timestep).ceil() as u64
}

/// Resolves the conceding team (net owner) for a crossed goal timestamp.
fn goal_team_at(goals: &[(f32, Team)], timestamp: f32) -> Team {
    goals
        .iter()
        .find(|(goal_timestamp, _)| *goal_timestamp == timestamp)
        .map(|(_, team)| *team)
        .expect("a crossed goal must have a known team")
}

/// Accumulates frame time and advances the world by all due simulation steps, stopping once
/// `duration` seconds of match time have elapsed. Returns the conceding team when a goal is
/// journaled, leaving the world frozen on the goal step.
fn advance(
    world: &mut World,
    simulation: &mut SimulationControl,
    duration: f32,
    events: &Rc<RefCell<Vec<JournalEntry>>>,
) -> Option<Team> {
    let speed = match world.game().state().stage {
        GameStage::Setup(_) => SETUP_SPEEDUP,
        GameStage::Play | GameStage::Restart(_) => simulation.speed(),
    };
    simulation.accumulate(get_frame_time() * speed);

    while simulation.should_step() && world.game().state().elapsed_time < duration {
        let before = events.borrow().len();
        world.step(simulation.timestep());
        simulation.consume_step();

        let entries = events.borrow();
        if let Some(team) = goal_team(&entries[before..], 0.0) {
            return Some(team);
        }
    }
    None
}

/// Steps the replay world once, advancing the position counter and recording a checkpoint at
/// every `seek_steps` boundary. Returns the crossed goal timestamp, if the step entered one.
fn step_replay(
    world: &mut World,
    simulation: &mut SimulationControl,
    checkpoints: &mut Vec<(u64, GameState)>,
    seek_steps: u64,
    goal_timestamps: &[f32],
) -> Option<f32> {
    let from = world.game().state().elapsed_time;
    world.step(simulation.timestep());
    simulation.consume_step();
    let to = world.game().state().elapsed_time;

    let steps = simulation.steps_done();
    if steps > 0 && steps.is_multiple_of(seek_steps) {
        checkpoints.push((steps, world.game().state().clone()));
    }

    crossed_goal(goal_timestamps, from, to)
}

/// Accumulates frame time and advances the replay by all due steps, checkpointing along the way.
/// Stops at the first crossed goal and returns its timestamp.
fn advance_replay(
    world: &mut World,
    simulation: &mut SimulationControl,
    checkpoints: &mut Vec<(u64, GameState)>,
    seek_steps: u64,
    goal_timestamps: &[f32],
) -> Option<f32> {
    let speed = match world.game().state().stage {
        GameStage::Setup(_) => SETUP_SPEEDUP,
        GameStage::Play | GameStage::Restart(_) => simulation.speed(),
    };
    simulation.accumulate(get_frame_time() * speed);

    while simulation.should_step() {
        if let Some(timestamp) =
            step_replay(world, simulation, checkpoints, seek_steps, goal_timestamps)
        {
            return Some(timestamp);
        }
    }
    None
}

/// Applies a fixed 5-second seek. Forward seeks step the world in place and halt at a crossed
/// goal; backward seeks resume from the nearest prior checkpoint and never trigger a celebration.
fn seek_replay(
    world: &mut World,
    simulation: &mut SimulationControl,
    record: &Record,
    checkpoints: &mut Vec<(u64, GameState)>,
    direction: SeekDirection,
    bounds: SeekBounds,
    goal_timestamps: &[f32],
) -> Option<f32> {
    let steps_done = simulation.steps_done();
    match direction {
        SeekDirection::Forward => {
            let target = (steps_done + bounds.seek_steps).min(bounds.total_steps);
            let mut reached = steps_done;
            for _ in 0..(target - steps_done) {
                reached += 1;
                if let Some(timestamp) = step_replay(
                    world,
                    simulation,
                    checkpoints,
                    bounds.seek_steps,
                    goal_timestamps,
                ) {
                    simulation.reposition(reached);
                    return Some(timestamp);
                }
            }
            simulation.reposition(reached);
            None
        }
        SeekDirection::Backward => {
            let target = steps_done.saturating_sub(bounds.seek_steps);
            let (cp_step, cp_state) = checkpoints
                .iter()
                .rev()
                .find(|(step, _)| *step <= target)
                .map(|(step, state)| (*step, state.clone()))
                .expect("the initial checkpoint always precedes any target");
            let next_index = record
                .journal
                .partition_point(|entry| entry.timestamp <= cp_state.elapsed_time);

            *world = create_football_replay_world_from_state(
                record.header.config.clone(),
                cp_state,
                record.journal.clone(),
                next_index,
            )
            .expect("resume replay from a checkpoint");

            for _ in 0..(target - cp_step) {
                world.step(simulation.timestep());
            }
            simulation.reposition(target);
            checkpoints.retain(|(step, _)| *step <= target);
            None
        }
    }
}

/// Journal and statistics rendered by the right-hand panel.
struct PanelView<'a> {
    events: &'a [JournalEntry],
    stats: &'a MatchStats,
    event_scroll: usize,
}

/// Folds newly journaled events into match statistics once per frame.
struct StatsFeed {
    accumulator: StatsAccumulator,
    cursor: usize,
}

impl StatsFeed {
    fn new() -> Self {
        Self {
            accumulator: StatsAccumulator::new(),
            cursor: 0,
        }
    }

    fn observe_new(&mut self, events: &[JournalEntry]) {
        for entry in &events[self.cursor..] {
            self.accumulator.observe(entry.timestamp, &entry.event);
        }
        self.cursor = events.len();
    }

    fn snapshot(&self, now: f32) -> MatchStats {
        self.accumulator.stats(now)
    }
}

fn print_loaded(world: &World) {
    println!(
        "Loaded game with {} players",
        world.game().config().players.len()
    );
}

fn field_width_ratio(world: &World) -> f32 {
    let field = &world.game().config().field;
    field.width().get::<meter>() / field.length().get::<meter>()
}

fn render_scene(
    world: &World,
    simulation: &SimulationControl,
    field_width_ratio: f32,
    show_ball_control_sector: bool,
    panel: PanelView<'_>,
    celebration: Option<&GoalCelebration>,
) {
    let screen_w = screen_width();
    let screen_h = screen_height();

    let margin = 20.0;
    let available_height = screen_h - 2.0 * margin;
    let available_width = available_height * field_width_ratio;
    let field_area_width = available_width + 2.0 * margin;

    let control_panel_x = field_area_width;
    let control_panel_width = screen_w - field_area_width;

    let elapsed = world.game().state().elapsed_time;
    let pings = contest_pings(panel.events, elapsed);

    clear_background(Color::new(0.3, 0.3, 0.3, 1.0));

    draw_rectangle(
        0.0,
        0.0,
        field_area_width,
        screen_h,
        Color::new(0.13, 0.55, 0.13, 1.0),
    );

    let active = celebration.filter(|celebration| celebration_active(celebration.age()));
    let tint = GoalNetTint {
        selected: active.map(|celebration| celebration.team),
        flash_on: active.is_some_and(|celebration| flash_active(celebration.age())),
    };

    render_field(
        world.game().config(),
        world.game().state(),
        field_area_width,
        screen_h,
        show_ball_control_sector,
        &pings,
        &tint,
    );

    draw_separator(field_area_width, screen_h);

    if control_panel_width > 50.0 {
        draw_control_panel(
            control_panel_x,
            world.game().config(),
            world.game().state(),
            simulation.paused,
            panel.stats,
            panel.events,
            panel.event_scroll,
        );
    }
}

fn load_or_exit<T>(result: Result<T, String>, action: &str) -> T {
    match result {
        Ok(value) => value,
        Err(error) => {
            eprintln!("Error: failed to {}: {}", action, error);
            std::process::exit(1);
        }
    }
}

fn exit_with_error(message: &str) -> ! {
    eprintln!("Error: {}", message);
    std::process::exit(1);
}
