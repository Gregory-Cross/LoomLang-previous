# I2-P-A C2 exact-source grammar addendum

Status: bounded C2 implementation companion, October 1, 2026. This separate
addendum preserves the C2 grammar documentation without editing the pinned R1
contract. It changes no Rust, semantics, accepted identity format or test result
beyond the already recorded C2 patch. It grants no v0.5 installation, conformance,
I3-E or phase-advancement authority.

## Placement decision P38

Codex A selects the separate-addendum option under the delegated P38 decision.
The pinned [predecessor](USAGE_LINEARITY_CM_I2_P_A_PRODUCTION_SHAPED_V5_AUTHORITY.md)
is restored byte for byte:
`a75405e0f24be026b9ff4b80ec79ee86cf5fb1a41f4888c4074c990c20e4e2a8` (40,414 bytes).
The C2-amended documentation image is preserved outside source at
`C:\Users\grego\.codex\reviews\2026-10-01-TARGET-O0-DRAFT-INTEGRATION\P38-before-current.md`:
`d33956f3aaead2ceeedd73df81ae1f5c857fb38ba0d660be1f343c69609f38a9` (42,127 bytes).

The single replacement below reproduces that complete C2-amended image exactly.
Read the predecessor together with this addendum for the bounded C2 implementation.
This also preserves the paragraph's documentation of the prior EI80 tag 2; it does
not independently adopt it again.

## Exact replacement in the source-witness grammar

Replace this one occurrence after the successful-source witness fields:

```text
There is no `Blocked` tag in this witness grammar. Tags `0` and `2..=255`
reject.
```

with:

```text
There is no `Blocked` tag in this witness grammar. The original raw-source
variant above remains tag `1`. EI80 added tag `2` with a trailing framed source
transport component. The selected October 1 C2 successor adds tag `3` for a
trailing framed generated-form source component and tag `4` for both components
(transport first, generated forms second). Other tags reject. EntryV1 retains
its separately selected witness/schema identity family.

The generated-form component is present whenever the source has populated
declaration origins, including all-zero censuses with no transport rows. Its
header is `LOOM\0GENERATED_FORM_SOURCE_PROJECTION\0V1`, followed by a `u64` count
and pairs of framed complete executable identity and generated-form census
identity, strictly ordered by executable identity bytes. Independent validation
joins every row to the retained source, checks a complete bijection and exact
stream termination, and compares complete reconstructed bytes with the witness.
The P producer, independent P encoder and typed I3-A encoder implement the same
optional-field grammar; the independent check does not use stored X as expected
semantic content.

For source-authority modules, the transport projection becomes V2: it retains
the previous six families, adds each Let's `u32` source occurrence ordinal, and
adds a seventh nested-lambda-layer family. Layer rows bind complete source owner,
`u32` lambda ordinal, `u16` layer ordinal, realization tag, exact construction
coordinate/identity and helper owner. Raw modules retain the prior V1 projection
where applicable. These fields affect exact-source and dependent identities;
they do not enter the behavior-only witness below. C2 implementation/review
status is separate from this selected grammar and from I3-E authority.
```

All other predecessor text is unchanged. The effective C2 image is bound to
[C2's audit](../audits/LOOM_C2_GENERATED_FORM_COMPLETENESS_2026-10-01.md), final
source inventory `ff3bf7d83e7e9ba9967055b6e927b27b8398d1d8ee988f4bbfa21334c10457d2`
and its separate executed subject. Their receipts remain attached to those exact
subjects; this documentary relocation does not relabel them as current-tree runs.

## Routing and remaining stops

The future installation record (M-2) must name this addendum as the bounded C2
carrier, and the applicability crosswalk (M-3) must distinguish its effective
grammar from the preserved R1 record. Those installation artifacts remain pending;
this file does not add a forty-second routed record or change route/verifier/lane
pins, historical inventories or the owner adoption record.

S-1, relocation of the earlier EI77 I2B-D amendment, remains a separate owner
confirmation. Restoring P38 alone does not establish 41/41 route verification.
The native C2 omissions, make_adder refusal, large-route requirements and cutoff
remain as recorded. No new build or native test is needed for this placement-only
change.
