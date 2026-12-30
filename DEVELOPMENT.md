# Development (beonux-i18n)

| Command | What it does | Needs |
| :--- | :--- | :--- |
| `make test` | Format, lints, documentation, licences of crates, complexity, pages, tests | cargo-deny, rust-code-analysis-cli |
| `make coverage` | Fails below 100 percent of lines, functions and regions | cargo-llvm-cov |
| `make bench` | Times each public step | Rust |
| `make seeds` | Replays every kept input through its fuzz target | a C++ compiler |
| `make fuzz` | Runs the fuzz target for a minute | nightly Rust, cargo-fuzz |
| `make lean` | Checks the proofs of the rules | Lean, by elan |
| `make anneal` | Checks the proof of the compiled Rust | cargo-anneal, then `cargo anneal setup` |
| `make licences` | Checks that every file names its licence | reuse |

See `AGENTS.md` for repository rules and versioning (`0.0.1` increments).
