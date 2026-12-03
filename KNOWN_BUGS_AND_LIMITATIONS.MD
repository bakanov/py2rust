# Known bugs and limitations — py2rust

This document describes the current limitations of the py2rust compiler and its Godot integration. It is not a list of
promised features. The dated assessment separates fresh command results, inspected implementation constraints and
earlier reported issues. A **coverage gap** means behavior is not proven to work rather than proven to fail.

For migration notes and the reasons behind these decisions, see `LESSONS_LEARNED.md`. OpenCiv3-specific gameplay
limitations belong in that project's `KNOWN_BUGS_AND_LIMITATIONS.MD`.

## Current assessment — 2026-12-01

Reviewed py2rust commit `8d94bfe` and the OpenCiv3 checkout at commit `4c6d3d5` **with substantial uncommitted
changes**. Commit IDs alone therefore do not identify the game sources examined. This review changed documentation
only; it did not repair, regenerate, or modify either codebase.

The project has progressed from small service programs to a substantial native game integration. That integration
combines transpiled Python game logic, generated Rust runtime support, handwritten Rust adapters emitted by the Godot
generator, and GDScript/scenes. It is not automatic translation of every original Python scene controller.

| Evidence checked in this review | Result and scope |
| --- | --- |
| Fresh `python -m py2rust.godot --check <C7>` | **Blocked during project discovery** by a module-level call in `openciv3/worker_rules.py:20`; no fresh engine emission or Cargo build was reached. |
| `tests/test_godot_generator.py` | **3 passed**; checks the small generator fixture, idempotence, check-mode differences, and project validation, not the complete game. |
| `tests/test_modular_emission.py`, `tests/test_iteration_ownership.py`, `tests/test_union_emission.py` | **13 passed**; selected module-output, ownership and single-evaluation checks, including generated-program checks where implemented. |
| Save-version boundary, inspected in source | Python writes version **39**; the native Python-save decoder accepts **1–37**. |
| Full game build, gameplay parity, performance, self-host rebuild | **Not revalidated** in this review. A pre-existing executable does not establish that the current sources transpile. |

Earlier notes report successful engine/extension builds, 53-file deterministic generation and native gameplay smokes.
Those remain historical milestones. They are not fresh acceptance of the changed game checkout. The compiler remains
a typed-subset compiler; mypy-derived typing is not the complete mypyc lowering or runtime.

Reproduce the selected checks from the py2rust checkout, in the configured development environment and sequentially:

```sh
export PYTHONDONTWRITEBYTECODE=1
export PYTHONPATH="$PWD"
export PY2RUST_BUILD_DIR="$HOME/.cache/py2rust-build"
python -m py2rust.godot --check /absolute/path/to/OpenCiv3/C7
python -m pytest tests/test_godot_generator.py -q
python -m pytest tests/test_modular_emission.py tests/test_iteration_ownership.py tests/test_union_emission.py -q
```

The first command currently fails for the reviewed game sources; the tests are independent checks, not a workaround.
The inspected game root was `/home/dima/experimental/OpenCiv3-Development/OpenCiv3-Development/C7`.

## Current verified blockers and implementation constraints

### Current game sources fail project discovery

The first failure from the fresh generation check is:

```text
openciv3/worker_rules.py:20
_ORDER_NAMES.update(buildbarricades='BuildBarricade', clearjungle='ClearWetlands', clearpollution='ClearDamage')
imported modules may contain declarations, imports and docstrings, not executable top-level statements
```

This is a supported-subset boundary in `compiler/project.py`, before type checking and Rust emission. The Godot path's
`python_scope=True` does not bypass project discovery. A declaration-only source representation or deliberate compiler
support for module initialization would be needed; neither was implemented in this review. This is the **first**
blocker, not evidence that it is the only one. The independent-lowering audit also starts with project discovery and
cannot establish whole-game lowering coverage past this failure.

The CLI printed a traceback without the source location in its final error line. `ProjectError` retains `filename`
and `lineno`; inspecting those fields identified the statement above. Improving the CLI diagnostic remains work.

### Some ownership decisions depend on application names

This specialization is present in the compiler backend, not only in the Godot adapter. For example,
`backend/module_emission.py` and `backend/callback_emission.py` recognize `TurnController`, `ConsoleSession`,
`MapRandom`, selected human controllers and world-generation classes by qualified OpenCiv3/strategy names when
choosing mutable receivers or arguments. These branches were observed in source; their generality was not established
by the passing focused tests.

Renaming or relocating an otherwise equivalent class can change which rule applies. Treat these as compatibility
exceptions, not proof that the memory oracle infers the same behavior for arbitrary programs. General effect/ownership
contracts and equivalent renamed-program tests are needed before claiming that capability. The Godot generator also
explicitly selects five large record types for copy-on-write sharing.

### Python saves have advanced beyond the native decoder

The inspected game's `openciv3/savegame.py` declares `VERSION = 39`. Both native Python-save inspection and loading in
`py2rust/godot/generator.py` reject versions outside `1..=37`. Consequently, current Python-produced saves are outside
the native decoder's accepted version range. This is established by the version guards, not a fresh save/load run.
Raising the guard alone would not implement the additional schema and semantic migrations.

## Previously reported native runtime issues — not rerun here

### Native startup still tries to load unconverted Python scenes

Earlier native runs loaded some original Godot scenes whose Python scripts were unavailable to the native runtime.
Reported logs include resource-loader errors for `MainMenu.py`, `Civ3FileDialog.py`, `Civ3MenuButton.py`, `Preferences.py`,
`Civ3TextureRect.py`, `Civ3Checkbox.py`, and `Civ3TextureButton.py`. Some native replacements use original scene files
and therefore also produce missing-script and invalid-signal warnings.

The replacement main menu and native HUD can still work, but these messages are real coverage gaps, not harmless proof
that those scenes are supported. Native replacements should remove the relevant original dependencies instead of
loading them and relying on errors being ignored.

### Shutdown resource leaks

Earlier Godot runs reported leaked texture RIDs and some leaked `ObjectDB` instances on exit. Functional screens
did not establish complete resource ownership and cleanup. Atlas and FLC texture caches, scene replacement, and native window
teardown need a dedicated ownership review.

### Generated Rust has many warnings

Earlier generated engine builds emitted many warnings, including deprecated `IndexMap::remove` calls, unused assignments,
and generated constant naming. These do not block the build, but they make important warnings harder to find. Warning
cleanup should be done in emitters and runtime contracts, not by hand-editing generated files.

## Compiler and language-subset limitations

### Python object identity and mutation require explicit handling

Rust value semantics do not automatically reproduce Python's mutable object graph.

- Mutating an object returned by a property or helper can mutate only a clone in generated Rust.
- Calling a mutating method through a wrapper does not necessarily retain the receiver's new state.
- Controller-like objects need state-returning variants whose assignments occur inside the returned value. Merely
  wrapping the original mutating method is insufficient.
- Collections and records captured by helpers need their updated values returned and retained explicitly.
- Arbitrary shared references, aliasing, cycles, and identity-sensitive code are not generally supported.

This is why `HumanUnits` has state-returning selection methods. Similar code elsewhere may still need conversion.

### Dynamic Python features are restricted

Coverage is incomplete for dynamic unions and narrowing, optional container transformations, runtime type inspection,
nested closures with mutation, monkey patching, dynamic imports, reflection, metaclasses, and arbitrary descriptor
protocols. Some individual cases work, but they must not be generalized into support for unrestricted Python.

Predictable rewrites are still necessary in places. Verified examples during OpenCiv3 migration included replacing
`dict.update` with a dictionary literal and avoiding optional tuple unpacking. Other idioms may lower successfully but
fail later at runtime, so complete generated-program tests remain necessary.

### Standard-library compatibility is selective

The supported library surface is implemented through contracts and replacements, not by embedding CPython.

- JSON, binary codecs, paths, streams, encodings, compression, iterators, and other libraries have only the behavior
  required by current contracts and tests.
- The typed backend collects generator results into vectors. Repeated `next()` calls on a stored result can
  repeatedly return its first item. Traverse the results with a `for` loop or use explicit indices on a sequence.
- Unsupported methods fail at compile time; incomplete runtime behavior can fail later.
- Dynamic JSON is supported, but arbitrary Python objects are not automatically serializable.
- Optional-to-JSON conversion was corrected to preserve `null`; other type/serialization combinations still need
  coverage.
- Dynamic import and plugin systems should be replaced with static registration or handwritten native modules.

A successful import or successful compilation is not evidence that an entire standard-library module is supported.

### Numeric and external-format limits

Some external formats contain fields wider than the runtime's current signed 64-bit representation. In particular,
building-effect bitsets use the low 64 bits and need explicit handling for high-bit flags. Binary decoders must also
retain record widths, signedness, variable-length sections, and encoding behavior rather than relying on host-native
layouts.

### Whole-project analysis is still limited

The project can generate a complete application, but many optimizations and correctness decisions remain local to a
module or function. Cross-module mutation, object lifetime, ownership, specialization, and API-boundary behavior are
not comprehensively inferred. Whole-project analysis and whole-project optimization remain active design work, not a
solved capability.

## Output structure and self-hosting boundaries

The new `compiler/modular/` path parses flat generated Rust with a Rust syntax tree and partitions it into modules
with readable symbols. This improves navigation; it is not a new whole-program ownership analysis. The Godot generator
currently calls `compile_loaded_project` and packages the flat engine into `engine/src/main.rs`, so modular output is
not automatically used by that integration.

The portable native compiler remains a separate frontend/emitter with a smaller subset, as described in
[SELF_HOSTING.md](doc/SELF_HOSTING.md). The Godot generator uses the Python-hosted compiler. Earlier self-reproduction
checks do not prove that the native compiler can transpile OpenCiv3 or run this generator. No fresh self-hosting check
was performed for this assessment. “No Python application runtime” and “the full toolchain is self-hosted” are separate
claims.

## Godot integration limitations

### Integration is specialized for OpenCiv3

`py2rust.godot` contains OpenCiv3-specific native hosts, asset handling, display-list rendering, and GDScript. It is
not yet a general converter for arbitrary Godot projects.

- Large parts of the native UI are handwritten GDScript rather than transpiled Python scene controllers.
- Godot behavior not represented in those replacements is absent even when the underlying game engine supports it.
- Reusing an original `.tscn` file does not imply that its Python script or signals work natively.

### Asset paths and distribution are not portable

The classic asset resolver currently contains an absolute OpenCiv3 asset root. A working build therefore depends on
this machine's directory layout and on original Civilization III assets supplied by the user. There is no portable
asset configuration, asset packaging pipeline, or proof of redistribution rights for proprietary assets.

Asset lookup supports case-insensitive fallback on Linux, but this does not solve packaging or cross-platform export.

### Platform coverage is narrow

The current target is a native Linux x86-64 Godot extension. The checked-in configuration references a Linux shared
library and a specific local Godot executable/runtime combination. Windows, macOS, other architectures, mobile, web,
and headless dedicated-server exports are not verified.

### Rendering is only partially equivalent

The map uses shared draw planners and original assets, but native playback is primarily static-frame rendering.
Animation timing, combat sequences, route previews, unit animations, and other presentation behavior are not fully
implemented. GDScript interfaces can also diverge from the original scenes unless they are checked with real input
and viewport captures.

## Save and runtime compatibility

Compatibility is version- and scenario-specific, not universal.

- Earlier migration notes report standalone save versions 1–37 loading and advancing; those checks were not rerun
  against the current game sources.
- The generator now contains a pre-25 BIQ placement migration and later victory recovery logic. The old blanket
  claim that all pre-25 BIQ saves are rejected is stale; actual scenario/version combinations still need end-to-end
  verification. This does not resolve the version-39 incompatibility above.
- A save loading and advancing once does not prove long-term gameplay parity.
- Python dataclass inspection is not available to the native save decoder; schema-driven handwritten decoding remains
  necessary.
- Compressed saves and codecs must reject unsupported or malformed data rather than silently accepting partial state.

## Performance and verification limits

- Recent checks were intentionally focused on affected code and real native smoke paths; the full test suite was not
  rerun after every change.
- CPU and memory comparisons were limited samples, not a comprehensive benchmark across large late-game sessions.
- Single-turn, short smoke, and screenshot checks do not establish full AI, RNG, diplomacy, combat, or save parity.
- There is no continuous cross-platform build or export verification in the current work.
- Generated programs must be exercised end to end. Import checks, mypy checks, Rust compilation, and source-level
  tests cannot detect every value-semantics or UI integration bug.

## Reporting and fixing issues

For a new issue, record the Python behavior, generated Rust behavior, exact command or UI action, game/save version,
and whether the problem occurs before or after generation. Prefer a small reproducible case and a focused test.

Do not hand-edit generated Rust as a permanent fix. Fix the compiler, runtime contract, shared Python draw/game
logic, or handwritten Godot integration as appropriate, regenerate deterministically, rebuild the actual shared
library, and verify the resulting program.
