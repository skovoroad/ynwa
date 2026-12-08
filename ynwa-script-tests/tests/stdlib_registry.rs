// Integration tests: the declarative stdlib registry stays in sync with the Lua preambles.

use ynwa_core::game::DecisionState;
use ynwa_core::systems::decision::{DecisionSystem, ScriptedDecisionMaker};
use ynwa_core::System;
use ynwa_fs_compiler::registry::StdlibRegistry;
use ynwa_script_tests::{create_test_game_with_preambles, request_decisions_for_all};

const MAKE_DECISION_STUB: &str = r#"
function make_decision()
    return {action = "stop"}
end
"#;

/// Lua statements asserting that `lua_fn` is callable, collecting missing targets in `missing`.
fn check_statements(registry: &StdlibRegistry) -> String {
    let lua_fns = registry
        .globals()
        .map(|(_, symbol)| symbol.lua_fn.as_str())
        .chain(
            registry
                .functions()
                .map(|(_, symbol)| symbol.lua_fn.as_str()),
        )
        .chain(registry.actions().map(|(_, symbol)| symbol.lua_fn.as_str()));

    let iterators = registry.order_by_keys().flat_map(|(_, symbol)| {
        [
            symbol.lua_iterator_asc.as_str(),
            symbol.lua_iterator_desc.as_str(),
        ]
    });

    lua_fns
        .chain(iterators)
        .map(|lua_fn| {
            format!(
                "    if type({lua_fn}) ~= \"function\" then missing[#missing + 1] = \"{lua_fn}\" end\n"
            )
        })
        .collect()
}

#[test]
fn every_registry_lua_target_is_defined() {
    let registry = StdlibRegistry::builtin();
    let checks = check_statements(&registry);
    assert!(!checks.is_empty(), "registry declares no Lua targets");

    let script = format!(
        "function check_stdlib_symbols()\n    local missing = {{}}\n{checks}\
         \x20   if #missing > 0 then\n\
         \x20       error(\"stdlib registry references missing Lua functions: \" .. table.concat(missing, \", \"))\n\
         \x20   end\n\
         end\n\n\
         check_stdlib_symbols()\n{MAKE_DECISION_STUB}"
    );

    let mut game = create_test_game_with_preambles(&script);
    request_decisions_for_all(&mut game);

    let decision_maker =
        ScriptedDecisionMaker::new(&game).expect("Failed to create ScriptedDecisionMaker");
    let mut decision_system = DecisionSystem::new().with_decision_maker(Box::new(decision_maker));
    decision_system.update(&mut game, 1.0);

    let player_state = &game.state().player_states[0];
    assert!(
        player_state.last_error.is_none(),
        "stdlib registry contract failed: {:?}",
        player_state.last_error
    );
    assert!(matches!(player_state.decision, DecisionState::Pending(_)));
}
