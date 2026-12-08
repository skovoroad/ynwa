# Tasks

## 1. Crate Scaffold and Language Primitives (`ynwa-fs-compiler`)

- [x] 1.1 Scaffold `ynwa-fs-compiler` crate in root `Cargo.toml` (with zero YNWA crate dependencies, `serde`, `toml`, and `serde_json` dev-dependency) and stub `types.rs` (`Type`, `is_keyword`, `is_valid_ident`) with `todo!()`, then add failing unit tests in `ynwa-fs-compiler/src/types_tests.rs` covering all 7 `Type` values, invalid type names, all 28 reserved keywords, and identifier validation; verify `cargo test -p ynwa-fs-compiler` is red
- [x] 1.2 Implement `Type` (`FromStr`, `Serialize`), `is_keyword`, and `is_valid_ident` in `ynwa-fs-compiler/src/types.rs` and verify `cargo test -p ynwa-fs-compiler` is green

## 2. Registry DTO, Domain Model, and Validation

- [x] 2.1 Stub `ynwa-fs-compiler/src/registry/dto.rs` and `ynwa-fs-compiler/src/registry/mod.rs` (`StdlibRegistry`, `GlobalSymbol`, `FunctionSymbol`, `ParamSpec`, `ActionSymbol`, `ActionArg`, `OrderByKey`, `RegistryError`, `from_toml`, lookup/iterator methods, `contains_name`) with `todo!()`, then add failing parameterized unit tests in `ynwa-fs-compiler/src/registry/registry_tests.rs` covering valid parsing, lookup/reserved-name queries, all validation error cases (unknown field, bad TOML, unknown type, invalid/keyword identifier, duplicate names within/across sections, duplicate parameter names, empty/duplicate type lists, empty/invalid Lua target names), and JSON serialization; verify `cargo test -p ynwa-fs-compiler` is red
- [x] 2.2 Implement TOML DTO deserialization (`dto.rs`) and validated `StdlibRegistry` conversion, lookup APIs, and `serde::Serialize` (`mod.rs`), and verify all `registry_tests` pass (`cargo test -p ynwa-fs-compiler`)

## 3. Declarative `ynwa-scripts/stdlib.toml` and `builtin()` Loader

- [x] 3.1 Stub `StdlibRegistry::builtin()` with `todo!()` and add failing unit tests in `ynwa-fs-compiler/src/registry/registry_tests.rs` asserting the complete agreed catalog (14 globals, 13 functions with parameter names/order/type unions, 16 actions with arity/arg_types, 4 `order by` keys) and JSON serialization of `builtin()`; verify tests are red
- [x] 3.2 Author `ynwa-scripts/stdlib.toml` with all 4 sections and implement `StdlibRegistry::builtin()` via `include_str!("../../ynwa-scripts/stdlib.toml")`, verifying `cargo test -p ynwa-fs-compiler` is green

## 4. Lua Contract Verification (`ynwa-script-tests`)

- [x] 4.1 Add `ynwa-fs-compiler` to `ynwa-script-tests/Cargo.toml` and write a failing contract test in `ynwa-script-tests/tests/stdlib_registry.rs` that loads `core.lua` + `stdlib.lua` into a player Lua VM and checks every `lua_fn`, `lua_iterator_asc`, and `lua_iterator_desc` from `StdlibRegistry::builtin()` (confirming the test detects a missing function before running green against the real preambles)
- [x] 4.2 Verify `cargo test -p ynwa-script-tests` passes with all registry entries resolved as callable Lua functions in `core.lua` + `stdlib.lua`

## 5. Documentation and Final Verification

- [x] 5.1 Update `context/football-script/dsl-spec.md` section 6 to reference `ynwa-scripts/stdlib.toml` and document its concrete TOML schema (4 sections, parameter type-union lists, `lua_fn`/`lua_iterator_*` mappings, and validation invariants)
- [x] 5.2 Run workspace quality checks (`cargo test`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --check`) and confirm zero errors or warnings

