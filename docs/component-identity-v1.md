# Component identity v1 candidate

The pure component identity module matches the public launcher's Component enum at f6a14b2622889d90c0a857e4d9839e2c5d0f21fd. It is an inventory of ten recognized managed IDs, not a release catalog. Help, install, toolchain, debug and other future commands must not become managed releases simply because they have repositories.

The install and toolchain scaffolds currently carry snapshots of these same IDs. After this module is qualified and a dependency distribution route is approved, migrate both to the same shared library revision. The public launcher cannot depend on a private Git repository unless an independently approved public distribution route is established. Do not add a dependency cycle or credentials.

Tests cover every subset (1,024), forward and reversed order for nonempty selections, unknown and duplicate IDs and the deliberate many-to-one executable mapping for compiler and wasm-compiler. No release resolution, installer, filesystem writes, or process execution is provided by this module.
