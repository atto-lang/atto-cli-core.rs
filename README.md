# atto-cli-core.rs

Shared Rust contracts for AttoLang CLI components. The launcher remains [atto-cli](https://github.com/atto-lang/atto-cli); the draft normative contracts are in [atto-cli-spec.md](https://github.com/atto-lang/atto-cli-spec.md).

Initial implementation: strict v1 CLI TOML parsing and validation compatible with the current launcher projector; explicit Unix/Windows Zed projection; pure generic extension selection, local fallback and exit normalization. These APIs do not spawn processes, provision packages, install tools, parse guest permissions, or authenticate repositories. The existing launcher is not yet wired to them. The source baseline is atto-cli commit 7e09d18a458210896627ecb0efac2f2a845563e1.

Run `cargo test` and `cargo test --release`. The fixture reproduces the launcher build descriptor. Direct dependencies are pinned; a resolved dependency lock and qualified consumer integration are follow-up work. This is a library, not a CLI repository, so it does not advertise a root CLI manifest or executable.

Follow [organization governance](https://github.com/atto-lang/.github/blob/main/AGENTS.md).
