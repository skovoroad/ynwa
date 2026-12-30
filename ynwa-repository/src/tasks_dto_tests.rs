use std::collections::BTreeMap;

use ynwa_fs_compiler::codegen::HandlerKind;
use ynwa_tasks::{PlayerTasks, Task};

use crate::dto::TasksTomlDto;

const HANDLERS: [&str; 7] = [
    "i_have_ball",
    "ball_is_free",
    "team_has_ball",
    "opponent_has_ball",
    "team_has_set_piece",
    "opponent_has_set_piece",
    "i_have_set_piece",
];

fn params(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs
        .iter()
        .map(|(name, value)| (name.to_string(), value.to_string()))
        .collect()
}

fn sample_player_tasks() -> PlayerTasks {
    PlayerTasks::new(5, |kind| match kind {
        HandlerKind::IHaveBall => Task::Templated {
            template_id: "press_or_attack".to_string(),
            params: params(&[("zone", "region A1:B2"), ("press_count", "5")]),
        },
        HandlerKind::BallIsFree => Task::Templated {
            template_id: "no_params".to_string(),
            params: BTreeMap::new(),
        },
        HandlerKind::TeamHasBall => Task::Templated {
            template_id: "explicit_empty".to_string(),
            params: BTreeMap::new(),
        },
        HandlerKind::OpponentHasBall => Task::InlineCode {
            code: String::new(),
        },
        HandlerKind::TeamHasSetPiece => Task::InlineCode {
            code: "decision: stop".to_string(),
        },
        HandlerKind::OpponentHasSetPiece => Task::InlineCode {
            code: "decision: run_to ball_position".to_string(),
        },
        HandlerKind::IHaveSetPiece => Task::Templated {
            template_id: "set_piece_default_kick".to_string(),
            params: params(&[("kick_power", "8")]),
        },
    })
}

fn valid_toml() -> String {
    HANDLERS
        .iter()
        .map(|handler| format!("{handler} = {{ kind = \"code\", code = \"decision: stop\" }}"))
        .collect::<Vec<_>>()
        .join("\n")
}

fn toml_with_entry(handler: &str, entry: &str) -> String {
    HANDLERS
        .iter()
        .map(|candidate| {
            if *candidate == handler {
                format!("{candidate} = {{ {entry} }}")
            } else {
                format!("{candidate} = {{ kind = \"code\", code = \"decision: stop\" }}")
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn round_trips_tasks_through_toml() {
    let tasks = sample_player_tasks();
    let dto = TasksTomlDto::from_player_tasks(&tasks);
    let text = toml::to_string(&dto).expect("serialize tasks");

    assert!(text.contains("kind = \"template\""), "toml: {text}");
    assert!(text.contains("kind = \"code\""), "toml: {text}");
    assert!(
        text.contains("[i_have_ball.params]"),
        "expected params table in toml: {text}"
    );
    let press_index = text.find("press_count").expect("press_count key");
    let zone_index = text.find("zone").expect("zone key");
    assert!(press_index < zone_index, "params must be sorted: {text}");
    assert!(
        !text.contains("[ball_is_free.params]"),
        "empty params must be omitted: {text}"
    );
    assert!(
        !text.contains("[team_has_ball.params]"),
        "empty params must be omitted: {text}"
    );
    assert!(
        text.contains("code = \"\""),
        "empty code must round-trip: {text}"
    );

    let parsed: TasksTomlDto = toml::from_str(&text).expect("deserialize tasks");
    assert_eq!(parsed.into_player_tasks(5), tasks);
}

#[test]
fn deserializes_explicit_empty_params_and_omits_it_on_serialize() {
    let text = toml_with_entry(
        "team_has_ball",
        "kind = \"template\", template = \"press_or_attack\", params = {}",
    );
    let parsed: TasksTomlDto = toml::from_str(&text).expect("deserialize explicit empty params");
    let player = parsed.into_player_tasks(2);

    assert_eq!(
        player.task(HandlerKind::TeamHasBall),
        &Task::Templated {
            template_id: "press_or_attack".to_string(),
            params: BTreeMap::new(),
        }
    );

    let serialized =
        toml::to_string(&TasksTomlDto::from_player_tasks(&player)).expect("serialize tasks");
    assert!(
        !serialized.contains("[team_has_ball.params]"),
        "explicit empty params must be omitted: {serialized}"
    );
}

#[test]
fn rejects_missing_mandatory_handler_sections() {
    for missing in HANDLERS {
        let content = HANDLERS
            .iter()
            .filter(|handler| **handler != missing)
            .map(|handler| format!("{handler} = {{ kind = \"code\", code = \"decision: stop\" }}"))
            .collect::<Vec<_>>()
            .join("\n");
        assert!(
            toml::from_str::<TasksTomlDto>(&content).is_err(),
            "missing {missing} must be rejected"
        );
    }
}

#[test]
fn rejects_unknown_kinds_and_missing_variant_fields() {
    let cases = [
        (
            "unknown kind",
            "i_have_ball",
            "kind = \"mystery\", code = \"decision: stop\"",
        ),
        (
            "missing kind",
            "i_have_ball",
            "template = \"press_or_attack\", params = {}",
        ),
        (
            "template missing template field",
            "i_have_ball",
            "kind = \"template\", params = { press_count = \"5\" }",
        ),
        ("code missing code field", "i_have_ball", "kind = \"code\""),
    ];

    for (label, handler, entry) in cases {
        let content = toml_with_entry(handler, entry);
        assert!(
            toml::from_str::<TasksTomlDto>(&content).is_err(),
            "{label} must be rejected"
        );
    }
}

#[test]
fn rejects_unknown_fields_and_extra_sections() {
    let cases = [
        (
            "unknown code field",
            toml_with_entry(
                "i_have_ball",
                "kind = \"code\", code = \"decision: stop\", extra = 1",
            ),
        ),
        (
            "unknown template field",
            toml_with_entry(
                "ball_is_free",
                "kind = \"template\", template = \"press_or_attack\", extra = \"1\"",
            ),
        ),
        (
            "extra top-level section",
            format!(
                "{}\nextra_section = {{ kind = \"code\", code = \"decision: stop\" }}",
                valid_toml()
            ),
        ),
        ("valid baseline", valid_toml()),
    ];

    for (label, content) in &cases[..3] {
        assert!(
            toml::from_str::<TasksTomlDto>(content).is_err(),
            "{label} must be rejected"
        );
    }
    assert!(
        toml::from_str::<TasksTomlDto>(&cases[3].1).is_ok(),
        "baseline must parse"
    );
}
