Plan: read src/tests, write spec/*.yaml, examples/validation_report.rs, tools/check_specs.py, gate steps.
turn ~12: read all tests; writing examples/validation_report.rs (no indexing/unwrap: clippy deny; common mod needs #[expect] + baseline count)
example done, report committed; next gate step, check_specs.py, spec files
specs (22) + check_specs.py + gate steps written; running checker
README/CHANGELOG done; running cargo test + commit
final: all focused checks pass; wasm node_replay fails (needs wasm build, untouched by this row); done
