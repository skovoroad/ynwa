use crate::codegen::HandlerKind;
use crate::diagnostics::{DiagnosticKind, Severity};
use crate::registry::StdlibRegistry;
use crate::sema::{AnalysisConfig, GridDimensions};
use crate::team::{
    assemble_team, PlayerSource, TeamDiagnostic, TeamDiagnosticLocation, TeamSource,
};

fn config() -> AnalysisConfig {
    AnalysisConfig {
        registry: StdlibRegistry::builtin(),
        grid: GridDimensions {
            columns: 26,
            rows: 40,
        },
    }
}

fn uniform(body: &str) -> PlayerSource {
    PlayerSource::new(|_| body.to_string())
}

fn player_with(kind: HandlerKind, body: &str) -> PlayerSource {
    PlayerSource::new(|candidate| {
        if candidate == kind {
            body.to_string()
        } else {
            "decision: stop".to_string()
        }
    })
}

fn team(preamble: &str, handler_body: &str) -> TeamSource {
    TeamSource {
        preamble: preamble.to_string(),
        players: std::array::from_fn(|_| uniform(handler_body)),
    }
}

fn codes(diagnostics: &[TeamDiagnostic]) -> Vec<&'static str> {
    diagnostics
        .iter()
        .map(|diagnostic| diagnostic.diagnostic.kind.code())
        .collect()
}

#[test]
fn valid_team_assembles_preamble_and_all_player_scripts() {
    let source = team(
        "let zone = region A1:B2\n\
         block main\n\
         use attack\n\
         decision: stop\n\
         end block\n\
         block attack\n\
         decision: run_to zone\n\
         end block\n",
        "use main",
    );

    let (compiled, warnings) = assemble_team(&source, &config()).expect("team must assemble");
    assert!(warnings.is_empty(), "unexpected warnings: {warnings:?}");

    assert!(compiled.preamble_lua.contains("_fs_c_zone"));
    assert!(compiled.preamble_lua.contains("_fs_blk_main"));
    assert!(compiled.preamble_lua.contains("_fs_blk_attack"));

    for script in &compiled.player_scripts {
        for kind in HandlerKind::ALL {
            assert!(
                script.contains(&format!("function {}()", kind.as_str())),
                "missing handler {}() in player script",
                kind.as_str()
            );
        }
    }
}

#[test]
fn preamble_errors_short_circuit_without_checking_handlers() {
    let broken_handler = "decision: no_such_action";
    let cases = [
        // Syntax error: unterminated string literal.
        ("let s = \"unterminated", 1),
        // Semantic error: use of an undeclared block.
        ("block a\nuse missing\nend block\n", 1),
    ];

    for (preamble, expected_len) in cases {
        let source = team(preamble, broken_handler);
        let err = assemble_team(&source, &config()).expect_err("preamble must short-circuit");
        assert_eq!(err.len(), expected_len, "preamble: {preamble:?}");
        for diagnostic in &err {
            assert_eq!(diagnostic.location, TeamDiagnosticLocation::Preamble);
            assert_eq!(diagnostic.diagnostic.severity, Severity::Error);
        }
    }
}

#[test]
fn handler_errors_are_collected_and_grouped_in_order() {
    let mut players: [PlayerSource; 11] = std::array::from_fn(|_| uniform("decision: stop"));

    // Warning-only handler: its warning must not leak into Err.
    players[0] = player_with(HandlerKind::IHaveBall, "let unused = 5\ndecision: stop");
    // Player 2, i_have_ball: syntax error.
    players[1] = player_with(HandlerKind::IHaveBall, "if true then\ndecision: stop\n");
    // Player 9, ball_is_free: semantic error.
    players[8] = player_with(HandlerKind::BallIsFree, "decision: bogus_action");
    // Player 11, i_have_set_piece: semantic error.
    players[10] = player_with(HandlerKind::IHaveSetPiece, "let n = 1 + true");

    let source = TeamSource {
        preamble: String::new(),
        players,
    };
    let err = assemble_team(&source, &config()).expect_err("handlers must fail");

    let expected = [
        (2u32, HandlerKind::IHaveBall),
        (9, HandlerKind::BallIsFree),
        (11, HandlerKind::IHaveSetPiece),
    ];
    assert_eq!(err.len(), expected.len(), "diagnostics: {err:?}");
    for (diagnostic, (player, kind)) in err.iter().zip(expected) {
        assert_eq!(
            diagnostic.location,
            TeamDiagnosticLocation::Handler {
                player,
                handler: kind
            }
        );
        assert_eq!(diagnostic.diagnostic.severity, Severity::Error);
    }
}

#[test]
fn cross_team_warnings_cover_unused_symbols_and_retained_warnings() {
    let preamble = "let reachable_const = 5\n\
                    let unused_const = 6\n\
                    block entry\n\
                    let local_only = reachable_const\n\
                    use inner\n\
                    decision: stop\n\
                    end block\n\
                    block inner\n\
                    decision: stop\n\
                    end block\n\
                    block dead_a\n\
                    use dead_b\n\
                    decision: stop\n\
                    end block\n\
                    block dead_b\n\
                    decision: stop\n\
                    end block\n\
                    block unused_block\n\
                    decision: stop\n\
                    end block\n";

    let mut players: [PlayerSource; 11] = std::array::from_fn(|_| uniform("use entry"));
    players[2] = player_with(
        HandlerKind::IHaveBall,
        "for p in teammates[3] do\n\
         if p == teammate 3 then\n\
         decision: stop\n\
         end if\n\
         end for",
    );

    let source = TeamSource {
        preamble: preamble.to_string(),
        players,
    };
    let (_, warnings) = assemble_team(&source, &config()).expect("team must compile");

    assert_eq!(
        codes(&warnings),
        [
            "unused_variable",
            "self_in_teammates_list",
            "unused_preamble_constant",
            "unused_preamble_block",
            "unused_preamble_block",
            "unused_preamble_block",
        ]
    );

    let unused_names: Vec<&str> = warnings
        .iter()
        .filter_map(|diagnostic| match &diagnostic.diagnostic.kind {
            DiagnosticKind::UnusedPreambleBlock { name } => Some(name.as_str()),
            DiagnosticKind::UnusedPreambleConstant { name } => Some(name.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(
        unused_names,
        ["unused_const", "dead_a", "dead_b", "unused_block"]
    );
}

#[test]
fn nested_references_in_reachable_blocks_are_never_reported_unused() {
    let preamble = "let c_set = 5\n\
                    let c_unary = 5\n\
                    let c_call = 5\n\
                    let c_cond = 5\n\
                    let c_cond2 = 5\n\
                    let c_where = 5\n\
                    let c_reason = \"because\"\n\
                    block root\n\
                    let x = 0\n\
                    set x = c_set\n\
                    let neg = -c_unary\n\
                    let ahead = position_ahead(pos = my_position, dist = c_call)\n\
                    if c_cond == 5 then\n\
                    use branch_if\n\
                    else if c_cond2 == 5 then\n\
                    use branch_elseif\n\
                    else\n\
                    use branch_else\n\
                    end if\n\
                    for p in teammates[...] where c_where == 5 do\n\
                    use branch_for\n\
                    end for\n\
                    decision: stop because c_reason\n\
                    end block\n\
                    block branch_if\n\
                    end block\n\
                    block branch_elseif\n\
                    end block\n\
                    block branch_else\n\
                    end block\n\
                    block branch_for\n\
                    end block\n";

    let source = team(preamble, "use root");
    let (_, warnings) = assemble_team(&source, &config()).expect("team must compile");

    let unused: Vec<&TeamDiagnostic> = warnings
        .iter()
        .filter(|diagnostic| {
            matches!(
                &diagnostic.diagnostic.kind,
                DiagnosticKind::UnusedPreambleBlock { .. }
                    | DiagnosticKind::UnusedPreambleConstant { .. }
            )
        })
        .collect();
    assert!(unused.is_empty(), "unexpected unused symbols: {unused:?}");
}
