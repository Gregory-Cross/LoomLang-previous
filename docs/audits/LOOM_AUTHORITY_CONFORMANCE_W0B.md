# Wave 0-B Authority and Conformance Installation

**Authority version:** target v0.3.2 / roadmap v0.2.2
**Integration workspace:** `C:\Users\gregg\Loom-release-repair`
**Authority installation commit:** `3768751`
**Compiler evidence baseline:** `69f15d6`
**Isolated semantic evidence baseline:** `79548b4`

## Result

The canonical authority package is installed and its normative requirement
identity is executable. The generated conformance ledger is:

```text
docs/audits/LANGUAGE_COMPILER_CONFORMANCE_MATRIX.tsv
```

Each of the 165 rows is keyed by specification version, requirement ID, and
normative text SHA-256. The row also carries the profile, first roadmap gate,
change kind, required conformance disposition, current implementation status,
and evidence fields.

The ledger intentionally distinguishes:

- current conforming implementation;
- current implementation with specification drift;
- partial current implementation;
- implementation proven only in the isolated semantic workspace;
- historically implemented functionality missing from the current tree;
- requirements ahead of current code.

No future or historical row is presented as current conformance.

## Requirement-change invalidation

The v0.3.1-to-v0.3.2 manifest contains:

| Disposition | Rows |
|---|---:|
| `UNCHANGED_EVIDENCE_MAY_CARRY` | 149 |
| `REVALIDATION_REQUIRED` | 14 |
| `ADDED` | 2 |

The verifier compares every conformance disposition with the change manifest.
It rejects a changed row that is not `REVALIDATION_REQUIRED`.

## Executable verification

`tools/verify_loom_authority_package.py` now validates:

- canonical paths and versions;
- 165 unique target IDs;
- exact profile and digest coverage;
- reproduced normative-text hashes and byte counts;
- exact v0.3.1-to-v0.3.2 change-manifest coverage;
- exact conformance-matrix coverage and digest keys;
- changed-row invalidation;
- nonempty source, test, and commit evidence for current implementation claims;
- absence of ambiguous current authority in historical locations.

`cargo xtask spec-check manifest` invokes this verifier through `python` or
`python3`, so the authority and conformance check is part of the existing
manifest CI boundary.

The matrix is reproducible with:

```powershell
python tools\generate_loom_conformance_matrix.py `
    --repo C:\Users\gregg\Loom-release-repair
```

and verified with:

```powershell
python tools\verify_loom_authority_package.py `
    --repo C:\Users\gregg\Loom-release-repair

cargo +stable-x86_64-pc-windows-msvc xtask spec-check manifest
```

## Interpretation boundary

The matrix is descriptive implementation evidence. It does not redefine the
normative text, change requirement IDs, or weaken modified requirements.
`CURRENT_IMPLEMENTED_SPEC_DRIFT` and `PARTIAL_CURRENT_IMPLEMENTATION` are
explicit gaps. `IMPLEMENTED_OUTSIDE_INTEGRATION` is not workspace conformance;
those rows remain conditional on W0-C import and unchanged MG1-MG4 tests.

The prior SPEC-R0 reconciliation is used as audit evidence, not as a competing
authority. Historical Bertram source is evidence of prior implementation only.

## Baseline validation

Toolchain:

```text
rustc 1.96.1 (31fca3adb 2026-06-26)
cargo 1.96.1 (356927216 2026-06-26)
host x86_64-pc-windows-msvc
CARGO_BUILD_JOBS=2
```

Compiler baseline at `69f15d6`:

| Command | Result |
|---|---|
| `cargo test --lib -j 2` | 321 passed |
| `cargo test --all-targets -j 2` | 321 library, 1 characterization, 7 negative ABI, 24 LIR golden, 65 native JIT, 2 storage legalization, and 4 additional integration tests passed |
| `cargo test --features categorical-egraph-pilot -j 2` | 372 library tests and all integration suites passed; native JIT count 66 |
| `cargo test --features heap-vector-pilot -j 2` | 556 library tests and all integration suites passed; native JIT count 66 and heap-vector suite count 5 |
| `cargo test --all-features -j 2` | 716 library tests and all integration suites passed; native JIT count 67 and heap-vector suite count 5 |
| `cargo xtask spec-check manifest` | passed, including v0.3.2 authority verification |

The compiler emits pre-existing unused/dead-code warnings. They are recorded as
baseline noise and were not changed during W0-B.

Isolated semantic baseline at `79548b4`:

| Command | Result |
|---|---|
| `cargo test -p master_graph_types --offline -j 2` | 67 passed |
| `cargo check --offline -j 2` | passed |
| `cargo xtask spec-check manifest` | passed |

The semantic workspace retained its pre-existing untracked
`tools/master_graph_types/Cargo.lock`. W0-B did not stage or modify it.

## W0-B exit assessment

The mechanical authority gate passes: every requirement occurs exactly once in
the target, profile, digest, change, and conformance artifacts; all digests
reproduce; changed rows are invalidated; current claims name evidence; prior
drafts are archived; and both source baselines are green.

Rows marked drift, partial, historical, external-to-integration, or ahead of
code remain implementation work. Passing W0-B does not relabel those rows as
conforming. W0-C may now import the already-tested MG1-MG4 substrate under a
derived sub-specification and must rerun the same 67 tests from the unified
workspace.
