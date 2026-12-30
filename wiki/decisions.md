# Decisions

One entry per decision: what was chosen, why, and what would change it. The newest is at the top.
Claude proposed the entries marked *proposed*; they become *accepted* once the user agrees.

## 2026-12-30: No `core` module (*accepted*)

`Geometry`, `Numerics` and `Mesh` from the C# project `MeshRegistration.Core` sit directly under
`src/`. `Core` held no code of its own, so an extra level would only make paths longer. The name
would also clash with Rust's built-in `core` library.

## 2026-12-28: One package instead of a workspace (*accepted*)

The four C# projects become modules of one Cargo package. That means one `Cargo.toml` and no
versions to keep in step. The cost is that the compiler does not check the dependency direction
between modules. Split it into a workspace if compile times become annoying.

## 2026-12-28: Same algorithms first, improvements later (*accepted*)

The port keeps the behaviour of the C# version, including its default parameters. If the algorithm
changed at the same time as the language, a different result could mean a bug or an improvement, and
there would be no way to tell which.

## 2026-12-28: Results match C# within a tolerance, not byte for byte (*accepted*)

Mathematical functions can differ in the last digit between .NET and Rust. Two runs of the Rust
program must still be byte-identical.

## 2026-12-28: Port .NET's random generator (*accepted*)

The same seed then gives the same start points in both programs, so registration results can be
compared directly. It can be replaced once the port is finished.

## 2026-12-28: Hand-written numerics

Carried over from the C# project: no linear algebra crate.

## 2026-12-28: Claude edits only `CLAUDE.md` and the wiki

The user writes all the code; Claude reads, explains and proposes. Claude keeps the notes up to
date itself. At first Claude could not edit anything; the user opened up these files the same day.
See the working rules in `CLAUDE.md`.
