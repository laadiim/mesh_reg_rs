# Architecture

This is the planned layout. Update it when the code turns out differently.

## One package, a library and a small program

The C# solution has four projects. Here they become modules of a single Cargo package:

```
Cargo.toml
src/
  main.rs            the program: calls the command line code, nothing else
  lib.rs             the library: declares the modules below
  geometry/          vec3, mat3, rigid_transform, bounding_box, tangent_frame,
                     segment, point_grid, kd_tree
  numerics/          sym2x2, sym3x3, symmetric_eigen
  mesh/              triangle, triangle_mesh, surface_point, topology,
                     builder, diagnostics, analytic_shapes
  curvature/         sample, shape_operator_field
  tracing/           surface_walker, seed_selector, line_tracer, traced_line
  matching/          signature, smith_waterman, signature_matrix, experiments
  registration/      rigid_fit, candidates, metric, density, icp, mirror_check, stages
  io/                obj_reader, export/
  cli/               one file per command
tests/               tests that use the library from outside
```

`lib.rs` and `main.rs` are separate because tests in `tests/` can only use a library, not a program.

## Who may use whom

```
geometry, numerics  ←  mesh  ←  curvature  ←  tracing  ←  matching  ←  registration  ←  io  ←  cli
```

A module uses only modules to its left. In C# the compiler enforced part of this through project
references. Inside one Rust package it does not, so check the `use` lines when reviewing.

`io` stands so far right because its exporters write algorithm results such as traced lines. The OBJ
reader itself needs only `geometry` and `mesh`.

## Where each part comes from

| Rust module | C# source under `../mesh_registration/src/` |
|---|---|
| `geometry` | `MeshRegistration.Core/Geometry` |
| `numerics` | `MeshRegistration.Core/Numerics` |
| `mesh` | `MeshRegistration.Core/Mesh` |
| `curvature` | `MeshRegistration.Algorithms/Curvature` |
| `tracing` | `MeshRegistration.Algorithms/Tracing` |
| `matching` | `MeshRegistration.Algorithms/Matching` |
| `registration` | `MeshRegistration.Algorithms/Registration` |
| `io` | `MeshRegistration.IO` |
| `cli` | `MeshRegistration.Cli/Commands` |

`../mesh_registration/STRUCTURE.md` lists every type with its role.

## Planned dependencies

Add each one only when the milestone that needs it starts.

| crate | for | milestone |
|---|---|---|
| `clap` | command line arguments (C#: System.CommandLine) | 3 |
| `rayon` | parallel loops (C#: `Parallel.For`) | 4 |
| `serde`, `serde_json` | JSON reports (C#: System.Text.Json) | 5 |

There is no linear algebra crate: the solvers are small, tested, and written for the degenerate
cases this project depends on.
