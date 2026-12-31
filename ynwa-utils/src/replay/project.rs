use std::path::Path;

use ynwa_core::record::Record;
use ynwa_football::create_football_replay_world_from_state;
use ynwa_recording::{json_journal_file_reader, RecordReader, ReplaySampler};
use ynwa_replay_format::MatchReplay;

use crate::replay::cli::Cli;

pub fn project_record(record: Record, sample_rate_hz: u16) -> Result<MatchReplay, String> {
    if sample_rate_hz == 0 {
        return Err("sample rate must be greater than zero".to_string());
    }
    let timestep = record.header.timestep;
    if !timestep.is_finite() || timestep <= 0.0 {
        return Err(format!(
            "timestep must be a positive finite number, got {timestep}"
        ));
    }

    let effective_steps = if record.footer.total_steps > 0 {
        record.footer.total_steps
    } else {
        let last_timestamp = record.journal.last().map_or(0.0, |entry| entry.timestamp);
        (last_timestamp / timestep).ceil() as u64
    };

    let cue_journal = record.journal.clone();
    let mut world = create_football_replay_world_from_state(
        record.header.config,
        record.header.initial_state,
        record.journal,
        0,
    )?;
    let mut sampler = ReplaySampler::new(world.game(), sample_rate_hz);
    let mut journal_cursor = 0;

    for _ in 0..effective_steps {
        world.step(timestep);
        sampler.sample(world.game());
        let elapsed_time = world.game().state().elapsed_time;
        let start = journal_cursor;
        while journal_cursor < cue_journal.len()
            && cue_journal[journal_cursor].timestamp <= elapsed_time
        {
            journal_cursor += 1;
        }
        if journal_cursor > start {
            sampler.record_journal_entries(world.game(), &cue_journal[start..journal_cursor]);
        }
    }

    Ok(sampler.finish(world.game()))
}

pub fn run(cli: &Cli) -> Result<(), String> {
    let mut reader = json_journal_file_reader(&cli.input)
        .map_err(|error| format!("failed to open {}: {}", cli.input.display(), error))?;
    let record = reader
        .read()
        .map_err(|error| format!("failed to read {}: {}", cli.input.display(), error))?;
    let replay = project_record(record, cli.sample_rate_hz)?;
    let json = serde_json::to_string(&replay).map_err(|error| error.to_string())?;
    write_output(cli.out.as_deref(), &json)
}

fn write_output(out: Option<&Path>, json: &str) -> Result<(), String> {
    match out {
        Some(path) => {
            if let Some(parent) = path
                .parent()
                .filter(|parent| !parent.as_os_str().is_empty())
            {
                std::fs::create_dir_all(parent).map_err(|error| {
                    format!("failed to create directory {}: {}", parent.display(), error)
                })?;
            }
            std::fs::write(path, json)
                .map_err(|error| format!("failed to write {}: {}", path.display(), error))
        }
        None => {
            println!("{}", json);
            Ok(())
        }
    }
}

#[cfg(test)]
#[path = "project_tests.rs"]
mod tests;
