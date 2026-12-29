# Component identity v1 candidate

The pure component identity module matches the public launcher's Component enum at d0b687afb793dad0aebe69ed79eddb0df5551f3f. It is an inventory of thirteen recognized managed IDs, not a release catalog. Help, install, toolchain, env and other future commands must not become managed releases simply because they have repositories.

The install and toolchain scaffolds currently carry snapshots of these same IDs. After this module is qualified and a dependency distribution route is approved, migrate both to the same shared library revision. The public launcher cannot depend on a private Git repository unless an independently approved public distribution route is established. Do not add a dependency cycle or credentials.

Tests cover every subset (8,192), forward and reversed order for nonempty selections, unknown and duplicate IDs and the deliberate many-to-one executable mapping for compiler and wasm-compiler. No release resolution, installer, filesystem writes, or process execution is provided by this module.

The updated source inventory recognizes debug, format and replay; env/venv/develop remain local routes, not managed component IDs. Recognized IDs do not establish package availability.
