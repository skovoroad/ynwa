use crate::codegen::HandlerKind;
use crate::diagnostics::{DiagnosticKind, Severity};
use crate::registry::StdlibRegistry;
use crate::sema::{AnalysisConfig, GridDimensions};
use crate::team::{
    assemble_partial_team, assemble_team, PlayerSource, RosterError, TeamDiagnostic,
    TeamDiagnosticLocation, TeamSource,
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

fn uniform(number: u32, body: &str) -> PlayerSource {
    PlayerSource::new(number, |_| body.to_string())
}

fn player_with(number: u32, kind: HandlerKind, body: &str) -> PlayerSource {
    PlayerSource::new(number, |candidate| {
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
        players: (1..=11)
            .map(|number| uniform(number, handler_body))
            .collect(),
    }
}

fn roster(preamble: &str, numbers: &[u32]) -> TeamSource {
    TeamSource {
        preamble: preamble.to_string(),
        players: numbers
            .iter()
            .map(|&number| uniform(number, "decision: stop"))
            .collect(),
    }
}

fn codes(diagnostics: &[TeamDiagnostic]) -> Vec<&'static str> {
    diagnostics
        .iter()
        .map(|diagnostic| match diagnostic {
            TeamDiagnostic::Source { diagnostic, .. } => diagnostic.kind.code(),
            TeamDiagnostic::Roster(error) => error.code(),
        })
        .collect()
}

fn source_diagnostic(
    diagnostic: &TeamDiagnostic,
) -> (&TeamDiagnosticLocation, &crate::diagnostics::Diagnostic) {
    match diagnostic {
        TeamDiagnostic::Source {
            location,
            diagnostic,
        } => (location, diagnostic),
        TeamDiagnostic::Roster(error) => panic!("expected source diagnostic, got {error:?}"),
    }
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

    for player in &compiled.player_scripts {
        for kind in HandlerKind::ALL {
            assert!(
                player
                    .script
                    .contains(&format!("function {}()", kind.as_str())),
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
            let (location, source) = source_diagnostic(diagnostic);
            assert_eq!(location, &TeamDiagnosticLocation::Preamble);
            assert_eq!(source.severity, Severity::Error);
        }
    }
}

#[test]
fn handler_errors_are_collected_and_grouped_in_order() {
    let mut players: Vec<PlayerSource> = (1..=11)
        .map(|number| uniform(number, "decision: stop"))
        .collect();

    // Warning-only handler: its warning must not leak into Err.
    players[0] = player_with(1, HandlerKind::IHaveBall, "let unused = 5\ndecision: stop");
    // Player 2, i_have_ball: syntax error.
    players[1] = player_with(2, HandlerKind::IHaveBall, "if true then\ndecision: stop\n");
    // Player 9, ball_is_free: semantic error.
    players[8] = player_with(9, HandlerKind::BallIsFree, "decision: bogus_action");
    // Player 11, i_have_set_piece: semantic error.
    players[10] = player_with(11, HandlerKind::IHaveSetPiece, "let n = 1 + true");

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
        let (location, source) = source_diagnostic(diagnostic);
        assert_eq!(
            location,
            &TeamDiagnosticLocation::Handler {
                player,
                handler: kind
            }
        );
        assert_eq!(source.severity, Severity::Error);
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

    let mut players: Vec<PlayerSource> = (1..=11)
        .map(|number| uniform(number, "use entry"))
        .collect();
    players[2] = player_with(
        3,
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
        .filter_map(|diagnostic| match diagnostic {
            TeamDiagnostic::Source { diagnostic, .. } => match &diagnostic.kind {
                DiagnosticKind::UnusedPreambleBlock { name } => Some(name.as_str()),
                DiagnosticKind::UnusedPreambleConstant { name } => Some(name.as_str()),
                _ => None,
            },
            TeamDiagnostic::Roster(_) => None,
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
                diagnostic,
                TeamDiagnostic::Source { diagnostic, .. }
                    if matches!(
                        &diagnostic.kind,
                        DiagnosticKind::UnusedPreambleBlock { .. }
                            | DiagnosticKind::UnusedPreambleConstant { .. }
                    )
            )
        })
        .collect();
    assert!(unused.is_empty(), "unexpected unused symbols: {unused:?}");
}

#[test]
fn assemble_partial_team_compiles_valid_rosters() {
    for numbers in [
        vec![1],
        vec![1, 2],
        vec![1, 3, 7, 11],
        (1..=11).collect::<Vec<_>>(),
    ] {
        let source = roster("", &numbers);
        let (compiled, warnings) =
            assemble_partial_team(&source, &config()).expect("partial roster must assemble");
        assert!(warnings.is_empty(), "unexpected warnings: {warnings:?}");
        let compiled_numbers: Vec<u32> = compiled
            .player_scripts
            .iter()
            .map(|player| player.number)
            .collect();
        assert_eq!(compiled_numbers, numbers);
        for player in &compiled.player_scripts {
            for kind in HandlerKind::ALL {
                assert!(
                    player
                        .script
                        .contains(&format!("function {}()", kind.as_str())),
                    "missing handler {}() for player {}",
                    kind.as_str(),
                    player.number
                );
            }
        }
    }
}

#[test]
fn assemble_partial_team_rejects_invalid_rosters() {
    let cases = [
        (vec![], vec![RosterError::Empty]),
        (vec![1, 1], vec![RosterError::DuplicateNumber { number: 1 }]),
        (vec![0], vec![RosterError::NumberOutOfRange { number: 0 }]),
        (vec![12], vec![RosterError::NumberOutOfRange { number: 12 }]),
        (
            vec![1, 2, 12],
            vec![RosterError::NumberOutOfRange { number: 12 }],
        ),
    ];
    for (numbers, expected) in cases {
        let source = roster("", &numbers);
        let err =
            assemble_partial_team(&source, &config()).expect_err("invalid roster must be rejected");
        let actual: Vec<&RosterError> = err
            .iter()
            .map(|diagnostic| match diagnostic {
                TeamDiagnostic::Roster(error) => error,
                TeamDiagnostic::Source { .. } => panic!("unexpected source diagnostic"),
            })
            .collect();
        assert_eq!(
            actual,
            expected.iter().collect::<Vec<_>>(),
            "roster {numbers:?}"
        );
    }
}

#[test]
fn assemble_partial_team_runs_handler_validation_with_full_diagnostics() {
    let mut source = roster("", &[4, 1]);
    source.players[0] = player_with(4, HandlerKind::IHaveBall, "decision: bogus_action");
    let err = assemble_partial_team(&source, &config()).expect_err("handler error must fail");
    assert_eq!(err.len(), 1);
    let (location, _) = source_diagnostic(&err[0]);
    assert_eq!(
        location,
        &TeamDiagnosticLocation::Handler {
            player: 4,
            handler: HandlerKind::IHaveBall,
        }
    );
    assert_eq!(codes(&err), ["unknown_action"]);
}

#[test]
fn assemble_team_requires_all_eleven_players() {
    for numbers in [
        vec![1],
        (1..=10).collect(),
        vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 10],
    ] {
        let source = roster("", &numbers);
        let err = assemble_team(&source, &config()).expect_err("assemble_team must reject roster");
        assert!(
            !err.is_empty(),
            "assemble_team must reject roster {numbers:?}"
        );
        for diagnostic in &err {
            assert!(
                matches!(diagnostic, TeamDiagnostic::Roster(_)),
                "roster failure must be a roster diagnostic, got {diagnostic:?}"
            );
        }
    }
}

#[test]
fn roster_errors_are_collected_alongside_handler_errors() {
    let mut partial = roster("", &[1, 1]);
    partial.players[1] = player_with(1, HandlerKind::IHaveBall, "decision: bogus_action");
    let err = assemble_partial_team(&partial, &config()).expect_err("both error kinds must fail");
    assert_eq!(codes(&err), ["duplicate_player_number", "unknown_action"]);
    assert_eq!(
        err[0],
        TeamDiagnostic::Roster(RosterError::DuplicateNumber { number: 1 })
    );
    let (location, _) = source_diagnostic(&err[1]);
    assert_eq!(
        location,
        &TeamDiagnosticLocation::Handler {
            player: 1,
            handler: HandlerKind::IHaveBall,
        }
    );

    let mut strict = roster("", &[1]);
    strict.players[0] = player_with(1, HandlerKind::IHaveBall, "decision: bogus_action");
    let err =
        assemble_team(&strict, &config()).expect_err("strict roster and handler errors must fail");
    assert_eq!(err.len(), 11);
    let last_code = codes(&err)[10];
    assert_eq!(last_code, "unknown_action");
    assert!(err[..10].iter().all(|diagnostic| matches!(
        diagnostic,
        TeamDiagnostic::Roster(RosterError::MissingPlayer { .. })
    )));
}
