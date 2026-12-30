# From C# to Rust

Read this before porting a file. The first part lists places where code that *looks* the same
behaves differently. The second part maps C# constructs to Rust ones.

## Traps: looks the same, behaves differently

### `Math.Min` / `Math.Max` and NaN

If either argument is NaN, C# returns NaN. Rust's `f64::min` and `f64::max` return *the other*
argument, so a NaN disappears silently. Where the C# code relies on a NaN surviving until a check,
test for it explicitly with `is_finite()`.

### `double.Epsilon` is not `f64::EPSILON`

C#'s `double.Epsilon` is the smallest positive number, about 5e-324. Rust's `f64::EPSILON` is the
gap between 1 and the next larger number, about 2.2e-16. The equivalent of the C# one is
`f64::from_bits(1)`.

### Rounding

`Math.Round(2.5)` is `2` in C#: halves go to the even number. Rust's `2.5_f64.round()` is `3`. The
equivalent is `round_ties_even()`. It matters in `AnalyticShapes` and `ColorRamp`.

### Sorting

- C#'s `Array.Sort` and `List.Sort` do not keep equal elements in their original order. Rust's
  `sort_by` does; `sort_unstable_by` does not. `MeshBuilder` sorts edges by a key that every shared
  edge has at least twice, so the order of corners inside such a group can differ from C#. In Rust,
  sort by `(key, corner)` so that the order is defined.
- `f64` has no built-in total order in Rust because of NaN, so `values.sort()` does not compile.
  Use `sort_by(|a, b| a.total_cmp(b))`. `total_cmp` puts −0.0 before +0.0 and positive NaN last;
  C#'s `CompareTo` treats the zeros as equal and puts NaN first.

### Integer types

- C# uses `int` for indices; Rust indexes with `usize`. Store indices as `u32` to keep arrays small
  and convert when indexing.
- C# uses `-1` for "none" (`Opposite(c)`, `IncidentCorner`). Use `Option<u32>` in function results,
  so the compiler makes every caller handle the missing case.
- Going below zero panics in a Rust debug build and wraps around in a release build. Watch loops
  that count down and expressions like `samples.len() - 1` on an empty list.

### `Vec3` division

C# computes `v / s` as `v * (1.0 / s)`, not as three divisions. The last digit can differ. Keep the
C# form so that results stay comparable.

### Random numbers

`new Random(seed)` in .NET is a specific algorithm (Knuth's subtractive generator), and no common
Rust crate produces the same numbers. `sw-test`, `reg-test`, `pair-test` and `register` draw their
start points from it. Port the generator by hand (it is short), so that the same seed gives the
same start points and the results can be compared line by line. Check it against numbers printed by
C#.

### Mathematical functions

`sin`, `cos`, `atan2` and `hypot` may differ from .NET in the last digit. Compare results with C#
using a tolerance. Byte-identical output is required between two runs of the *Rust* program, not
between Rust and C#.

### Text output

- Rust has no `G6` or `G9` format (significant digits). `{:.6}` means six digits *after the decimal
  point*, which is wrong for models 0.13 units across. This needs a small helper function.
- `{}` on an `f64` prints the shortest text that reads back as the same number.
- Wrap files in `BufWriter`; otherwise every small write is a separate system call.

### Parallel sums

Floating-point addition depends on the order. `rayon`'s `.sum()` splits the work differently from
run to run, which breaks invariant 5. Compute in parallel into a `Vec` by index with `collect()`,
then add up sequentially, as the C# code does.

## Dictionary

| C# | Rust | note |
|---|---|---|
| `readonly record struct Vec3` | `#[derive(Clone, Copy, Debug, PartialEq)] struct` | `Copy` gives the same pass-by-value behaviour |
| `operator +` | `impl Add for Vec3` | one trait per operator |
| `a += b` | needs `impl AddAssign`, or write `a = a + b` | C# derives `+=` from `+`; Rust does not |
| `sealed class` holding data | plain `struct` | owned by one variable, passed as `&T` |
| `static class` with methods | module with functions | no wrapper type needed |
| `ReadOnlySpan<T>` | `&[T]` | |
| `Span<double> a = stackalloc double[36]` | `let mut a = [0.0; 36];` | an array lives on the stack |
| `List<T>` | `Vec<T>` | |
| `T?`, `null` | `Option<T>` | |
| exceptions | `Result<T, E>` and `?` | an error is a return value the caller must handle |
| `ArgumentException` for a caller's mistake | `assert!` or `panic!` | for bugs, not for bad input files |
| `enum` | `enum` | a Rust enum can also carry data |
| `[Flags] enum` | small struct around `u8` with constants | |
| record with default options | `struct` with `impl Default` | `Options { step: 0.5, ..Default::default() }` |
| `Parallel.For` writing by index | `par_iter().map(…).collect()` | keeps the order |
| per-thread scratch objects | `map_init` | |
| LINQ | iterators | |
| `[Fact]` | `#[test]` | |
| `[Theory]`, `[InlineData]` | a loop over cases inside one test | |
| `Assert.Equal(a, b, tolerance)` | `assert!((a - b).abs() <= tolerance)` | |
| `/// <summary>` | `///` in Markdown | `cargo doc` builds the pages |

## Ownership in this project

Most of the pipeline is easy on the borrow checker: each stage reads immutable input and returns
new output. `TriangleMesh` is created once and then only borrowed (`&TriangleMesh`).

Types such as `ShapeOperatorField` and `LineTracer` keep a reference to the mesh in C#. In Rust they
hold `&'a TriangleMesh`, where the *lifetime* `'a` tells the compiler that the mesh must outlive
them.
