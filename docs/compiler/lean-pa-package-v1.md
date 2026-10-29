PROPOSED — P-A directory container v1, first contract implementation (PA-1a). This is an outside-patch proposal. Independent source, account and conformance review and the repository writer's gates remain required.

PROPOSED: The selected population is the complete captured `monoid_a.ndjson`: 658,119 bytes, SHA-256 `a1dc829d0410acbd99e6bbf0fc9e07f797674eebdbc8e0ffecf4544ac2f3ceec`, 11,756 records and 444 declared constants. The 679-line prefix is outside this denominator. A descriptor repeats this identity; only subsequent re-admission of the actual raw member establishes its custody. No descriptor is a proof token.

PROPOSED: The five-unit package will retain exact raw bytes, the existing field census, selected requests, complete typed query answers, and optionally selected core objects plus their receipt context. PA-1a implements only the bounded descriptor codec, closed event/bound registry, errors and public contract types. PA-1b retention, PA-2 census, PA-3 directory I/O/cold reopen and PA-4 queries remain separate. No native MasterGraph domain, source rule, checked G3 constructor, compiler wiring or Cargo dependency is changed.

PROPOSED: Production ownership is `lean_transpiler::pa`, declared unconditionally in the crate root, with only `pub mod format;` at this stage. The public codec functions are `pa::format::{parse_manifest, encode_manifest, validate_section_inventory}`. Root types are `PaLimits`, `PaError`, `CorpusLocator`, `RetentionState` and `PaQueryKind`. No future module is forward declared. All integration controls call these library definitions.

PROPOSED: The future directory commit point is a manifest written last, after every member has validated. Interrupted writes must not expose a committed manifest. Reading must reject links/reparse points, hard-link aliases, case/path aliases, extra entries and changed or incomplete members before success. This first codec performs no filesystem operation; those loader/writer controls are NOT RUN and are obligations of PA-3.

PROPOSED: The fixed payload member names and order are:

| Claim | Position | Member | Presence |
|---|---:|---|---|
| PROPOSED | 0 | `source.ndjson` | Required; exact full raw capture |
| PROPOSED | 1 | `census.bin` | Required derived field rows |
| PROPOSED | 2 | `selection.bin` | Required selected requests/profile |
| PROPOSED | 3 | `answers.bin` | Required complete typed probe/query answers |
| PROPOSED | 4 | `cores.bin` | Optional only together with receipt |
| PROPOSED | 5 | `receipt.bin` | Optional only together with cores |

PROPOSED: The directory manifest itself is separate from these six payload members and cannot recursively name itself. Exactly four or six payload descriptors occur, in the order above. Each descriptor contains its literal UTF-8 name, u64 byte length and 32-byte SHA-256. Duplicate, reordered, missing, unknown, uppercase, escaping, drive, separator or alternate-stream names refuse. Even an accepted name is not a permission to follow a filesystem link. The raw descriptor length/digest must equal the corpus locator. Payload hashes other than that consistency check are verified against actual files by a future loader, NOT by PA-1a.

PROPOSED: Every integer below is unsigned little-endian; lengths/counts are u64 except the explicitly named one-byte tags/count. A byte string is `U64 byte_length || bytes`. All fields are flat; there is no recursive framing, implicit terminator, floating point, native pointer width or platform path encoding. Unknown version, tag, registry or trailing bytes refuse.

| Claim | Manifest field, in order | Encoding |
|---|---|---|
| PROPOSED | Magic | Exactly eight bytes `LOOMPA1` followed by LF |
| PROPOSED | Container version | U16, exactly 1 |
| PROPOSED | Query-answer version | U16, exactly 1 |
| PROPOSED | Recorded retention state | One byte, 0/1/2 as below |
| PROPOSED | Event registry | Exactly the current generation-4 32-byte identity |
| PROPOSED | Corpus identity | SHA-256, U64 raw bytes, U64 declarations |
| PROPOSED | Selected PaLimits context | Thirteen U64 ceilings in the bound order below |
| PROPOSED | Six provenance fields | Each is tag0 for absent, or tag1 followed by a byte string containing UTF-8 |
| PROPOSED | Selected structured name | One byte string containing the complete typed-name frame below |
| PROPOSED | Payload count | One byte, exactly 4 or 6 |
| PROPOSED | Payload descriptors | Count repetitions of byte-string name, U64 length, SHA-256 |

PROPOSED: Provenance positions are exporter, Lean version, Lean commit, package, module and environment. Absence is not an empty string or a guessed package/module/revision. Raw header facts are retained as captured; no installed producer or Mathlib checkout is inferred. The first codec makes no new name, telescope, instance, model or normalization semantics.

PROPOSED: A typed-name frame is `U64 segment_count`, then each segment is either tag0 followed by a UTF-8 byte string, or tag1 followed by a U64 numeral. An empty segment list denotes the anonymous root. String `007` and numeral 7 remain different. Unknown tags, invalid UTF-8, missing or extra bytes and segment/byte limit violations refuse. The public descriptor exposes the exact validated name bytes; display text is not identity.

PROPOSED: RetentionState discriminants are 0 `RetainedUnadmitted`, 1 `RetainedUnsupported`, and 2 `ReplayRequired`. State 2 requires both core/receipt members; states 0/1 require neither. A stored receipt never reconstitutes a private checked result. Cold selected-core use must re-admit raw source, re-derive/check the census, invoke the existing G3 checker and compare full core objects/contexts. Strict replay rejects a different registry, schema, selected limits or policy. Any migration/raw-only fallback is separately scoped and labelled.

PROPOSED: PaQueryKind discriminants are declaration 0, dependencies 1, constituents 2 and unsupported fields 3. They reserve the four planned query families; PA-1a implements none of their traversals. The query version does not adopt a normalized semantic fingerprint. Present unsupported fields, absent facts and parser refusals retain distinct later representations.

PROPOSED: PaLimits is caller-selected and persisted exactly. The codec requires stored limits to equal the supplied expected context; a file cannot enlarge its own grants. No production default or capacity qualification is introduced. The order is manifest bytes, total package bytes (manifest plus payload lengths), payload members, raw bytes, records, index entries, census rows, typed-name bytes, typed-name segments, query nodes, dependency edges, query-output bytes and cache bytes. Counts and sums use checked arithmetic before slicing/output. The six payload slots and six provenance fields are schema cardinalities, not arbitrary corpus caps.

PROPOSED: One aggregate `composition::meter::Account` pays for package work and later invoked G3 operations. The first codec has no heap allocation. It borrows input/output and charges its fixed descriptor workspace before parsing or output. `ParsedManifest` privately owns the retained input/descriptor reservation; consume it with `release` to the same account on success. Every parse error releases the reservation. The encoder borrows referenced descriptor payload and the caller output capacity temporarily; it validates and grants the complete write before touching output. Every error leaves output unchanged and releases its temporary live regions. Releases are prepaid and preserve a prior refusal; cumulative counters are not refunded.

PROPOSED: The codec's logical workspace reservation is itemized with `size_of`: returned ParsedManifest plus working Manifest, six optional sections plus six inventory-copy sections, thirteen u64 limit values, six optional provenance references, PaLimits, CorpusLocator, two Readers, one Writer, one Section template, one eight-byte encoding temporary, and 32 scalar slots derived from 13 limits + 6 provenance + 6 members + 7 fixed-header fields. It conservatively funds moved-from descriptor regions too. This is an account-design inventory for independent review, not a measured native-stack guarantee. The source/account reviewer must close actual layout, borrow overlap, precharge, arithmetic and every terminal path before implementation acceptance. No live storage is silently granted by an old receipt.

| Claim | First-unit operation | Account effects before the operation |
|---|---|---|
| PROPOSED | Parse input | Manifest-byte bound, input-plus-workspace reservation and complete fixed-workspace output grant before constructing decoded state; each slice read charged before access |
| PROPOSED | Validate bytes | UTF-8/name/registry comparisons charged before inspection; fixed metadata work/read/compare debit; O for one Section template plus six initialized slots before construction, then O for each copied Section before replacement |
| PROPOSED | Validate inventory | Member bound; descriptor read; temporary descriptor/name borrow; name/digest comparisons and checked package sums |
| PROPOSED | Return parsed descriptor | Retain the input/workspace reservation until explicit release to the same account |
| PROPOSED | Encode | Fund descriptor/payload/output-capacity borrow; precharge validation workspace writes; validate; check complete length/capacity and bounds; grant wire bytes plus Writer construction and every encoding byte temporary, then write |
| PROPOSED | Error/terminal cleanup | Release only granted live regions; preserve the first Refusal; bounded PaError carries no allocated diagnostic |

PROPOSED: The closed new registry is generation 4, prefix `MG-COMP-1/PA-package-event-registry/4` followed by LF, SHA-256 `3b92bf4ca9a64dba1b05512158ea8b257e6a078564d309b0014d313f8c87ee99`. Canonical bytes use the existing `U16 event_code || U16 stage || U64 name_length || name` rule in code order: 190 rows, 5,320 total bytes. Stage PaPackage is 0x47. The 16 new events, ordinal 1–16, are ManifestRead, ManifestValidate, ManifestWrite, RawRetain, RecordIndexReserve, RecordIndexRead, RecordIndexWrite, CensusRead, CensusWrite, PackageRead, PackageWrite, PackageCompare, QueryRead, QueryWrite, SessionBorrow and NameRead, each prefixed `Pa`. Codes are 0x4701–0x4710. Later unanticipated operations require a new reviewed registry/account revision rather than silent extension.

PROPOSED: The thirteen appended external bounds are PaManifestBytes through PaCacheBytes in PaLimits order, codes 0x94–0xa0. Existing twenty meanings stay at 0x80–0x93. Ordinary counters stay 0–13. Preserved generation 0 accepts no external counter; generations 1, 2 and 3 accept only the historical twenty; generation 4 accepts the closed thirty-three. Other counter codes and unknown generations refuse. Both Event::resolve and metered b1b::decode_refusal retain historical registry branches; Event::resolve resolves events, while decode_refusal also validates counters and envelope operands.

PROPOSED: `G3_REPLAY_EVENT_REGISTRY_ID/PREFIX` preserves the exact old current generation-3 bytes. The generation-0/1/2/3 canonical tables remain respectively 120/137/156/174 rows and 3,411/3,877/4,427/4,901 bytes. The additional identity comparison and code probes change newly measured decoding costs. Old recorded costs remain historical; old test passes never transfer to new bytes. Native SyntheticFixture/source-use guards remain intact.

SOURCE: The first author compile exposed an omitted exhaustive-match caller in `g3::G3Limits::ceiling`. The patch inventory therefore adds that exact preimage: all twenty old field mappings remain, and the thirteen new P-A-only bounds return zero from G3Limits. This follows its existing zero-forbids-operation contract and grants no P-A operation through a G3 profile. A03 checks both the preserved mappings and positive-count refusal under those zero ceilings. The ten-path correction to the original nine-path plan requires independent plan/source/account recheck.

PROPOSED: Only ManifestRead/Validate/Write, SessionBorrow and NameRead have production call sites in this first unit. The remaining events and shape bounds close the planned later account namespace; their later operation/cleanup controls are NOT RUN. PA-1a's direct grant tests enumerate the entire new closed table but do not prove those future implementations. Allocation-failure injection is inapplicable to this allocation-free codec; owning buffer/index allocation and its failure controls belong to PA-1b/PA-3.

PROPOSED: Author selections A01–A04 are exact named tests: manifest round trip/absence and tag preservation; malformed version, registry/context, inventory, UTF-8, lengths, prefix truncation, overflow and paths; direct table grants plus actual codec first-refusal/output/cleanup cuts; and old/new resolver matrices with canonical registry hashes. Runtime discovery must find exactly one per selector. Independent reviewers supply their own controls. Existing owning regressions and compile/warning/format preservation remain required for the appropriately authorized writer/measurement role.

PROPOSED: Follow-up units must bind this exact reviewed postimage and actual target preimages, retain raw bytes/all declarations, preserve fixed P-A census policy, and use one account for every owned/borrowed/output overlap. A broad foreign census policy, native source-fidelity/publication/load bridge and genuine interpreted model remain separately scoped and unquoted. This contract grants no adoption, phase completion, ordinary compiler use, mathematical model or qualified capacity.

PROPOSED: PA-1a R1's encoder O price is independently enumerable: `(7 + member_count) * size_of::<Section>()` for validation's template, six initialized slots and actual replacements; `size_of::<Writer>()` for the writer descriptor; six bytes for two u16 and state/count temporary buffers; eight bytes for each of `16 + present_provenance_count + 2 * member_count` u64 temporary buffers; and the full wire length. Inventory writes are granted at their construction/copy sites, so zero O refuses before that workspace is initialized. The final combined writer/temporary/wire grant precedes the first caller-output write. The encoder writes limit fields directly and borrows provenance, eliminating the old bounds tuple array and owned provenance iterator copies. Scalar bookkeeping remains W; byte temporaries and workspace are separately O. The parser's earlier fixed-workspace grant is preserved and its validation copies now also receive the same explicit per-effect O grants. No account price is inferred from a successful replay or physical stack layout.

PROPOSED: New A05 `pa_encoder_workspace_precharge_precedes_inventory_effect` must reject zero O before an otherwise malformed inventory is inspected, enumerate complete exact/one-short write budgets for four/six members and absent/present provenance, and preserve earlier charges, first refusal, output bytes and terminal live cleanup. The R0 control uses the same new test against R0 production code and is expected to fail at the initial workspace-denial assertion. All unavailable or proposed runs are NOT RUN; independent source/account/conformance and actual-target writer gates remain required.
