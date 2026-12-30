use std::collections::{BTreeMap, HashMap};

use ynwa_fs_compiler::codegen::HandlerKind;
use ynwa_fs_compiler::diagnostics::{Diagnostic, DiagnosticKind, Position, Span};
use ynwa_fs_compiler::registry::StdlibRegistry;
use ynwa_fs_compiler::sema::{AnalysisConfig, GridDimensions};

use crate::compile::{
    compile_partial_team, compile_team, validate_inline_code, validate_template, RosterError,
    TeamTaskDiagnostic, TemplateValidationError,
};
use crate::model::{PlayerTasks, Task, TaskGroup, TaskTemplate, TeamTasks};

fn config() -> AnalysisConfig {
    config_with_grid(26, 40)
}

fn config_with_grid(columns: u32, rows: u32) -> AnalysisConfig {
    AnalysisConfig {
        registry: StdlibRegistry::builtin(),
        grid: GridDimensions { columns, rows },
    }
}

fn template(name: &str, description: &str, code: &str) -> TaskTemplate {
    TaskTemplate {
        id: "test".to_string(),
        name: name.to_string(),
        group: TaskGroup::Play,
        description: description.to_string(),
        code: code.to_string(),
    }
}

fn diagnostic_codes(diagnostics: &[Diagnostic]) -> Vec<&'static str> {
    diagnostics
        .iter()
        .map(|diagnostic| diagnostic.kind.code())
        .collect()
}

fn template_error_codes(errors: &[TemplateValidationError]) -> Vec<&'static str> {
    errors
        .iter()
        .map(|error| match error {
            TemplateValidationError::BlankName => "blank_name",
            TemplateValidationError::Compiler(diagnostic) => diagnostic.kind.code(),
        })
        .collect()
}

fn compiler_diagnostics(errors: &[TemplateValidationError]) -> Vec<&Diagnostic> {
    errors
        .iter()
        .filter_map(|error| match error {
            TemplateValidationError::BlankName => None,
            TemplateValidationError::Compiler(diagnostic) => Some(diagnostic),
        })
        .collect()
}

fn assert_zeroed(span: Span) {
    assert_eq!(span.start, Position::new(0, 0, 0), "start must be zeroed");
    assert_eq!(span.end, Position::new(0, 0, 0), "end must be zeroed");
}

#[test]
fn player_tasks_store_all_seven_handlers_independently() {
    let tasks = PlayerTasks::new(5, |kind| Task::InlineCode {
        code: kind.as_str().to_string(),
    });

    assert_eq!(tasks.number(), 5);
    for kind in HandlerKind::ALL {
        assert_eq!(
            tasks.task(kind),
            &Task::InlineCode {
                code: kind.as_str().to_string(),
            },
            "handler {}",
            kind.as_str()
        );
    }
}

#[test]
fn player_tasks_support_templated_entries() {
    let mut params = BTreeMap::new();
    params.insert("press_count".to_string(), "5".to_string());
    let tasks = PlayerTasks::new(9, |kind| {
        if kind == HandlerKind::IHaveBall {
            Task::Templated {
                template_id: "press_or_attack".to_string(),
                params: params.clone(),
            }
        } else {
            Task::InlineCode {
                code: "decision: stop".to_string(),
            }
        }
    });

    assert_eq!(
        tasks.task(HandlerKind::IHaveBall),
        &Task::Templated {
            template_id: "press_or_attack".to_string(),
            params,
        }
    );
    assert_eq!(
        tasks.task(HandlerKind::BallIsFree),
        &Task::InlineCode {
            code: "decision: stop".to_string(),
        }
    );
}

#[test]
fn validates_template_with_parameters_and_references() {
    let template = template(
        "Press or attack",
        "Press within {let press_count = 3} of the ball.",
        "if is_among_closest_to_ball(count = press_count) then\n    decision: chase_ball\nend if\ndecision: run_to attack_position",
    );

    let warnings = validate_template(&template, &config()).expect("template must be valid");
    assert!(warnings.is_empty(), "unexpected warnings: {warnings:?}");
}

#[test]
fn validates_template_with_empty_code() {
    let template = template("Empty", "", "");
    let warnings = validate_template(&template, &config()).expect("empty code is allowed");
    assert!(warnings.is_empty(), "unexpected warnings: {warnings:?}");
}

#[test]
fn rejects_blank_name_even_when_code_only_has_warnings() {
    for name in ["", "   ", "\t\n"] {
        let template = template(name, "", "let unused = 5\ndecision: stop");
        let errors = validate_template(&template, &config()).expect_err("blank name must fail");
        assert_eq!(
            errors,
            vec![TemplateValidationError::BlankName],
            "name {name:?}"
        );
    }
}

#[test]
fn collects_blank_name_alongside_code_error() {
    let template = template("  ", "", "decision: bogus_action");
    let errors = validate_template(&template, &config()).expect_err("blank name and code fail");

    assert_eq!(
        template_error_codes(&errors),
        vec!["blank_name", "unknown_action"]
    );
    assert!(matches!(errors[0], TemplateValidationError::BlankName));
}

#[test]
fn compensates_syntax_error_in_code() {
    let template = template(
        "Syntax error",
        "{let x = 1}",
        "let y = 1\ndecision: stop\nend if",
    );
    let errors = validate_template(&template, &config()).expect_err("syntax error must fail");
    let diagnostics = compiler_diagnostics(&errors);
    assert_eq!(diagnostics.len(), 1, "errors: {errors:?}");
    let span = diagnostics[0].span;
    assert_eq!(span.start, Position::new(25, 3, 1));
}

#[test]
fn compensates_multiple_semantic_errors_in_code() {
    let template = template(
        "Semantic errors",
        "{let x = 1}",
        "let a = nope1\nlet b = nope2\ndecision: stop",
    );
    let errors = validate_template(&template, &config()).expect_err("semantic errors must fail");
    let diagnostics = compiler_diagnostics(&errors);
    assert_eq!(
        template_error_codes(&errors),
        vec!["unknown_identifier", "unknown_identifier"]
    );
    assert_eq!(diagnostics[0].span.start, Position::new(8, 1, 9));
    assert_eq!(diagnostics[1].span.start, Position::new(22, 2, 9));
}

#[test]
fn syntax_error_in_prefix_has_zeroed_span() {
    let template = template("Prefix syntax", "{let x = @}", "decision: stop");
    let errors = validate_template(&template, &config()).expect_err("prefix syntax must fail");
    assert_eq!(template_error_codes(&errors), vec!["unexpected_character"]);
    let diagnostics = compiler_diagnostics(&errors);
    assert_zeroed(diagnostics[0].span);
}

#[test]
fn stdlib_conflict_in_prefix_has_zeroed_span() {
    let template = template("Prefix conflict", "{let distance = 5}", "decision: stop");
    let errors = validate_template(&template, &config()).expect_err("prefix conflict must fail");
    assert_eq!(
        template_error_codes(&errors),
        vec!["name_conflicts_with_stdlib"]
    );
    let diagnostics = compiler_diagnostics(&errors);
    assert_zeroed(diagnostics[0].span);
}

#[test]
fn duplicate_parameter_in_prefix_has_zeroed_span() {
    let template = template(
        "Prefix duplicate",
        "{let x = 1} and {let x = 2}",
        "decision: stop",
    );
    let errors = validate_template(&template, &config()).expect_err("duplicate prop must fail");
    assert_eq!(template_error_codes(&errors), vec!["duplicate_variable"]);
    let diagnostics = compiler_diagnostics(&errors);
    assert_zeroed(diagnostics[0].span);
}

#[test]
fn preserves_shifted_warning_in_code() {
    let template = template(
        "Code warning",
        "{let press_count = 3}",
        "let unused = 5\nif is_among_closest_to_ball(count = press_count) then\n    decision: chase_ball\nend if\ndecision: run_to attack_position",
    );
    let warnings = validate_template(&template, &config()).expect("template must succeed");
    assert_eq!(diagnostic_codes(&warnings), vec!["unused_variable"]);
    assert_eq!(warnings[0].span.start.line, 1);
    assert_ne!(warnings[0].span.start, Position::new(0, 0, 0));
}

#[test]
fn preserves_prefix_warning_with_zeroed_span() {
    let template = template("Prefix warning", "{let unused_param = 3}", "decision: stop");
    let warnings = validate_template(&template, &config()).expect("template must succeed");
    assert_eq!(diagnostic_codes(&warnings), vec!["unused_variable"]);
    assert_zeroed(warnings[0].span);
}

#[test]
fn forwards_grid_dimensions_to_compiler() {
    let template = template(
        "Grid region",
        "{let zone = region A1:B20}",
        "decision: run_to zone",
    );
    let warnings = validate_template(&template, &config()).expect("valid on 26x40");
    assert!(warnings.is_empty(), "unexpected warnings: {warnings:?}");

    let errors = validate_template(&template, &config_with_grid(10, 10))
        .expect_err("B20 must be out of bounds on 10x10");
    assert_eq!(template_error_codes(&errors), vec!["region_out_of_bounds"]);
    let diagnostics = compiler_diagnostics(&errors);
    assert_zeroed(diagnostics[0].span);
}

#[test]
fn template_validation_error_display_formats_every_variant() {
    assert_eq!(
        TemplateValidationError::BlankName.to_string(),
        "template name must not be blank"
    );

    let diagnostic = Diagnostic::error(
        Span::new(Position::new(0, 0, 0), Position::new(0, 0, 0)),
        DiagnosticKind::UnreachableCode,
    );
    let error = TemplateValidationError::Compiler(diagnostic.clone());
    assert_eq!(error.to_string(), diagnostic.to_string());
}

#[test]
fn inline_code_accepts_valid_and_empty_code() {
    for code in ["decision: stop", ""] {
        let warnings = validate_inline_code(code, &config(), None).expect("code must be valid");
        assert!(warnings.is_empty(), "code {code:?}: warnings {warnings:?}");
    }
}

#[test]
fn inline_code_reports_self_in_teammates_when_player_matches() {
    let code = "for p in teammates[7, 9] do\n    decision: pass_to p\nend for";

    let warnings = validate_inline_code(code, &config(), Some(7)).expect("code must be valid");
    assert_eq!(diagnostic_codes(&warnings), vec!["self_in_teammates_list"]);

    let warnings = validate_inline_code(code, &config(), None).expect("code must be valid");
    assert!(warnings.is_empty(), "unexpected warnings: {warnings:?}");
}

#[test]
fn inline_code_reports_syntax_and_multiple_semantic_errors() {
    let syntax = validate_inline_code("if true then\ndecision: stop\nend for", &config(), None)
        .expect_err("syntax error must fail");
    assert_eq!(diagnostic_codes(&syntax), vec!["mismatched_end_keyword"]);

    let semantic = validate_inline_code("let a = nope1\nlet b = nope2", &config(), None)
        .expect_err("semantic errors must fail");
    assert_eq!(
        diagnostic_codes(&semantic),
        vec!["unknown_identifier", "unknown_identifier"]
    );
    assert_eq!(semantic[0].span.start.line, 1);
    assert_eq!(semantic[1].span.start.line, 2);
}

fn template_map(entries: &[(&str, TaskTemplate)]) -> HashMap<String, TaskTemplate> {
    entries
        .iter()
        .map(|(id, template)| (id.to_string(), template.clone()))
        .collect()
}

fn inline(code: &str) -> Task {
    Task::InlineCode {
        code: code.to_string(),
    }
}

fn templated(template_id: &str, params: &[(&str, &str)]) -> Task {
    Task::Templated {
        template_id: template_id.to_string(),
        params: params
            .iter()
            .map(|(name, value)| (name.to_string(), value.to_string()))
            .collect(),
    }
}

fn stop_player(number: u32) -> PlayerTasks {
    PlayerTasks::new(number, |_| inline("decision: stop"))
}

fn stop_team(numbers: &[u32]) -> TeamTasks {
    TeamTasks {
        players: numbers.iter().map(|&number| stop_player(number)).collect(),
    }
}

fn press_template() -> TaskTemplate {
    template(
        "Press or attack",
        "Press within {let press_count = 3} of the ball.",
        "if is_among_closest_to_ball(count = press_count) then\n    decision: chase_ball\nend if\ndecision: run_to attack_position",
    )
}

fn summarize(diagnostic: &TeamTaskDiagnostic) -> String {
    match diagnostic {
        TeamTaskDiagnostic::Roster(error) => {
            let detail = match error {
                RosterError::Empty => "empty".to_string(),
                RosterError::NumberOutOfRange { number }
                | RosterError::DuplicateNumber { number }
                | RosterError::MissingPlayer { number } => number.to_string(),
            };
            format!("roster:{}:{detail}", error.code())
        }
        TeamTaskDiagnostic::UnknownTemplate {
            location,
            template_id,
        } => format!(
            "unknown:{}:{}:{template_id}",
            location.player,
            location.handler.as_str()
        ),
        TeamTaskDiagnostic::Source {
            location,
            diagnostic,
        } => {
            let start = diagnostic.span.start;
            format!(
                "source:{}:{}:{}:{}:{}:{}",
                location.player,
                location.handler.as_str(),
                diagnostic.kind.code(),
                start.offset,
                start.line,
                start.col
            )
        }
    }
}

#[test]
fn compiles_full_team_of_mixed_templated_and_inline_tasks() {
    let templates = template_map(&[("press_or_attack", press_template())]);
    let mut players: Vec<PlayerTasks> = (1..=11).map(stop_player).collect();
    players[0] = PlayerTasks::new(1, |kind| match kind {
        HandlerKind::IHaveBall => templated("press_or_attack", &[("press_count", "5")]),
        HandlerKind::BallIsFree => inline("decision: run_to attack_position"),
        _ => inline("decision: stop"),
    });
    players[1] = PlayerTasks::new(2, |kind| match kind {
        HandlerKind::IHaveBall => templated("press_or_attack", &[]),
        _ => inline("decision: stop"),
    });
    let team = TeamTasks { players };

    let (compiled, warnings) = compile_team(&team, &templates, &config()).expect("team compiles");
    assert!(warnings.is_empty(), "unexpected warnings: {warnings:?}");

    let numbers: Vec<u32> = compiled
        .player_scripts
        .iter()
        .map(|player| player.number)
        .collect();
    assert_eq!(numbers, (1..=11).collect::<Vec<_>>());

    for player in &compiled.player_scripts {
        for kind in HandlerKind::ALL {
            assert!(
                player
                    .script
                    .contains(&format!("function {}()", kind.as_str())),
                "player {} missing handler {}()",
                player.number,
                kind.as_str()
            );
        }
    }

    assert!(compiled.player_scripts[0]
        .script
        .contains("local _fs_v_press_count = 5"));
    assert!(compiled.player_scripts[1]
        .script
        .contains("local _fs_v_press_count = 3"));
}

#[test]
fn compiles_partial_rosters_of_one_to_eleven_players() {
    let templates = HashMap::new();
    for count in 1..=11 {
        let numbers: Vec<u32> = (1..=count).collect();
        let team = stop_team(&numbers);

        let (compiled, warnings) =
            compile_partial_team(&team, &templates, &config()).expect("partial team compiles");
        assert!(warnings.is_empty(), "count {count}: warnings {warnings:?}");
        assert_eq!(
            compiled
                .player_scripts
                .iter()
                .map(|player| player.number)
                .collect::<Vec<_>>(),
            numbers,
            "count {count}"
        );
    }

    let team = stop_team(&[7, 3]);
    let (compiled, warnings) =
        compile_partial_team(&team, &templates, &config()).expect("partial team compiles");
    assert!(warnings.is_empty(), "unexpected warnings: {warnings:?}");
    assert_eq!(
        compiled
            .player_scripts
            .iter()
            .map(|player| player.number)
            .collect::<Vec<_>>(),
        vec![3, 7]
    );
}

#[test]
fn sorts_unsorted_team_input_deterministically() {
    let templates = HashMap::new();
    let unsorted = stop_team(&[11, 3, 7, 1, 9, 2, 5, 4, 6, 8, 10]);
    let sorted = stop_team(&(1..=11).collect::<Vec<_>>());

    let (unsorted_compiled, _) =
        compile_team(&unsorted, &templates, &config()).expect("team compiles");
    let (sorted_compiled, _) = compile_team(&sorted, &templates, &config()).expect("team compiles");
    assert_eq!(unsorted_compiled, sorted_compiled);
    assert_eq!(
        unsorted_compiled
            .player_scripts
            .iter()
            .map(|player| player.number)
            .collect::<Vec<_>>(),
        (1..=11).collect::<Vec<_>>()
    );

    let first = compile_partial_team(&stop_team(&[12, 0]), &templates, &config())
        .expect_err("out of range roster must fail");
    let second = compile_partial_team(&stop_team(&[0, 12]), &templates, &config())
        .expect_err("out of range roster must fail");
    assert_eq!(first, second);
    assert_eq!(
        first.iter().map(summarize).collect::<Vec<_>>(),
        vec![
            "roster:player_number_out_of_range:0",
            "roster:player_number_out_of_range:12",
        ]
    );
}

#[test]
fn roster_error_codes_and_display() {
    let cases = [
        (
            RosterError::Empty,
            "empty_team_roster",
            "team roster must contain at least one player",
        ),
        (
            RosterError::NumberOutOfRange { number: 0 },
            "player_number_out_of_range",
            "player number 0 is outside the range 1..11",
        ),
        (
            RosterError::DuplicateNumber { number: 4 },
            "duplicate_player_number",
            "duplicate player number 4 in team roster",
        ),
        (
            RosterError::MissingPlayer { number: 8 },
            "missing_player",
            "team roster is missing player number 8",
        ),
    ];

    for (error, code, message) in cases {
        assert_eq!(error.code(), code);
        assert_eq!(error.to_string(), message);
    }
}

#[test]
fn reports_each_roster_error_variant() {
    let templates = HashMap::new();

    let empty =
        compile_team(&stop_team(&[]), &templates, &config()).expect_err("empty roster must fail");
    assert_eq!(empty, vec![TeamTaskDiagnostic::Roster(RosterError::Empty)]);

    let out_of_range = compile_partial_team(&stop_team(&[0, 12]), &templates, &config())
        .expect_err("out of range roster must fail");
    assert_eq!(
        out_of_range,
        vec![
            TeamTaskDiagnostic::Roster(RosterError::NumberOutOfRange { number: 0 }),
            TeamTaskDiagnostic::Roster(RosterError::NumberOutOfRange { number: 12 }),
        ]
    );

    let duplicate = compile_partial_team(&stop_team(&[4, 4]), &templates, &config())
        .expect_err("duplicate roster must fail");
    assert_eq!(
        duplicate,
        vec![TeamTaskDiagnostic::Roster(RosterError::DuplicateNumber {
            number: 4,
        })]
    );

    let missing = compile_team(
        &stop_team(&[1, 2, 3, 4, 5, 6, 8, 9, 10, 11]),
        &templates,
        &config(),
    )
    .expect_err("missing player must fail");
    assert_eq!(
        missing,
        vec![TeamTaskDiagnostic::Roster(RosterError::MissingPlayer {
            number: 7,
        })]
    );
}

fn broken_override_player(number: u32) -> PlayerTasks {
    PlayerTasks::new(number, |kind| match kind {
        HandlerKind::IHaveBall => templated("press_or_attack", &[("press_count", ")")]),
        _ => inline("decision: stop"),
    })
}

fn combined_error_team() -> TeamTasks {
    let player_one = PlayerTasks::new(1, |kind| match kind {
        HandlerKind::IHaveBall => templated("missing_template", &[]),
        HandlerKind::BallIsFree => templated("press_or_attack", &[("press_count", "nope")]),
        HandlerKind::TeamHasBall => templated("press_or_attack", &[("press_count", "")]),
        HandlerKind::IHaveSetPiece => inline("let unused = 5\ndecision: stop"),
        _ => inline("decision: stop"),
    });
    TeamTasks {
        players: vec![
            stop_player(12),
            broken_override_player(2),
            player_one,
            broken_override_player(2),
            stop_player(3),
            stop_player(4),
            stop_player(5),
            stop_player(6),
            stop_player(7),
            stop_player(8),
        ],
    }
}

#[test]
fn collects_roster_unknown_template_and_compiler_errors_deterministically() {
    let templates = template_map(&[("press_or_attack", press_template())]);
    let team = combined_error_team();
    let errors = compile_team(&team, &templates, &config()).expect_err("team must fail");

    assert_eq!(
        errors.iter().map(summarize).collect::<Vec<_>>(),
        vec![
            "roster:player_number_out_of_range:12",
            "roster:duplicate_player_number:2",
            "roster:missing_player:9",
            "roster:missing_player:10",
            "roster:missing_player:11",
            "unknown:1:i_have_ball:missing_template",
            "source:1:ball_is_free:unknown_identifier:0:0:0",
            "source:1:team_has_ball:unexpected_token:0:1:1",
            "source:2:i_have_ball:unexpected_token:0:0:0",
            "source:2:i_have_ball:unexpected_token:0:0:0",
        ]
    );
    assert!(
        !errors
            .iter()
            .map(summarize)
            .any(|summary| summary.contains("unused_variable")),
        "warnings must not leak into Err: {errors:?}"
    );

    let mut reversed_team = team;
    reversed_team.players.reverse();
    let reversed_errors =
        compile_team(&reversed_team, &templates, &config()).expect_err("team must fail");
    assert_eq!(errors, reversed_errors);
}

#[test]
fn preserves_code_prefix_and_self_in_teammates_warnings_in_ok() {
    let templates = template_map(&[
        (
            "unused_param_template",
            template(
                "Unused parameter",
                "{let unused_param = 3}",
                "decision: stop",
            ),
        ),
        (
            "teammates_template",
            template(
                "Pass to teammates",
                "",
                "for p in teammates[2, 3] do\n    decision: pass_to p\nend for",
            ),
        ),
    ]);
    let mut players: Vec<PlayerTasks> = (1..=11).rev().map(stop_player).collect();
    let player_two = PlayerTasks::new(2, |kind| match kind {
        HandlerKind::IHaveBall => inline("let unused = 5\ndecision: stop"),
        HandlerKind::BallIsFree => templated("unused_param_template", &[]),
        HandlerKind::TeamHasBall => templated("teammates_template", &[]),
        _ => inline("decision: stop"),
    });
    let position = players
        .iter()
        .position(|player| player.number() == 2)
        .expect("player two exists");
    players[position] = player_two;
    let team = TeamTasks { players };

    let (compiled, warnings) = compile_team(&team, &templates, &config()).expect("team compiles");
    assert_eq!(compiled.player_scripts.len(), 11);
    assert_eq!(
        warnings
            .iter()
            .map(|warning| match warning {
                TeamTaskDiagnostic::Source {
                    location,
                    diagnostic,
                } => format!(
                    "{}:{}:{}",
                    location.player,
                    location.handler.as_str(),
                    diagnostic.kind.code()
                ),
                other => panic!("unexpected warning: {other:?}"),
            })
            .collect::<Vec<_>>(),
        vec![
            "2:i_have_ball:unused_variable",
            "2:ball_is_free:unused_variable",
            "2:team_has_ball:self_in_teammates_list",
        ]
    );

    match &warnings[1] {
        TeamTaskDiagnostic::Source { diagnostic, .. } => assert_zeroed(diagnostic.span),
        other => panic!("unexpected warning: {other:?}"),
    }
    match &warnings[2] {
        TeamTaskDiagnostic::Source { diagnostic, .. } => {
            assert_eq!(diagnostic.span.start.line, 1);
        }
        other => panic!("unexpected warning: {other:?}"),
    }
}
