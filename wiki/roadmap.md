# Roadmap

The order follows the dependencies: each milestone uses only what is above it, and each ends with
something you can check. Tick a box when its tests pass.

**Now:** milestone 1. Milestone 0 still needs a clean `cargo clippy` run.

C# sizes are total lines including comments, to give a feel for the proportions. Paths are relative
to `../mesh_registration/src/MeshRegistration.*`.

## 0. Empty project that builds

- [x] `cargo init` in the repository root (the package is named `mesh_reg_rs`)
- [x] `src/lib.rs` next to `src/main.rs`
- [ ] `cargo test` and `cargo clippy --all-targets` pass
- [x] First commit

## 1. Geometry and numerics (about 1500 lines)

Small, self-contained types with their own tests: a good place to learn the language.

- [x] `Vec3` (`Core/Geometry/Vec3.cs`)
- [x] `Sym2x2` with the total eigensolver (`Core/Numerics/Sym2x2.cs`), tests `Sym2x2Tests`
- [x] `BoundingBox`, `TangentFrame`, `Segment`
- [ ] `Mat3`, `RigidTransform`, tests `RigidTransformTests`
- [ ] `Sym3x3Solver`, `SymmetricEigen`, tests `SymmetricEigenTests`
- [ ] `PointGrid`, `KdTree`, tests `SpatialQueryTests`, `KdTreeTests`

## 2. Mesh and topology repair (about 2600 lines)

- [ ] `Triangle`, `TriangleMesh`, `SurfacePoint`
- [ ] `MeshTopology` (corner table)
- [ ] `MeshBuilder` and `MeshDiagnostics`, tests `MeshRepairTests`
- [ ] `AnalyticShapes`: needed now, because the curvature tests run on them

`MeshBuilder` is the largest single file (1227 lines). Port it one repair at a time.

## 3. OBJ reader and `inspect`

The first command that does something useful, and the first comparison with C# on real files.

- [ ] `ObjReader` (`IO/ObjReader.cs`), tests `ObjReaderTests`
- [ ] Command line with `inspect`, accepting a file or `--shape`
- [ ] The counts match C# on all 32 meshes

## 4. Curvature (about 630 lines)

- [ ] `CurvatureSample`, `CurvatureFlags`, `ShapeOperatorField`, tests `CurvatureTests`
- [ ] Parallel over vertices, identical result for any number of threads

## 5. Tracing and `trace` (about 1800 lines plus exporters)

- [ ] `SurfaceWalker`
- [ ] `SeedSelector` (grid, Poisson, area)
- [ ] `LineTracer`, `TracedLine`, tests `TracingTests`, `AnalyticShapeTracingTests`
- [ ] Exporters for MeshLab, CSV and the JSON report, tests `ExportTests`, `RunDiagnosisTests`

## 6. Matching and `sw-test` (about 2900 lines, including the sweep)

- [ ] `LineSignature`, tests `LineSignatureTests`
- [ ] `SmithWaterman`, `SignatureMatrix`, tests `SmithWatermanTests`
- [ ] Random generator that reproduces .NET's, see [csharp-to-rust](csharp-to-rust.md#random-numbers)
- [ ] `OffsetPairExperiment`, tests `OffsetPairExperimentTests`

## 7. Registration and `reg-test` (about 2300 lines, shared with milestone 8)

- [ ] `RigidFit`, `TransformMetric`, `CandidateBuilder`, tests `RigidFitTests`, `ChiralityTests`
- [ ] `TransformDensity`, `Icp`, tests `TransformDensityTests`, `IcpTests`
- [ ] `MirrorCheck`, `RegistrationStages`, tests `MirrorCheckTests`
- [ ] `IndependentSetExperiment`, `KnownMotionRegistration` and their tests

Target from C#: 31 of 32 models recovered, `Bolt` reported as symmetric.

## 8. Two scans: `pair-test` and `register`

- [ ] `ScanPairLines`, `ScanPairRegistration`, tests `ScanPairRegistrationTests`

Target from C#: 12 of 12 pairs recovered. **This is the goal of the rewrite.**

## Later, only if wanted

- `sw-sweep`: a parameter study, not part of the registration.
- An interactive viewer. The C# one is a .NET library that Rust cannot use directly; MeshLab opens
  the exported files in the meantime.
