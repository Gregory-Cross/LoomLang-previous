# Pointer-format prototype (cloud session 2, throwaway)

PROPOSED, not adopted. This crate tests one hypothesis: the EA-4-B completed
records (components, component identities, behavior identities, completed
definition summaries) can store every completed component once and refer to
it by a checked table number, while keeping every field, order, multiplicity
and open or unknown case of the current ("v1", V4-profile) records, with no
loss of the identity relation. It selects no format, limit, profile, digest
domain or phase, and it changes no compiler behavior.

Standalone: no dependencies, its own `[workspace]`.

```bash
cargo test --locked --manifest-path prototype/pointer_format/Cargo.toml --target-dir target/pointer_format
```

```bash
cargo test --locked --manifest-path prototype/pointer_format/Cargo.toml --target-dir target/pointer_format --test no_expansion -- --nocapture
```

## What is in it

| File | Role |
|---|---|
| `src/model.rs` | Kernel input (`SourceGraph`: every `Source` vertex and edge field plus the fresh may-failure view) and the pointer completion (`Completion`); one typed `Refusal` enum |
| `src/produce.rs` | Kernel input to pointer completion, following `complete_with_checkpoint`'s rules: input checks, SCCs, the indexed scheduler's dependency-first order, member ordinals, v1 reference and dependency order (by lazy comparison), definition order |
| `src/archive.rs` | The archive: one byte string, components stored once, table numbers checked on read; length-first bounded decoder with caller limits |
| `src/check.rs` | `validate` (closure), `canonical` (v1 orders and scheduler order), `against_source` (independent population check against the kernel input) |
| `src/identity.rs` | Exact structural equality across independent archives (bottom-up interning), Merkle digests in a new domain, fail-closed collision policy |
| `src/v1.rs` | The current byte records as a function of the pointer graph: exact sizes, an explicit-stack byte stream (lazy comparison, streamed equality with existing bytes, the V4 `stable_fingerprint`, capped materialization), and a replay of the V4 meter's two canonical-byte guards |
| `src/graphfile.rs` | A fixture container for captured kernel inputs |
| `src/lib.rs` | `Archive` (frozen after validation) and typed handles (pool, table, index) |
| `tests/common/mod.rs` | Synthetic fixtures and an independent naive v1 encoder transcribed from `completed_behavior.rs` |
| `tests/controls.rs` | Controls P01-P08 (below) |
| `tests/no_expansion.rs` | P10 analogue with a counting allocator |
| `fixtures/*.loom` | The State4 programs SEQ01-SEQ06, R16, BAL16, LET16 (LF) used by stage 2 |

Stage 2 (the real compiler graphs) lives in the Loom crate as test-only code:
`src/compiler/effect_resolution/completed_behavior/pointer_capture.rs`, which
mounts this crate's `src/lib.rs` by path under `cfg(test)`.

## Layout (prototype profile only)

See the module comment in `src/archive.rs`. Stored: the profile and schema
once; per component its members (all vertex fields, inline references with
every edge field) and its distinct dependencies as table numbers; per
definition its bytes and (component, entry). Determined, not stored: member
ordinals (position), each direct manifest (the member's reference list),
component identities (one per component row), behavior identities and
summaries (one per definition row). Nothing is deduplicated by content.

## Controls (sketch numbering)

| Id | Where | Status here |
|---|---|---|
| P01 | `controls.rs` | Round trip of every field; re-encoding is byte-identical; v1 unfold equals an independent naive encoder for every record; v1 orders equal the naive byte orders; hand-derived scheduler order |
| P02 | `controls.rs` | Reindexed but valid archive: structurally equal roots, identical v1 summaries, refused as non-canonical; independent pools compare by structure |
| P03 | `controls.rs` | Wrong pool, wrong table, out of range, stale handle after the archive is dropped |
| P04 | `controls.rs` | 21 kinds of field, order and multiplicity change across five fixtures: each is refused or changes root identity and v1 bytes |
| P05 | `controls.rs` | A digest that collides on everything: refusal inside one archive and across two, equality only by full structure |
| P06 | `controls.rs` | Every truncation, trailing byte, magic, version, tags, counts, lengths |
| P07 | `controls.rs` | Self and forward references unrepresentable (writer and reader), invented or missing dependencies, open dispositions typed, unknown failure typed, unsupported inputs refused before production |
| P08 | `controls.rs` | Exact-fit and one-short for every decode limit and for v1 materialization (refused before allocating) |
| P09 | not here | Native resource accounts and the 512 KiB lifecycle need the real meters; this model is not native evidence |
| P10 | `no_expansion.rs` | Synthetic 20-level chain: v1 would be about 1.7e17 component bytes; the pipeline peaks near 40 KB of heap |
| P11 | not here | Publication (EA-4-C) is out of this prototype's scope |
| P12 | stage 2 | The 16-input shapes are run through the unchanged route and still refuse at preparation |

## Known limits (INFERENCE)

* Lazy comparison skips shared records only when both sides reach the same
  record at the same offset; it is bounded per call (`COMPARE_LIMIT`) and
  refuses past it. Its worst case on adversarial near-equal graphs is not
  proven small; stage 2 reports the measured work on the real graphs.
* Digests here are a new domain and are not v1 fingerprints. No old receipt,
  golden byte string or cache key carries over.
* u32 lengths, counts and table numbers; `EncodeStats::u32_fields` gives the
  cost of an 8-byte profile.
* The scheduler and reference orders reproduce the current V4 rules so the
  unfold is byte-identical; a v2 order would need its own review.
