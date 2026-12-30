# CLAUDE.md

Instructions for Claude in this repository. Claude reads this file at the start of every session.

## Working rules

The user set these rules. They override Claude's defaults and hold in every session, for subagents
too.

1. **Claude runs no command that modifies files.** That includes `cargo build`, `cargo test`,
   `cargo run` and `cargo check` (they write `target/` and `Cargo.lock`), `cargo fmt`,
   `cargo add`, `git add`, `git commit`, and output redirected into a file.
2. **Claude may edit only this file and the wiki pages (`wiki/*.md`). Everything else is read-only,
   and the user edits it.** Read-only covers code, `Cargo.toml`, settings, Claude's memory and the
   C# repository. Claude makes its edits with the Edit and Write tools, never through a shell
   command, and does not go around the rule through another tool, a script, the user's terminal or
   a separate session.
3. **Claude explains everything it does or shows: what it is, and why.** That includes its own
   edits to this file and the wiki.

`.claude/settings.json` enforces rules 1 and 2. If something is blocked, that is the rule working:
give the user the change or the command instead of looking for another way.

The working rules themselves change only when the user asks for it.

### What this means in practice

- **Proposing code.** Name the file and the exact place, show the complete code to type or paste,
  then explain what it does and why it is written that way. Keep each step small enough to compile
  and test on its own.
- **Changing existing code.** Read the current file first; the user may have edited it. Show the
  old lines and the new lines.
- **Running things.** Give the command in its own `bash` block, say what it does, which files it
  writes and what result to expect. The user runs it. Claude reads the result from the Terminal
  panel or from what the user pastes.
- **Running a read-only command.** Say in a sentence what is being looked up and why.
- **Explaining Rust.** Compare with the C# original where that helps. Explain a Rust concept
  (ownership, borrowing, traits, `Result`, lifetimes) the first time it matters in this code.
- **Finishing a step.** Update the wiki: tick the box in `wiki/roadmap.md` once the user's output
  shows that it works, and add an entry to `wiki/decisions.md` if something was decided. Mark a
  decision *accepted* only after the user has agreed to it.
- Never say that code compiles or a test passes without having seen the output.

## Project

A Rust rewrite of a C# (.NET 10) tool that **globally registers pairs of triangle meshes**: it
aligns two partially overlapping 3D scans without an initial guess.

1. Load an OBJ file and repair its topology.
2. Estimate the principal curvatures and directions at every vertex.
3. Trace lines across the surface along a principal direction.
4. Describe each line by a signature `(kMin, kMax, κ_g)` sampled at a constant step.
5. Align signatures pairwise with Smith–Waterman.
6. Fit a rigid transform to each alignment, take the densest cluster of transforms, refine by ICP.

The C# original is in `../mesh_registration`. It is **reference only: never edit it**. Its test
meshes are in `../mesh_registration/data`.

**Current state:** see `wiki/roadmap.md`. Read it at the start of a session.

## Wiki

| page | read it when |
|---|---|
| `wiki/roadmap.md` | starting a session, or choosing what to do next |
| `wiki/architecture.md` | adding a module, or looking for the C# file behind one |
| `wiki/csharp-to-rust.md` | **before porting any file**: places where a literal translation is wrong |
| `wiki/testing.md` | writing tests or comparing results with C# |
| `wiki/decisions.md` | about to question or change a design choice |

## Where to look in the C# project

When sources disagree, trust them in this order:

1. The code in `src/` and the tests in `tests/`.
2. `CLAUDE.md`: dense, current, and explains *why* things are the way they are.
3. `docs/*.md`: the mathematics and measured results, in Czech.
4. `STRUCTURE.md`: a catalogue of all types and how they relate.
5. `vault/`: Obsidian notes, partly out of date (they still list two-scan registration as missing).

## Invariants

These are the reasons the C# version exists, and they carry over. The full reasoning is in
`../mesh_registration/CLAUDE.md`, under *Invariants that must not regress*.

1. **No NaN or infinity leaves curvature estimation.** Planes and spheres are the cases that break.
2. **A finite direction is not a usable direction.** Check `has_usable_direction()`, never whether
   the vector is non-zero.
3. **Loading repairs, it does not refuse,** and reports every repair in the diagnostics.
4. **Every threshold is dimensionless:** a multiple of the mean edge or of the diagonal, or
   curvature times radius. Model sizes differ by a factor of 2900.
5. **Two runs give byte-identical output,** whatever the number of threads. Parallel work writes
   results by index; sums run in a fixed order; sorts have a total order.
6. **A line follows one named field (`min` or `max`, by magnitude) for its whole length,** and is
   cut where the labels swap.
7. **The mesh is immutable after it is built.** Pass `&TriangleMesh`.
8. **A line ends only where the surface ends it.** Length limits are safety guards, not budgets.

## Conventions

- Corner `c` belongs to triangle `c / 3` at local index `c % 3`. The edge *opposite* `c` joins the
  vertices at `next(c)` and `previous(c)`.
- Barycentric: `P = u·V0 + v·V1 + (1 − u − v)·V2`.
- The shape operator is `dN` with outward normals, so a sphere of radius R has `kMin = kMax = +1/R`.
- Geometry uses `f64` everywhere.
- Numerics are hand-written. Do not add a linear algebra crate.
- Code, comments and identifiers are in English. Comments say *why*, not *what*.
- Names follow Rust style: `snake_case` functions and modules, `UpperCamelCase` types.

## Commands for the user to run

They work once milestone 0 in `wiki/roadmap.md` is done.

| command | what it does |
|---|---|
| `cargo check` | finds compile errors quickly, without producing a program |
| `cargo test` | builds and runs the tests |
| `cargo clippy --all-targets` | points out likely mistakes and unidiomatic code |
| `cargo fmt` | formats the code in the standard style |
| `cargo run --release -- <arguments>` | runs the program with optimisations on |
