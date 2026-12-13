# atto-cli-core.rs

Shared Rust contracts for AttoLang CLI components. The launcher remains [atto-cli](https://github.com/atto-lang/atto-cli); the draft normative contracts are in [atto-cli-spec.md](https://github.com/atto-lang/atto-cli-spec.md).

Initial implementation: strict v1 CLI TOML parsing and validation compatible with the current launcher projector; explicit Unix/Windows Zed projection; pure generic extension selection, local fallback and exit normalization. These APIs do not spawn processes, provision packages, install tools, parse guest permissions, or authenticate repositories. The existing launcher is not yet wired to them. The source baseline is atto-cli commit 7e09d18a458210896627ecb0efac2f2a845563e1.

Run `cargo test --locked` and `cargo test --release --locked`. The fixture reproduces the launcher build descriptor. The candidate lockfile is derived from the exact 18-package dependency closure of the launcher lock at the recorded baseline, with registry versions and checksums preserved. Cargo acceptance of that lock and Rust 1.78 compatibility remain to be verified by executed CI. Qualified consumer integration is follow-up work. This is a library, not a CLI repository, so it does not advertise a root CLI manifest or executable.

Follow [organization governance](https://github.com/atto-lang/.github/blob/main/AGENTS.md).

The check-verdict module normalizes observed compiler status and error diagnostic presence, and folds per-file outcomes using a three-element ordered algebra. It preserves the launcher's existing 0/1/2 distinction and rejects an empty batch. It is not itself a compiler or diagnostic parser.

## CLI contract

This is a shared Rust library, not a standalone CLI. The candidate layout explicitly exempts pure libraries from `cli/` and a CLI descriptor. The shared selection, manifest and verdict APIs implement bounded host contracts; consumers must still qualify process, installer, platform and backend behavior. Do not mistake reference decisions or the check algebra for actual compiler results.

### Specification and qualification

Candidate v1 sources: [commands](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/commands-v1.md), [dispatch](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/dispatch-v1.md), [manifest/distribution](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/cli-manifest-v1.md), [Rust repository layout](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/repository-layout-v1.md), [conformance](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/conformance-v1.md), [check verdicts](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/check-verdict-v1.md). Record unsupported and not-executed cases explicitly; requirements are not release evidence.
