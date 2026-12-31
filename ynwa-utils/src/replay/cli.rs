use std::path::PathBuf;

pub const DEFAULT_SAMPLE_RATE_HZ: u16 = 60;

pub struct Cli {
    pub input: PathBuf,
    pub out: Option<PathBuf>,
    pub sample_rate_hz: u16,
}

pub fn parse(args: &[String]) -> Result<Cli, String> {
    let mut input = None;
    let mut out = None;
    let mut sample_rate_hz = None;

    let mut index = 0;
    while index < args.len() {
        let arg = args[index].as_str();
        match arg {
            "--out" => {
                index += 1;
                let value = option_value(args, index, arg)?;
                set_once(&mut out, PathBuf::from(value), arg)?;
            }
            "--sample-rate" => {
                index += 1;
                let value = option_value(args, index, arg)?;
                set_once(&mut sample_rate_hz, parse_sample_rate(value)?, arg)?;
            }
            other if other.starts_with("--") => {
                return Err(format!("unknown flag: {}", other));
            }
            positional => {
                if input.is_some() {
                    return Err(format!("unexpected positional argument: {}", positional));
                }
                input = Some(PathBuf::from(positional));
            }
        }
        index += 1;
    }

    let input = input.ok_or_else(|| "missing positional <recording.jsonl> argument".to_string())?;
    Ok(Cli {
        input,
        out,
        sample_rate_hz: sample_rate_hz.unwrap_or(DEFAULT_SAMPLE_RATE_HZ),
    })
}

fn parse_sample_rate(value: &str) -> Result<u16, String> {
    let rate: u16 = value
        .parse()
        .map_err(|_| format!("--sample-rate must be a positive integer, got '{}'", value))?;
    if rate == 0 {
        return Err("--sample-rate must be greater than zero".to_string());
    }
    Ok(rate)
}

fn set_once<T>(slot: &mut Option<T>, value: T, flag: &str) -> Result<(), String> {
    if slot.is_some() {
        return Err(format!("{} specified more than once", flag));
    }
    *slot = Some(value);
    Ok(())
}

fn option_value<'a>(args: &'a [String], index: usize, flag: &str) -> Result<&'a str, String> {
    match args.get(index) {
        Some(value) if !value.starts_with("--") => Ok(value.as_str()),
        _ => Err(format!("{} requires a value", flag)),
    }
}

#[cfg(test)]
#[path = "cli_tests.rs"]
mod tests;
