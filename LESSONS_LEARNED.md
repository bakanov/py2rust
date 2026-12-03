# Lessons learned from transpiling OpenCiv3 to Rust

## Current assessment — 2026-12-01

This section is the current assessment. The migration log below records earlier experiments in chronological order;
its statements such as “now works”, “still pending”, and its timings belong to those checkpoints. Later entries can
supersede earlier ones. They are not a current acceptance report.

Reviewed py2rust `8d94bfe` and OpenCiv3 `4c6d3d5` with substantial uncommitted game changes. The review made no game or
compiler code changes. See [known bugs and limitations](KNOWN_BUGS_AND_LIMITATIONS.MD) for exact evidence and boundaries.

### The architecture is useful, but the latest game sources are not currently verified to transpile

There is a real Python-to-Rust game-engine path, not merely a canned native demo. The Godot generator loads
`civ3_console/native_api.py`, compiles its dependency graph with the host typed pipeline and `python_scope=True`,
packages the engine/runtime, and emits Rust Godot adapters. GDScript and Godot resources supply much of the interface.
Shared Python draw planners and typed snapshots reduce duplication between the two frontends.

A fresh `python -m py2rust.godot --check <C7>` nevertheless stops at `openciv3/worker_rules.py:20`: a module-level
`_ORDER_NAMES.update(...)` is rejected by project discovery. No current engine emission, Cargo compilation or gameplay
check followed that failure. An old working shared library and a changed Python checkout are different artifacts.
The correct status is “a substantial integration with earlier successful runs, currently blocked on changed source”,
not “the complete game is verified”.

The focused checks in this review passed: 3 Godot generator tests and 13 modular-emission, iteration-ownership and
union tests. These are valuable regressions, but the small generator fixture does not contain the full game dependency
graph. Neither the full corpus nor the full compiler suite was run.

### Keep discovery, typing, emission, compilation and execution as separate gates

Project discovery rejects some constructs before the richer typed frontend sees them. In particular, enabling
`python_scope` does not make arbitrary import-time execution legal. Unsupported initialization needs either a
compatible declaration or a defined initialization model, including ordering and side effects; silently skipping it
would produce incorrect programs.

For this integration, future acceptance should record each gate separately:

1. Load the actual entry point and dependency graph, with useful filename/line diagnostics.
2. Type-check and lower those exact sources, then emit Rust.
3. Check that maintained generated files match, without overwriting differences during the check.
4. Build the resulting crate and the actual shared library Godot will load.
5. Run deterministic application and UI checks against that artifact.

Passing a later gate using stale generated files does not establish that earlier gates pass on today's sources.
Record both repository revisions, dirty-source state, entry point, compiler options and artifact hashes with future
results. Keep raw logs and build products outside Git.

### State semantics are the main correctness problem; cloning is also a performance symptom

The repeated failures in this log are variants of the same issue: Python mutates a reachable object while Rust code
updates an owned copy whose value never reaches the owner. Reports, selected IDs, game state, controller queues and RNG
state must all survive their return/call boundaries. Compilation and plausible-looking UI output cannot prove this.

State-returning APIs are an effective explicit contract, but wrapping a mutating call is insufficient when that call
still mutates a temporary. Tests should inspect the retained state after the operation and after the next operation,
including removal, early return, nested helpers and loops. Stable entity IDs address game identity; they do not supply
a general implementation of Python aliasing.

A key qualification to earlier “general compiler fix” claims: `backend/module_emission.py` and
`backend/callback_emission.py` contain qualified OpenCiv3/strategy name checks for mutable argument and receiver
handling. `TurnController`, `ConsoleSession` and `MapRandom` are examples. These are migration-specific exceptions.
Their presence means an equivalent program under different names is not guaranteed the same treatment.

The next systematic improvement should express those needs through effect summaries, ownership hints or explicit
state contracts and test equivalent renamed examples. Until then, document the exceptions as limitations of the
memory oracle. This review identifies the work; it does not implement it.

### Optimize proved data access, then verify both state and cost

Several recent changes are reusable: borrowing stable collection sources, consuming owned iteration temporaries,
materializing only escaping values, caching immutable module constants, and evaluating union sources once. The
focused checks provide evidence for selected cases, not unrestricted alias safety. Conservative fallbacks are still
necessary when a callback's effects are unknown or elements contain dynamic unions.

Explicit copy-on-write selection for five large game records is a useful measured deployment choice. It does not
establish that every record should use `Arc`, that every clone is cheap, or that the compiler inferred sharing itself.
Measure startup separately from turn processing and rendering, and compare equal deterministic state. Earlier numbers
in this file compare different stages and workloads; they must not be presented as one current speed ratio. No new
performance measurements were made in this review.

### Readable module output and semantic portability are different achievements

`compiler/modular/` partitions flat generated Rust using a Rust syntax tree and readable names, making large projects
easier to inspect. It does not itself solve cross-module effects, aliasing or object lifetime. The Godot generator still
packages the flat engine output into `engine/src/main.rs`; the modular command is a separate path.

Likewise, an application running without Python does not imply the entire compiler is self-hosted. The portable
self-hosted frontend/emitter is smaller than the host compiler used by the Godot generator. Its earlier self-rebuilds
are useful independent evidence, not proof that it can compile the current game or generator. Revalidate it separately
when changing compiler internals.

### Integration contracts must track both projects

The current Python game writes save version 39, but the native decoder's guards accept only versions 1–37. This source
inspection establishes a concrete compatibility gap even before a new build is available. Raising a version limit is
not a migration: preserve new fields and behavior, then test loading, advancing, saving and reloading representative
states. Source schemas, generated DTOs and handwritten decoders need a shared compatibility contract.

The old claim that pre-25 BIQ saves are always rejected is also outdated: migration code is now present in the generator.
That implementation is not proof of all-scenario correctness. Document exact tested formats and states rather than
one universal “save support” flag.

Native media/UI adapters are a reasonable architecture boundary. Their success does not make `py2rust.godot` a general
Godot transpiler, and a real native scenario/UI test remains necessary after source generation and build checks.
Missing Python scene dependencies and shutdown leaks remain previously reported concerns, not newly reproduced bugs
in this review.

### Priorities from this review

1. Restore a fresh, reproducible source-to-native build of the changed game; discovery currently stops at the first blocker.
2. Establish paired state and save compatibility checks across the two repositories before adding more frontend features.
3. Replace name-dependent ownership exceptions with explicit, tested contracts where practical.
4. Measure performance and inspect idiomatic output only after semantic equivalence is established for the workload.
5. Keep historical milestones separate from current results so future work does not start from stale assumptions.

## Historical migration log

The following entries are retained as development evidence. They were not rerun wholesale on 2026-12-01.


## Initial reduced-console outcome

The reduced OpenCiv3 standalone console now transpiles to native Rust and runs successfully. Its dependency closure contains **104 Python modules**, all of which pass lowering with **zero blockers**.

The native release executable completes with exit code 0 and prints the same result as the Python reference:

```text
OpenCiv3 standalone Rust console
Civilizations: 32
Cities: 0
Units: 8
```

The executable is generated at:

```text
~/.cache/py2rust-build/openciv3-standalone/target/release/py2rust-service
```

The latest verified native run took about 155.5 seconds, compared with about 4.5 seconds for Python. This is a correctness milestone, not a performance target.

## What worked

- Start with a **small alternate entry point and reduced runtime surface** rather than the full interactive application.
- Keep most changes in the transpiler. Make OpenCiv3 changes small, explicit, and predictable.
- Use Mypy/MypyC as a semantic reference, not as the Rust backend.
- Fix complete generated programs, not just isolated compilation examples.
- Run the Python reference alongside the native executable throughout development.
- Treat lowering, Rust generation, Cargo compilation, and runtime parity as separate milestones.

## Important technical lessons

### Python object identity is not Rust value identity

Expressions such as `unit is settler` cannot be mapped directly to cloned Rust records. Stable IDs work better for units, cities, and networks; coordinates work better for tiles.

Mutable collections also require real places. `&mut units.clone()` modifies a temporary and silently loses appended values. Mutating collection methods must operate on the original receiver or use copy-on-write updates and assign the result back.

Copy-on-write is often simpler than propagating mutable references through a large object graph. Visibility updates were a good example: updating a copied `TileKnowledge` and assigning it back was more reliable than making every containing record mutable.

### Type information must survive lowering

Several failures came from losing type information between stages:

- optional unions after `None` narrowing;
- optional JSON values used by `isinstance`;
- JSON numbers used in ordered comparisons;
- nested callbacks with captured variables;
- fixed tuples used as variable-length sequences;
- `Counter()` versus an ordinary empty dictionary;
- `field(init=False)` and `__post_init__` initialization.

The frontend, IR, coercions, and backend must agree on these representations. A fix in only one stage usually produces a later, less understandable failure.

### Stateful methods need explicit ownership decisions

RNG rejection sampling exposed a severe semantic bug: `MapRandom.next_range()` mutated a clone and repeatedly returned the same civilization, creating an infinite loop. Mutable receiver semantics are not optional for stateful algorithms.

Argument evaluation order also matters for Rust borrowing. Evaluating immutable arguments before mutable arguments avoids many simultaneous-borrow errors, but it is not a substitute for correct object semantics.

### Native arithmetic needs an explicit overflow contract

Noise generation intentionally uses signed 64-bit wrapping arithmetic. Checked arithmetic correctly rejected it. The general solution is explicit wrapping operations with both Python-reference and native implementations, not a noise-specific compiler exception.

OpenCiv3 must keep its ordinary Python runtime independent of the compiler installation. Compiler-only helper packages cannot be imported unconditionally by the Python project.

### Error messages must include locations

Long investigations became much faster after adding caller locations to JSON conversion and indexing errors. Every generated failure should ideally identify the Python source, generated Rust site, value, and operation.

Temporary generated-code instrumentation is useful for diagnosis, but it must never become the maintained implementation. Production fixes belong in the transpiler or small Python-source changes.

## Performance lessons

The first native builds were much slower than Python for avoidable reasons:

- complex module lookup tables were rebuilt on each use;
- removing index zero from vectors made queue processing quadratic;
- unnecessary cloning amplified memory and CPU costs;
- an empty-city fast path avoided constructing hydrology that could never be used.

Collection-valued module constants now use `OnceLock`, continent traversal uses an index cursor, and empty citizen allocation returns before hydrology construction. These are general improvements, not generated-Rust patches.

Profiling later showed that caching alone was insufficient: every cached collection read still cloned the complete table. Context-sensitive `local_read()` now borrows static collection constants for lookups and iteration while owned consumers retain clones. This reduced the ten-turn native campaign from **155.8 seconds to 4.7 seconds** (about 33×), and the reduced standalone startup to **1.65 seconds**. Python's corresponding campaign takes about 7 seconds on the same machine. The profile separated 151 seconds of initialization from only 3 seconds of gameplay, preventing premature optimization of the turn engine.

This is also a concrete whole-project optimization: the compiler must consider the constant's storage lifetime and each consumer's ownership needs together. A single global `borrowed` flag is too broad—owned returns and tuple unpacking still need materialization. Cross-module immutable sharing works best as a consumer-sensitive decision.

## Validation lessons

- The reduced OpenCiv3 audit reached **104/104 modules with zero blockers**.
- Cargo successfully builds the complete reduced release executable.
- Clean native output matches the Python baseline.
- The focused 23-test regression selection passes, covering semantic rejection, conditions, parameter ownership, parser memoization, native-source rebuilding, and signed wrapping arithmetic.
- Formatting checks use Black, Ruff, and rustfmt.

A successful application run and focused regression selection do not prove the whole compiler is regression-free. The full py2rust suite is intentionally deferred while prioritizing the working application; broader commit readiness still requires that separate validation.

## Limitations at the reduced-console checkpoint

- Native execution remains much slower than Python.
- The reduced runtime is not the full OpenCiv3 interactive application or BIQ-compatible runtime.
- Some dynamic-union and ownership representations remain compatibility mechanisms rather than a complete Python object model.
- Full-suite validation and final commit-readiness checks are deferred.
- The native declaration fixture has a separate missing `source_types.py` issue in its temporary project and should be resolved independently of OpenCiv3.

## Full-console investigation

A second native entry now exercises city founding, production selection, trade
networks, unit removal, AI movement phases, barbarian phases, and economic rounds.
It founds Rome and completes ten autoplay rounds with one city and seven units.
Rome grows to population 2 with +2 food and +3 shields and discovers Pottery once.
Autonomous settler expansion and some production/map details still do not match
Python; this is a runnable development milestone, not full parity.

The important new lesson is that collection methods need real mutable places as
well as correct function return values. Returning `GameState` does not help when
`game.cities.append()` still mutates `game.cities.clone()`. Conversely, fixing the
receiver alone does not propagate updates through functions that return only a
report. Both sides must be designed together.

Other concrete findings:

- Assigning a container into a record before filling it relies on aliasing; build
  it first and assign the finished value when using owned-value semantics.
- Optional membership must handle `None` without unwrapping it.
- Python object-identity removal is not structural-record removal; stable IDs are
  the appropriate native representation.
- Finite ranking sentinels avoid non-finite values and unnecessary string-to-float
  conversions in a finite native numeric profile.
- Location-bearing diagnostics and native backtraces are much faster than guessing
  from a complete application's final error.

## Milestones proposed at the console checkpoint

1. Finish fail-fast regression diagnosis and rerun the full suite without exclusions.
2. Verify OpenCiv3 after every general compiler change, not only during the initial milestone.
3. Reduce remaining application-specific compatibility shims where a general mechanism is practical.
4. Measure native runtime before and after each optimization, while preserving output parity.
5. Commit only after documenting test results, known limitations, and generated-artifact paths.

## Graphical migration findings

The native Godot scene now exercises real map input, city production, research,
worker jobs, advisors, ordinary turn advancement, and deterministic native
checkpoints. It is a playable graphical development shell, but still not the
complete OpenCiv3 UI or a fully Python-compatible campaign.

The main new lessons are:

- Treat state propagation as an API boundary, not as an afterthought. A method
  that reports success can still mutate only a discarded clone. Production,
  movement, research, worker jobs, turn resets, and trade offers all needed
  explicit updated-state returns or writebacks.
- Preserve established Python APIs with `*_state` variants where practical.
  Changing `move_to()`, unit production, and similar public methods to return
  tuples caused avoidable test regressions.
- Tuple unpacking can shadow an existing variable in a nested Rust block. When
  updated game state must survive a loop, use a new tuple variable and assign it
  explicitly to the outer state variable.
- Numeric unions can hide runtime cast errors. Explicit floating-point
  accumulation before integer comparison fixed worker completion failures.
- Rust clones of Python's `Random` must share state. Deep-copying RNG state makes
  choices repeat across function calls and changes the entire campaign.
- Trade sessions need both pending-offer and iteration state. Clearing only the
  local pending offer or losing `next_recipient` can recreate the same offer
  indefinitely.
- Godot input should defer commands that refresh the calling map. Immediate
  refresh during `PythonMapView.input()` caused re-entrant mutable borrows.
- GDExtension configuration is generated code too. Regeneration silently
  restored the debug library until the generator emitted release paths for both
  configurations. Performance measurements must verify the loaded artifact.
- Status reporting should be bounded and throttled. Multiline messages can cover
  controls, and cloning session state every rendered frame wastes CPU.
- Forward-referenced dataclass annotations may need an explicit runtime namespace
  during decoding. Supplying `WorldMap` in `save_codec` fixed Python save loading
  without introducing a circular module import.
- `Option.is_some()` is not the value of an optional boolean. Production scoring
  treated `Some(False)` as true and suppressed Settlers; use a plain `bool` when
  no caller needs an optional override. Invalid settler destinations also need
  their exclusion state returned, or the same site is selected repeatedly.
- Nested Python helpers that mutate captured containers need explicit native
  writebacks. The generated settlement scorer passed a clone of `blocked` to its
  helper and discarded every exclusion, so Settlers targeted city centers.
  Inlining the small helper restored the intended behavior; general closure-cell
  support remains the compiler-side solution.
- A removed unit may be absent when a phase writes back its result. Barbarian
  combat can remove the acting unit, so the phase must use an optional index
  lookup rather than assuming that every starting unit survives.
- Native autoload shims must preserve Godot initialization order. Replacing an
  audio node deferred or during `_enter_tree()` is too late or unsafe; a wrapper
  scene can synchronously activate the Python script in `_ready()` while native
  mode keeps the GDScript shim.
- Check mutation through every call layer, not only the innermost helper. Native
  world generation discarded shuffled lists, river `edge()`/`mark()` updates, and
  finally the whole `_RiverGrowth` returned by recursive `flow()`. Typed
  return-value helpers and explicit generator reassignment made the initial
  terrain and river signatures match Python exactly.
- Generic method/function return substitution currently falls back to `Json` in
  this path. Small typed shuffle helpers for indices, points, and tiles were a
  predictable application workaround; general generic return inference remains
  compiler work.
- Resource placement had the same ownership issue as rivers: `place_rare()` and
  `place_bonus()` now return the updated placement. Their correction made both
  resource signatures and every starting location match Python.
- Returning a unit from an AI step is insufficient if a nested helper mutated a
  clone. Defense fortification must set the flag on the returned unit itself;
  exhausted combat and exploration steps must include that unit as well.
- Loop variables over owned object lists are clones in the native backend.
  Player initialization must write technology and embassy updates back by index;
  otherwise missing starting technologies silently change every production
  choice. A fresh-seed production probe isolated this from RNG behavior, whose
  `randrange()` sequence now has a direct Python-compatible regression test.
- Optional containers need value truthiness, not presence truthiness. Native
  `bool(kind.worker_jobs)` became `is_some()`, so an explicit empty frozenset made
  Archers worker units and suppressed all exploration. `len(kind.worker_jobs) > 0`
  restored plan selection; audit other optional containers for the same pattern.
- Escort assignment is a reciprocal and list-wide update. Returning only a plan
  loses new mission links, and mutating one cloned unit leaves the working unit
  list stale. Explicit assignment-state returns, mission writebacks, and indexed
  working-list updates are all required before escort movement can begin.
- A movement report does not prove movement persisted. `_move_settler()` returned
  `MOVED` while discarding the cloned unit's new coordinates; returning the unit
  with the result enabled the first autonomous native city founding. Consuming
  `SettlerStep.settler` in the escort loop and rejecting non-progress steps also
  prevents an otherwise infinite CPU loop.
- Measure before retaining optimizations. Native pathfinding was about six times
  slower than Python while visibility was faster. Lightweight movement contexts,
  position maps, and cached exploration scoring produced no measurable speedup
  and were reverted. Kernel `perf` and `gdb` sampling were unavailable, so small
  deterministic `time.monotonic()` probes provided the comparison.
- Reservation cleanup should be idempotent when cloned assignment state may have
  released a tile already. Using `discard()` for citizen tile reservations fixed
  the turn-37 `set.remove` failure and allowed the native campaign to complete
  turn 40 with six cities.
- Loop-local tuple assignment can shadow outer state. `let (mut player, claimed)`
  restarted every free-research iteration with the original player, causing an
  infinite loop at turn 62. A separate claim result with explicit player
  assignment fixed it; the 100-turn campaign now completes with 23 cities.
  First-discovery checks should also exclude the acquiring civilization itself.
- Combat side effects need the moved unit before downstream validation. Applying
  the successful move before barbarian raid handling fixed the turn-44 coordinate
  error; the 50-turn campaign then completed with ten cities.
- Existing copy-on-write support can generalize beyond recursive records through
  an explicit `shared_record_names` pipeline option. Sharing `GameState`,
  `ScenarioDefinition`, `WorldMap`, `RuleCatalog`, and `TileKnowledge` reduced
  turn-10 runtime from 6.50 to 2.20 seconds and peak RSS from 299 to 149 MB.
  The exact 40-turn state is preserved and that campaign dropped from 216 to 18
  seconds. Shared defaults need named factories, and copy-on-write borrows need
  explicit read-side values at mutation sites. Sharing immutable state mattered more than repeatedly
  rewriting individual hot functions without measuring.
- `TYPE_CHECKING` compatibility imports need an import-only fallback branch.
  The project loader now skips that `else` branch while rejecting executable
  top-level statements, and a focused regression test covers it.
- RNG state serialization uses Python's 624-word MT19937 representation. Native
  `getstate()`/`setstate()` round trips preserve the sequence and reject malformed
  states. Full `.c7py` support remains pending because `save_codec.py` also relies
  on general enum and dataclass introspection; do not mistake RNG support or the
  native command journal for Python-save compatibility.
- Native command reports can include status lines after the requested report.
  Graphical dropdowns must parse only their labelled data line; treating every
  returned line as an option produced invalid civilization names. Empty option
  lists also need an explicit guard before calling `OptionButton.select()`.
- Contact sets need the same explicit player writeback as other nested record
  mutations. Copying the player, updating `contacts`, and assigning it back by
  index preserves the API and passes the diplomacy/movement regression tests.
  The standard native campaign nevertheless has no established foreign contacts
  by turn 150, so natural contact creation remains a campaign/parity investigation.
  A debug-established contact now drives the real Declare war UI and verifies
  persistence by rejecting a second declaration. The underlying general issue
  was broader than nested set mutation: `establish_contact()` and `declare_war()`
  take `GameState` by value and return no updated state. New `*_state` variants
  return the game explicitly while preserving the original Python APIs; human
  movement reapplies reported contacts and the console stores the war-state result.
  Relationship records also require keyed writeback after loop-local mutation;
  a second declaration now correctly fails with `Civilizations are already at war`.
- Government transitions need identical treatment. `start_revolution_state()`
  and `select_government_state()` preserve their original wrappers while the
  console stores returned game state. Explicit player-list writebacks make the
  native UI progress from Despotism through Anarchy to Monarchy successfully.
- AI movement reports first contacts, but those reports also need explicit
  application at the dispatcher's returned-game boundary. A single wrapper in
  `CivilizationAI._step()` covers combat, defense, exploration, workers, Settlers,
  and escorts without five divergent implementations.
- Never repeat a side-effecting expression during union coercion. The backend
  emitted one `respond_to_trade()` call per possible event type, clearing the
  pending offer on the first call and failing on the second. `clone_any()` now
  binds `__union_source` once before type branching, with a focused regression
  test and a complete campaign as end-to-end validation.
- Diagnostic state such as `CivilizationAI.last_game` must be cleared at the
  start of a new turn. Applying the previous civilization's completed phase
  while a new trade was paused made the pending session look turn-inconsistent.
- Culture accumulation returned only a border-change boolean while mutating a
  copied city. `advance_city_culture_state()` now returns the city and the
  economic round stores it before growth; border refresh also uses returned game
  state. At turn 10 this restored 10 culture per capital and increased Rome's
  open settlement-site count from 1 to the Python reference's 7. Production
  choices and barbarian RNG still diverge, so these targeted matches are not
  complete campaign parity.
- Compare worked coordinates before changing allocation or production formulas.
  Native and Python Rome work the same two tiles with the same base/overlay
  terrain and seven-turn growth, yet native yields four shields versus Python's
  five. This rules out citizen placement and growth timing; worker-job overlay
  state and job selection are the next bounded investigation. The native debug
  API now reports growth, production, worked tiles, per-tile yields, and cleared
  forests so this distinction does not require guessing from final unit counts.
- Worker jobs have three independent state boundaries: assignment must return
  the unit and game, end-turn progress must not shadow the outer game in a loop,
  and `_complete_state()` must return the terrain-mutated game. Returning only a
  `JobCompletion` left an immutable input reference and silently discarded every
  road and mine. With all three paths connected, Rome matches Python's five
  shields, ten stored shields, Archer production, road/mine flags, and the exact
  turn-10 world terrain signature. Barbarian spawning still differs.
- History lists need keyed writeback and a returned game just like other nested
  collections. `record_player_history_state()` restores native score reporting:
  Rome, China, and Carthage now match Python's turn-10 area, population, score,
  and culture exactly. Korea still reflects exploration/RNG divergence.
- Backend annotation parsing now accepts `T | None` and ordinary `A | B` in
  library contracts, and RNG state functions are re-exported from the runtime
  crate. This enables native RNG-index diagnostics: turn 1 has identical index
  100, while turn 2 diverges (143 native versus 115 Python). Direct native
  `unit_sight()` includes the same mountain tiles as Python, but the aggregated
  Korea knowledge omitted them. Re-running aggregation on the final state
  restored the exact set, proving that the economic round lacked a guaranteed
  final visibility refresh. An unconditional round-boundary `update_visibility()`
  now preserves all 27 Korea tiles. The subsequent RNG divergence is separate.
- `reevaluate_priorities_state()` must return the player: otherwise the native
  countdown never decreases and every civilization rerolls priorities each turn.
  The phase-by-phase RNG trace then matched exactly through turn 3's AI phases,
  including the first Warrior spawn. Preserve state-returning mocks in controller tests.
- Worker completion must use the acting unit's incremented progress, not the stale
  clone still stored in `game.units`. Forest-clearing also needs explicit cleared
  set, city-shield, and outer-loop game writebacks. These fixes restore China's
  forest award and the expected production RNG consumption at that phase.
- `Random.setstate()` follows the compiler's borrowed-tuple convention. Runtime
  library tests now advance 136 MT words and verify both `random()` and
  `randrange()` after restoration. Phase traces show identical active state
  through turn 4's AI phases, but cloned draws diverge after the barbarian event;
  this remains an open state-boundary investigation, not a shuffle-rule change.

Current validation includes real mouse selection/movement, worker assignment,
production and research changes, release crate tests, generator tests, and a
turn-20/turn-10 checkpoint round trip. The consolidated regression pass covers
154 OpenCiv3 tests, with two skips and one unrelated visibility test deselected.
Later campaigns remain slower and are not semantically identical to Python, so
successful graphics smoke tests must not be reported as full campaign parity.
The longest verified native graphical campaign now reaches turn 150 with 204
units and 34 cities, researching Education in 350 AD. Natural foreign contacts
and AI trade offers are active, and all four civilizations retain territory and
population. It completes in 430.89 seconds with 152,108 KiB peak RSS and no
native turn error. A coordinate-based waiting set allowed a Settler mission to be
assigned an escort twice when units were stacked; checking `mission.escort`
before assignment fixed the turn-74 failure. Interactive trade responses must
also commit `ai.last_game`; otherwise the proposing civilization appears
unplayed and repeats the same offer. Native autoplay now pauses for Accept and
Decline controls, and both paths resume at turn 39. Resuming a turn is not proof
of deal execution: `execute_deal_state()` and `acquire_technologies_state()` are
also required to persist gold and advances. Carthage's 6-gold offer now raises
Rome's treasury from 10 to 16. Recurring agreements need the same treatment:
`register_deal_state()` and `sign_peace_state()` write both relationship records
and return the game. A native smoke retains the initial peace and a gold-per-turn
deal. Autoplay checkpoints must record completed iterations, not requested turn
counts. Otherwise replay advances beyond a pending offer and fails before the
player can respond. Pending-aware replay now preserves the offer through save
and load. Slice deletion also needs a real mutable place: generated
`city.residents.clone().drain(...)` discarded the population sacrifice. Assign
the sliced residents back, return the city, and store it through `HumanCities`.
The native hurry smoke now completes Barracks and reduces Rome from 5 to 4.
A fresh 100-turn campaign with interactive trade and recurring deals completes
with 154 units and 34 cities in 164.59 seconds and 152,136 KiB peak RSS.
Union field selection must also evaluate its source once. Cache the evaluated
value and a borrow before member-specific downcasts; nested temporary unions
otherwise fail Rust lifetime checks or repeat side-effecting calls. The same
single-evaluation binding now covers union-to-union conversion and is exercised
by the pending-trade checkpoint round trip. Numeric unions use the same binding
for their float and integer branches, with worker assignment as a runtime check.
Do not expand copy-on-write sharing blindly. Shared `Tile` records slowed the
same ten-turn campaign from 2.20 to 2.39 seconds with no memory improvement, so
that experiment was reverted; shared state is useful only for the measured large,
mostly immutable records. Python-save compatibility can be built incrementally:
native gzip/JSON inspection now validates a real version-37 `.c7py` envelope,
without claiming that its full game state is loadable. BIQ records are
size-prefixed, not fixed four-byte values. The native parser now honors those
sizes and extracts validated WMAP dimensions end to end. Do not replace Python
resident identity with structural equality: stale copies would become valid.
Keep identity-based APIs and add index-based native choices and assignment.
The city dialog now assigns a real Tax Collector specialist. Diplomacy needs
refusal fields written by key after relationship loops: war is rejected until
turn 8, then peace succeeds. This is a robustness
milestone, not evidence of exact late-campaign Python parity.
- A BIQ record-count limit must come from the input size, not an arbitrary section
  cap: a normal 60×60 map already has 1,800 TILE records. The native reader now
  decodes WMAP/TILE/SLOC into typed map data and initializes an ordinary game
  session. The 60×60 synthetic smoke loads eight starting units, founds Rome,
  and advances a turn. This currently combines the imported fixed map with the
  standalone rules; BIQ civilizations and rules remain separate conversion work,
  and no real BIQ fixture has been verified. CITY and UNIT records now import
  ownership, names, population, buildings, prototypes, experience, and positions.
  Initial city allocation must retain `allocate_citizens_result()`; the wrapper's
  intentionally discarded return value is not interchangeable under native value
  semantics. The smoke verifies Roman Ostia, a placed unit, a second founded city,
  and a completed turn. Do not reuse numeric BIQ catalog indices with another
  ruleset: standalone prototype 1 is a Worker while the BIQ fixture's prototype 1
  is a Warrior. RACE/PRTO/BLDG names now translate owners and placed-object
  references; scenario-specific rule values still need full conversion. LEAD
  records use variable-width starting-unit and technology arrays: all subsequent
  fields must be computed from both counts. Native import now honors fixed and
  seeded random assignments, human eligibility, treasury, starting units, and
  advances; the smoke reports 50 gold and known Alphabet/Warrior Code. GAME
  offsets likewise depend on its civilization count. Start date, allowed
  civilizations, victory flags, turn limit, and map visibility now import.
  Dictionary-value iteration does not retain native mutations: initial reveal
  must assign each returned `TileKnowledge` back by owner. The fully visible
  60×60 fixture correctly has 1,800 known tiles and 29 actively visible tiles.
  Rule conversion can be incremental without silently mixing numeric namespaces:
  decode each catalog's names and values together, then override matching
  standalone records with `dataclasses.replace()`. TECH now applies cost,
  prerequisites, effects, era, icon, and position; the active native Alphabet
  reports the fixture's cost 1 and era 2 rather than merely parsing those fields.
  PRTO core values use the same override path. Verify them through initialized
  units as well as decoder assertions: the fixture's Warrior has two movement and
  three HP (base two plus its imported bonus), and campaign setup still succeeds.
  BLDG prerequisites and obsolescence must be translated through TECH names just
  like LEAD advances. Ostia's active Barracks verifies cost, culture,
  maintenance, defense, and its translated Alphabet prerequisite after import.
  TERR has a variable resource bitmap before its fixed fields; include its byte
  length in every offset and translate both base and overlay tile references by
  name. Compare raw terrain yields before diagnosing government modifiers: the
  fixture's raw 3/2/1 becomes 2/2/2 under its active penalty and trade bonus.
  GOOD references need the same name translation as terrain. Resource prerequisites
  use TECH names, and bonuses compose with terrain before government modifiers:
  worked Cattle reports its imported 1/2/3 bonus and a final 3/3/4 yield.
  Scenario-backed command journals must persist the scenario identity, not just
  civilization and difficulty. A BIQ checkpoint now stores its source path,
  rebuilds the imported map/rules, then replays commands. The round trip retains
  the 3000 BC calendar, 50 gold, Ostia, founded Rome, and active rule overrides.
  RACE attributes follow era-dependent animation records, so their offset depends
  on ERAS count as well as city/leader name counts. Imported traits, aggression,
  starting TECH references, and king PRTO references now replace standalone
  civilization values; Rome's live known-advance list changes accordingly.
  DIFF is a fixed-name record followed by fourteen balance integers. Import all
  fourteen together and translate each LEAD difficulty by name; the native smoke
  verifies the active corruption and AI cost factor after a checkpoint round trip.
  GOVT has variable-length relation records before its economic tail. Preserve
  standalone title/relation tables initially, but compute the tail from relation
  count and import the core values. LEAD government and prerequisite TECH
  references need name translation; active hurry/science/worker values verify it.
  PRTO ability/strategy/domain flags and GOOD requirements belong to the same
  catalog override, not to placed-unit state. The native Warrior verifies all
  four fields after reload; no generated Rust was edited to add them. PRTO orders
  occupy twenty bytes, while the current `UnitOrder` model uses the low bits;
  decode the low 64 bits explicitly rather than reading a signed four-byte chunk.
  The smoke verifies BOMBARD and BUILD_CITY through real city founding. RULE has
  variable spaceship and culture-level arrays before its economic tail. Import
  the core global values with both offsets and translate unit/resource/difficulty
  references; explicit LEAD treasury still takes precedence over global treasury.
  EXPR contains base HP and retreat bonus, not a second HP bonus. Translate placed
  experience by name and verify final HP through both the experience level and
  PRTO bonus: the fixture's Warrior has 5 HP and its Settler has 4. CTZN uses the
  singular name as catalog identity and TECH names for prerequisites. The default
  Laborer's imported output values are visible in the active rules after reload.
  BLDG effects are sixteen bytes, but the current runtime integer representation
  covers the low 64 bits; decode those explicitly and document the high-bit limit.
  Required GOVT/GOOD references use name translation just like TECH prerequisites.
  TERR permission bytes are packed separately from its unaligned integer fields;
  decode them by width rather than treating the entire tail as i32 values. The
  active terrain now verifies city permission and landmark yields/defense too.
  WMAP civilization count, distance, and resource IDs belong to the map rather
  than the RACE catalog. Keep those variables distinct during slot assignment;
  the native world now retains all three after a checkpoint round trip. GAME
  civilization IDs come after seven duration/increment pairs, not immediately
  after the basic options. The custom one-year scale advances 3000 BC to 2999 BC
  and survives checkpoint replay. The GAME alliance-war matrix has sixteen
  directed entries for alliance IDs 1–4. Alliance IDs precede allowed-civ IDs,
  and both arrays use the same count; victory type and war flags precede them.
  RACE city-name records shift every later leader, animation, and attribute
  offset. Decode and apply those names with the same variable-layout pass; Rome
  now uses its BIQ city list after checkpoint reload. Python `.c7py` parsing does
  not require Python dataclass introspection: use handwritten Rust schema decoding
  against generated public records. Reject unsupported non-empty state explicitly.
  The first real v37 standalone load restores map/players/units/visibility/RNG and
  advances to four founded cities; city and AI-plan schemas are the next increment.
  City restoration is most useful as a complete record: residents/worked tiles,
  buildings/culture, production, stored food/shields, and history all interact.
  The real four-city v37 save now resumes at turn 1 and advances to turn 2.
  Diplomacy restoration includes recurring deals immediately: even a newly met
  civilization has a permanent peace record. Decode all deal enums and fields,
  then verify the restored China contact through another turn. AI plans are a
  tagged union, not a single record: restore Combat/Defense/Exploration/Worker
  paths and MissionTask enum values into `Box<dyn Any>`. Strategy updates retain
  priorities, weights, and optional declarations. All four real WorkerPlans now
  appear in the native report and resume normal turn processing. SettlerMission
  restoration also retains destination, escort, and excluded points; both movement
  destination fields use the same optional-point decoder. A real mission save now
  reports build_city at its original coordinates and advances normally. Do not
  duplicate BIQ decoding inside the save loader: initialize `.biq`-sourced saves
  through the existing native importer, then restore gameplay. The BIQ save now
  resumes with its 3000 BC calendar and advances to 2999 BC. Recent save migration
  can stay small and schema-driven: v34–36 need only player defaults for city
  losses, victory points, and golden ages. All three versions now load and advance;
  older schemas remain rejected rather than receiving incomplete upgrades. v30–33
  add only terrain sight/base/passability defaults, global improvement draw order,
  and unit facing; these migrations are also verified through real turn advancement.
  v24–29 similarly add unit producibility and building population/wall fields.
  Keep migrations additive and test the oldest version in each group through play.
  Pre-24 saves need defaults across every rule catalog, not just fields used by
  the current smoke. A shared Rust migration now supplies all of them, including
  healing and wealth rules, and v23 advances with cities and plans intact. Full
  version coverage also requires tile metadata, known-terrain reconstruction,
  player order, calendar labels, anarchy, and v1 relationship deals. Standalone
  v1–37 now load and advance; pre-25 BIQ saves remain explicitly rejected because
  their placement and victory-flag migrations are separate work. GOVT relations
  are variable-length and precede the economic tail; decode their count/triples
  and all ruler-title pairs in the same pass. BIQ saves use this exact API too,
  so expand every call site together and verify both smoke paths. PRTO stealth
  targets shift crater, worker-strength, and air-defense fields by four bytes each.
  Decode f32 worker values explicitly and include offsets/record lengths in binary
  errors; this caught the fixture's missing four-byte tail immediately. Pre-25
  BIQ tile migration must compare raw city/colony values before swapping; do not
  reverse every placement blindly. Pre-36 victory recovery uses raw GAME flags
  and current king ownership. The v24 smoke verifies the 2/1 swap and flag 65536.
  Verify RNG rules against the actual CPython implementation before changing them:
  `_randbelow` uses bit-length(upper), and wide getrandbits words are low-first.
  Both speculative RNG changes were reverted; runtime tests cover these boundaries.
  The barbarian fortify divergence was instead ordinary value loss: `fortify_unit`
  and `wake_unit` need state-returning variants whose result replaces the unit.
  Native barbarians now fortify correctly, but full ten-turn parity remains open.

- Original Civ III art needs format-correct decoding, not placeholder substitutions. PCX byte 2 is
  the RLE encoding marker and byte 3 is bits per pixel; dimensions come from the bounding rectangle,
  and rows must be decoded using the header stride before removing padding. FLC frames must retain
  their full dimensions and original-canvas anchor offsets rather than being cropped to icon size.
  Palette clothing belongs in a separate modulated layer, with Civ III shadow and transparency indices
  preserved. Map rendering should consume `Tile.texture_file` and `Tile.texture_index`, then include
  the same neighboring terrain coverage as the Python renderer. Resolve asset paths case-insensitively
  on Linux. Verify the normal title-screen-to-game path with a fresh screenshot: `cargo test` alone may
  not refresh the GDExtension shared library used by the game, and a smoke flag does not necessarily
  imply that a screenshot was written.

- For renderer parity, share the Python draw planners instead of porting each algorithm to Rust. A
  fixed-width display list can carry ordered texture/atlas rectangles, FLC art and direction, city
  labels, tint indices, and primitive rectangles through the native API. The Godot integration then
  only decodes assets and executes commands. Native value semantics make captured or helper-argument
  mutations easy to lose: return updated dictionaries/lists and avoid loop-local shadowing of an
  accumulated string table. Civ III's terrain hash needs modulo-32-bit multiplication; 16-bit limbs
  preserve the exact hash without triggering checked-i64 overflow. Missing dynamic-JSON fields become
  JSON null rather than Rust `None`, so texture fallbacks should test the value's actual type. Match
  the media catalog's root fallback for palettes and use Godot viewport captures from identical game
  states—not external desktop screenshots or unrelated random starts—to assess visual parity.

- Interface parity needs the original scene behavior as well as original images. The C# diplomacy code
  uses the advisor atlas with a 115×115 crop scaled by 1.7, while city controls belong along the bottom
  of the city background. A `Window`/`ConfirmationDialog` can force direct `TextureRect` children to
  full size; a fixed `Control` frame marked `top_level` preserves the intended leader crop and position.
  Godot resource paths are case-sensitive on Linux, and new PNG resources may need a headless import.
  Keep a leader-specific catalog filename instead of adding another default `PediaIcons.txt`: adding a
  default catalog changes unit-art precedence and can break existing overrides. Verify city production,
  science contrast, advisor backgrounds, leader dialogs, and option selection through real saved-game
  screens rather than only checking that files decode.

- Build the city screen from one typed snapshot instead of reimplementing economy formulas in GDScript. Include
  residents, worked tiles, buildings, connected resources, garrison, culture, and yield breakdowns, and reuse the
  existing production/citizen commands for edits. The map display list can carry yellow worked-tile diamonds using
  the same camera geometry as the world renderer. Godot's JSON parser turns numbers into floats, so format integral
  values explicitly; exported Rust `f32` methods also require float literals from GDScript. Place the map in a clipped
  `Control` frame at the background's map rectangle, hide the legacy controls after copying their options, and verify
  real production, citizen, double-click, and drag flows. Avoid redundant `int()` conversions for `IntEnum`, optional
  tuple unpacking, and `list(optional_tuple)` in transpiled snapshot code; direct enum/tuple JSON values already retain
  the intended representation.

- Unit selection must retain both the selected ID and controller-local queue state. Reuse `HumanUnits.select_tile`,
  `next_unit`, `wait`, and `after_order`, but put their actual mutations in state-returning variants: a wrapper that
  merely calls a mutating method still loses that mutation when generated Rust clones the receiver. Return the updated
  controller from the method containing the assignments, then replace `ConsoleSession._units`. Synchronize the map's
  selected ID during every render refresh instead of treating a click as the only selection source. The native HUD
  should read the same snapshot after commands, expose stack count/HP/moves/current orders, disable impossible orders,
  and use real Next/Wait/Center methods. Verify with an actual two-unit tile: repeated clicks should alternate Worker
  and Archer, and movement should advance or clear selection according to `after_order`.

- Match the original production-menu interaction, not merely its data. The current-production button belongs at
  `(906,515)` and its menu opens upward at the right side of the map. Reuse `HumanCities.options` and
  `production_labels` so each row has an icon and a rules-derived turn estimate; selecting a row should apply that
  exact option and rebuild the city screen. Use full FLC frames for the large unit preview rather than stretching
  `units_32.pcx`, while compact 32-pixel icons are appropriate for menu rows. Expose those frames through the shared
  `SpriteAtlas`, retaining base and civilization-tinted clothing layers. Verify both a unit and a building selection,
  and inspect the final menu to confirm that icons and turn estimates are actually visible.

- Optional values must remain optional during JSON coercion. The compiler's general optional-projection path used to
  unwrap `int | None` before serialization, so Wealth failed because its production cost and turns are null. Handle
  optional-to-JSON conversion before mandatory projection and verify real `null` output for both fields; the same fix
  covers stalled food growth and other nullable snapshots. Production rows should respond on the initial mouse press,
  and their `pressed` signals should be exercised rather than only calling the selection helper. Disable Hurry for
  Wealth and describe it as converting production to gold instead of showing a completion estimate. City double-click
  hit testing should cover the visible 166×95 sprite and label, not only the exact isometric tile diamond; verify an
  off-center click on the sprite as well as the tile center.

- Port the city yield-row layout from C# rather than using one left-aligned icon loop. Corrupt shields and consumed
  food start on the left; useful shields and surplus food start on the right. Divide the remaining width by total
  icons, cap steps at icon width, and reserve the same 100-pixel separator when the left group is nonempty. Disable
  PCX unit-shadow handling for the city background: palette indices 240–255 otherwise turn the blue production bar
  into black speckles. Verify both icon placement and the cleaned background in an actual city screenshot.
