Read the repository plan and rules before changes.
Update the Go module path and all references through their source files or generators.
Start with the existing name test, then run focused Rust and Go checks and page checks.
The full gate is reserved for merge tests by the task instructions.
The focused runner rejected Rust arguments; use cargo directly for the name regression test.
Updated the name tests first. Replaced the old path in all tracked references, including website metadata, to meet the zero-match requirement.
The name regression failed before the module edit and passed after it. Go without cgo, page checks, fmt and focused clippy pass. Packaged Rust, cgo and Ada checks are next.
The unpacked crate name test passes; release_files is excluded from the package as intended. Go examples pass and the old path has zero tracked matches. cgo and Ada builds are running.
Final: all path edits are complete. Focused Rust tests, packaged name test, Go tests with and without cgo, Go examples and vet, Ada tests (75 passed), fmt, clippy and page checks pass. The release-file test is intentionally absent from the package. The full gate remains for merge testing, as required.
