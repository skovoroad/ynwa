// Integration tests: compiled FootballScript executes end-to-end in the Lua VM.

use std::collections::HashMap;

use ynwa_core::game::{Decision, DecisionTarget, GameStage, PlayerDef, REGION_START_POSITION};
use ynwa_core::region::GridCell;
use ynwa_core::systems::decision::{DecisionMaker, ScriptedDecisionMaker};
use ynwa_core::team::Team;
use ynwa_fs_compiler::codegen::{emit_handler, emit_preamble, HandlerKind};
use ynwa_fs_compiler::diagnostics::{Position, Span};
use ynwa_fs_compiler::ir::{
    CheckedDecisionStmt, CheckedExpr, CheckedExprKind, CheckedHandler, CheckedPreamble, CheckedStmt,
};
use ynwa_fs_compiler::parser::parse;
use ynwa_fs_compiler::registry::StdlibRegistry;
use ynwa_fs_compiler::sema::{check_handler, check_preamble, AnalysisConfig, GridDimensions};
use ynwa_fs_compiler::types::Type;
use ynwa_script_tests::create_test_game_with_all_preambles_and_stage;

fn span() -> Span {
    Span::new(Position::new(0, 1, 1), Position::new(0, 1, 1))
}

fn config() -> AnalysisConfig {
    AnalysisConfig {
        registry: StdlibRegistry::builtin(),
        grid: GridDimensions {
            columns: 26,
            rows: 40,
        },
    }
}

/// Compiles a preamble and one handler into a standalone Lua chunk.
fn compile(preamble_src: &str, handler_src: &str, kind: HandlerKind) -> String {
    let preamble = if preamble_src.is_empty() {
        CheckedPreamble::empty()
    } else {
        check_preamble(
            &parse(preamble_src).expect("preamble must parse"),
            &config(),
        )
        .expect("preamble must check")
        .0
    };
    let handler = check_handler(
        &parse(handler_src).expect("handler must parse"),
        &preamble,
        &config(),
        Some(1),
    )
    .expect("handler must check")
    .0;

    format!(
        "{}{}",
        emit_preamble(&preamble),
        emit_handler(kind, &handler)
    )
}

fn player(team: Team, number: u32, script: &str) -> PlayerDef {
    let field = ynwa_football::field_builder::create_football_field();
    let grid_dims = field.grid_dimensions();
    let start_region = grid_dims
        .create_region(GridCell::new(1, 1).unwrap(), GridCell::new(2, 2).unwrap())
        .unwrap();
    PlayerDef::new(
        team,
        number,
        format!("Player {team:?} {number}"),
        script.to_string(),
        HashMap::from([(REGION_START_POSITION.to_string(), start_region)]),
    )
}

/// Runs `script` for player 0 (Team A #1) in the `i_have_ball` state.
fn run_i_have_ball(script: &str) -> (Decision, Option<String>) {
    let players = vec![
        player(Team::A, 1, script),
        player(Team::A, 2, script),
        player(Team::B, 1, script),
    ];
    let mut game = create_test_game_with_all_preambles_and_stage(players, GameStage::Play);
    game.state.ball_state.possessed_by = Some(0);
    game.state.ball_state.last_possessing_team = Some(Team::A);

    let mut maker = ScriptedDecisionMaker::new(&game).expect("decision maker");
    maker
        .make_decision(&game, 0)
        .expect("compiled handler must execute without a Lua error")
}

#[test]
fn preamble_string_constant_feeds_a_because_reason() {
    let script = compile(
        "let phrase = \"from-constant\"\n",
        "decision: stop because phrase",
        HandlerKind::IHaveBall,
    );

    let (decision, reason) = run_i_have_ball(&script);
    assert_eq!(decision, Decision::Stop);
    assert_eq!(reason.as_deref(), Some("from-constant"));
}

#[test]
fn teammates_constant_excludes_the_current_player() {
    let script = compile(
        "let squad = teammates[...]\n",
        "let count = 0\n\
         for p in squad do\n\
         set count = count + 1\n\
         end for\n\
         if count == 1 then\n\
         decision: stop because \"excluded-me\"\n\
         else\n\
         decision: stop because \"included-me\"\n\
         end if\n",
        HandlerKind::IHaveBall,
    );

    let (decision, reason) = run_i_have_ball(&script);
    assert_eq!(decision, Decision::Stop);
    assert_eq!(reason.as_deref(), Some("excluded-me"));
}

#[test]
fn number_constant_and_arithmetic_lower_and_evaluate() {
    let script = compile(
        "let ten = 10\n",
        "let n = ten + 5\n\
         if n == 15 then\n\
         decision: stop because \"fifteen\"\n\
         else\n\
         decision: stop because \"wrong\"\n\
         end if\n",
        HandlerKind::IHaveBall,
    );

    let (decision, reason) = run_i_have_ball(&script);
    assert_eq!(decision, Decision::Stop);
    assert_eq!(reason.as_deref(), Some("fifteen"));
}

#[test]
fn region_constant_lowers_to_a_region_run_decision() {
    let script = compile(
        "let zone = region A1:B2\n",
        "decision: run_to zone",
        HandlerKind::IHaveBall,
    );

    let (decision, reason) = run_i_have_ball(&script);
    assert!(
        matches!(decision, Decision::Run(DecisionTarget::Region(_))),
        "expected a region run, got {decision:?}"
    );
    assert_eq!(reason.as_deref(), Some("run_to_region:A1-B2"));
}

#[test]
fn forward_use_propagates_an_early_decision() {
    let script = compile(
        "block main\n\
         use attack\n\
         decision: stop because \"late\"\n\
         end block\n\
         block attack\n\
         decision: stop because \"early\"\n\
         end block\n",
        "use main",
        HandlerKind::IHaveBall,
    );

    let (decision, reason) = run_i_have_ball(&script);
    assert_eq!(decision, Decision::Stop);
    assert_eq!(reason.as_deref(), Some("early"));
}

#[test]
fn for_with_where_and_order_by_executes() {
    let script = compile(
        "",
        "let count = 0\n\
         for p in teammates[...] where p == teammate 2 order by distance_to_me do\n\
         set count = count + 1\n\
         end for\n\
         if count == 1 then\n\
         decision: stop because \"found-2\"\n\
         else\n\
         decision: stop because \"missing-2\"\n\
         end if\n",
        HandlerKind::IHaveBall,
    );

    let (decision, reason) = run_i_have_ball(&script);
    assert_eq!(decision, Decision::Stop);
    assert_eq!(reason.as_deref(), Some("found-2"));
}

#[test]
fn equality_and_inequality_work_across_all_types() {
    let script = compile(
        "",
        "if true == true and \"a\" == \"a\" and 1 == 1 and my_position == my_position and teammate 2 == teammate 2 and teammates[2] == teammates[2] and region A1:B2 == region A1:B2 and true != false and \"a\" != \"b\" and 1 != 2 and teammate 2 != teammate 3 and teammates[2] != teammates[3] and region A1:B2 != region A1:B3 and my_position != position_ahead(pos = my_position, dist = 1) then\n\
         decision: stop because \"all-types\"\n\
         else\n\
         decision: stop because \"type-mismatch\"\n\
         end if\n",
        HandlerKind::IHaveBall,
    );

    let (decision, reason) = run_i_have_ball(&script);
    assert_eq!(decision, Decision::Stop);
    assert_eq!(reason.as_deref(), Some("all-types"));
}

#[test]
fn double_negation_lowers_and_executes() {
    let script = compile(
        "",
        "let n = 5\n\
         let m = --n\n\
         if m == 5 then\n\
         decision: stop because \"double-neg\"\n\
         else\n\
         decision: stop because \"neg-wrong\"\n\
         end if\n",
        HandlerKind::IHaveBall,
    );

    let (decision, reason) = run_i_have_ball(&script);
    assert_eq!(decision, Decision::Stop);
    assert_eq!(reason.as_deref(), Some("double-neg"));
}

#[test]
fn string_injection_payload_returns_the_literal_reason() {
    let payload = "\\\" .. os.exit() .. \\\"";
    let handler = CheckedHandler {
        body: vec![CheckedStmt::Decision(CheckedDecisionStmt {
            lua_fn: "stop".to_string(),
            arg: None,
            reason: Some(CheckedExpr {
                kind: CheckedExprKind::String(payload.to_string()),
                ty: Type::String,
                span: span(),
            }),
            span: span(),
        })],
    };

    let script = emit_handler(HandlerKind::IHaveBall, &handler);
    let (decision, reason) = run_i_have_ball(&script);

    assert_eq!(decision, Decision::Stop);
    assert_eq!(reason.as_deref(), Some(payload));
}

#[test]
fn fallthrough_handler_returns_stop_no_decision() {
    let script = compile("", "let x = 1\n", HandlerKind::IHaveBall);

    let (decision, reason) = run_i_have_ball(&script);
    assert_eq!(decision, Decision::Stop);
    assert_eq!(reason.as_deref(), Some("no decision"));
}
