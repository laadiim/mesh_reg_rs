# Testing

There are three kinds of check, from the most to the least trustworthy.

## 1. Known answers

The C# tests check against surfaces whose curvature is known exactly. Port them together with the
code they test, and keep their tolerances.

| surface | `kMin` | `kMax` | what it catches |
|---|---|---|---|
| plane | 0 | 0 | NaN on a flat surface |
| sphere, radius R | 1/R | 1/R | NaN where all directions are equal; the sign convention |
| cylinder, radius R | 0 | 1/R | wrong principal directions |
| torus | varies | varies | wrong values where curvature changes |
| saddle | negative | positive | mixing up signed and absolute curvature |

If a test fails, do not loosen the tolerance first. The C# project's `CLAUDE.md` explains, under
*Testing approach*, why some tolerances are what they are.

Registration is tested by moving a mesh by a known motion and checking that the program finds the
inverse.

## 2. Comparison with C# on real scans

Run both programs on the same file with the same options and compare.

- **Must match exactly:** counts such as vertices, triangles, boundary edges and repairs.
- **Must match within a tolerance:** curvatures, positions and transforms.
- **May differ:** where a line starts or ends, if a value sits right on a threshold. Understand
  each difference before accepting it.

Known counts from the C# project:

| file | expected |
|---|---|
| `hip1.obj` | 2 bow-tie vertices, 4 isolated vertices |
| `hea1.obj` | 3 isolated vertices |
| `cha1.obj` | 32 non-manifold edges, 221 bow-ties, 23 isolated, 4257 degenerate faces |
| `cha2m.obj` | 70 non-manifold edges, 499 bow-ties |

To see the C# result for one file, run this in `../mesh_registration`:

```bash
dotnet run -c Release --project src/MeshRegistration.Cli -- inspect data/hip1.obj
```

## 3. Determinism

Run the same command twice into two directories and compare them with `diff -r`. There must be no
difference, apart from measured times. Repeat with `RAYON_NUM_THREADS=1` to check that the number
of threads does not matter.

## Where tests go

- **Next to the code**, in `#[cfg(test)] mod tests` at the end of the file: tests of one type. They
  can also reach private functions.
- **In `tests/`**: tests of several modules together, such as tracing on a cylinder.
