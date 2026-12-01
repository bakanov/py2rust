# Known bugs and limitations — py2rust

This document describes the current limitations of the py2rust compiler and its Godot integration. It is not a list of
promised features. Items marked **verified** were reproduced in the current OpenCiv3 work; items marked **coverage
gap** are not proven to work rather than proven to fail.

For migration notes and the reasons behind these decisions, see `LESSONS_LEARNED.md`. OpenCiv3-specific gameplay
limitations belong in that project's `KNOWN_BUGS_AND_LIMITATIONS.MD`.

## Current status

- The compiler handles a typed Python subset; it is not a drop-in replacement for CPython.
- The OpenCiv3 native engine and its Godot extension build successfully. Deterministic Godot generation currently
  verifies 53 files.
- The latest focused checks passed, including native Rust tests, compiler/generator tests, and real native gameplay
  smoke tests. This does not mean the complete test suite or complete game is verified.
- mypyc-derived frontend information is used for typing and semantics. py2rust does not simply translate mypyc's C
  output, and it does not reuse mypyc's complete lowering/runtime behavior.

## High-priority verified issues

### Native startup still tries to load unconverted Python scenes

The native host loads some original Godot scenes whose Python scripts are unavailable to the native runtime. Current
logs include resource-loader errors for `MainMenu.py`, `Civ3FileDialog.py`, `Civ3MenuButton.py`, `Preferences.py`,
`Civ3TextureRect.py`, `Civ3Checkbox.py`, and `Civ3TextureButton.py`. Some native replacements use original scene files
and therefore also produce missing-script and invalid-signal warnings.

The replacement main menu and native HUD can still work, but these messages are real coverage gaps, not harmless proof
that those scenes are supported. Native replacements should remove the relevant original dependencies instead of
loading them and relying on errors being ignored.

### Shutdown resource leaks

Godot frequently reports leaked texture RIDs and some leaked `ObjectDB` instances on exit. The current screens work,
but resource ownership and cleanup are incomplete. Atlas and FLC texture caches, scene replacement, and native window
teardown need a dedicated ownership review.

### Generated Rust has many warnings

The generated engine currently emits many warnings, including deprecated `IndexMap::remove` calls, unused assignments,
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

- Standalone save versions 1–37 have load/advance smoke coverage in the current work.
- Pre-25 BIQ saves remain explicitly rejected because their placement and victory-flag migrations are separate work.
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
