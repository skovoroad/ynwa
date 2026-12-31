use std::path::PathBuf;

use super::{parse, DEFAULT_SAMPLE_RATE_HZ};

fn args(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| value.to_string()).collect()
}

fn parse_error(values: &[&str]) -> String {
    match parse(&args(values)) {
        Ok(_) => panic!("expected an error for {values:?}"),
        Err(error) => error,
    }
}

#[test]
fn defaults_to_60_hz_and_stdout_output() {
    let cli = parse(&args(&["match.jsonl"])).unwrap();

    assert_eq!(cli.input, PathBuf::from("match.jsonl"));
    assert_eq!(cli.out, None);
    assert_eq!(cli.sample_rate_hz, DEFAULT_SAMPLE_RATE_HZ);
    assert_eq!(DEFAULT_SAMPLE_RATE_HZ, 60);
}

#[test]
fn valid_flag_combinations_are_parsed() {
    let cases: &[(&[&str], &str, Option<&str>, u16)] = &[
        (
            &["match.jsonl", "--out", "replay.json"],
            "match.jsonl",
            Some("replay.json"),
            60,
        ),
        (
            &["match.jsonl", "--sample-rate", "20"],
            "match.jsonl",
            None,
            20,
        ),
        (
            &["--sample-rate", "30", "--out", "replay.json", "match.jsonl"],
            "match.jsonl",
            Some("replay.json"),
            30,
        ),
        (
            &[
                "--out",
                "replay.json",
                "match.jsonl",
                "--sample-rate",
                "120",
            ],
            "match.jsonl",
            Some("replay.json"),
            120,
        ),
    ];

    for (values, input, out, sample_rate_hz) in cases {
        let cli = parse(&args(values)).unwrap();
        assert_eq!(cli.input, PathBuf::from(input), "{values:?}");
        assert_eq!(cli.out, out.map(PathBuf::from), "{values:?}");
        assert_eq!(cli.sample_rate_hz, *sample_rate_hz, "{values:?}");
    }
}

#[test]
fn missing_or_extra_positionals_are_rejected() {
    for values in [
        vec![],
        vec!["--sample-rate", "60"],
        vec!["first.jsonl", "second.jsonl"],
    ] {
        let error = parse_error(&values);
        assert!(
            error.contains("positional"),
            "{values:?}: unexpected error: {error}"
        );
    }
}

#[test]
fn unknown_flags_are_rejected() {
    for values in [
        vec!["match.jsonl", "--speed", "1"],
        vec!["--unknown", "match.jsonl"],
    ] {
        let error = parse_error(&values);
        assert!(
            error.contains("unknown flag"),
            "{values:?}: unexpected error: {error}"
        );
    }
}

#[test]
fn duplicate_flags_are_rejected() {
    for values in [
        vec!["match.jsonl", "--out", "a.json", "--out", "b.json"],
        vec!["match.jsonl", "--sample-rate", "20", "--sample-rate", "30"],
    ] {
        let error = parse_error(&values);
        assert!(
            error.contains("more than once"),
            "{values:?}: unexpected error: {error}"
        );
    }
}

#[test]
fn missing_flag_values_are_rejected() {
    for values in [
        vec!["match.jsonl", "--out"],
        vec!["match.jsonl", "--sample-rate"],
        vec!["match.jsonl", "--sample-rate", "--out", "replay.json"],
    ] {
        let error = parse_error(&values);
        assert!(
            error.contains("requires a value"),
            "{values:?}: unexpected error: {error}"
        );
    }
}

#[test]
fn invalid_sample_rates_are_rejected() {
    for value in ["0", "abc", "-5", "70000"] {
        let error = parse_error(&["match.jsonl", "--sample-rate", value]);
        assert!(
            error.contains("--sample-rate"),
            "{value}: unexpected error: {error}"
        );
    }
}
