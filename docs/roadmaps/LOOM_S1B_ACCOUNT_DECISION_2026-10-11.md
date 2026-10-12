# S1b native resource-account clarification: owner decision — 2026-10-11

**SOURCE — verified owner selection, prepared under Codex A card 0198.** S1b uses the same account split as S1a. Everything the store program allocates natively and cleans up must be independently priced, pre-funded and enforced. Shared native runtime bookkeeping stays bounded and is recorded **NOT OBSERVED against the named baseline, never zero**.

This clarifies the adopted brief's native account sentence. It accepts no implementation or complete account, executes no control and closes no compiler phase. The remaining program-owned native duties and independent review gates keep their own dispositions.

## Authority and exact words

**SOURCE.** Session `05db4389-6c9f-4205-80ce-f7b1bc844d93`, original log `C:\Users\grego\.claude\projects\c--Users-grego-Loom-release-repair\05db4389-6c9f-4205-80ce-f7b1bc844d93.jsonl`. Extraction `C:\Users\grego\.codex\reviews\_relay\inputs\owner-record-2026-10-11-evening-s1b-native-account-split.jsonl` has whole-file SHA-256 **3c8a81c590b8c51a2388cd7a53bdd44c276ffc62a7298034cd482b2b73fe347c**. Both extraction rows match their original physical lines byte for byte; only the owner's answer supplies the selection.

| Original line | Role / association | Raw-line SHA-256, excluding only the terminator |
| --- | --- | --- |
| 66088 | Assistant question; UUID `f5715e88-1c5f-43a5-a22d-e71898be06bd`; tool `toolu_01FYunBDPLCWKncr91anUvbT` | `16fb5e38a54ab9ec5221517f06592efe5326fced6d451ada58abddc59a084312` |
| 66089 | **Owner answer**; UUID `30efde92-a2ff-4be5-b051-2d55d9d37486`; matching parent/source assistant and tool-result ID; `2026-10-12T01:59:30.576Z` (20:59:30 CDT on 2026-10-11) | `b9c0ce7cdd52ad0d35daa34d777fb6c8e32488e22973c93b792728efdb978714` |

| Exact question | Exact answer | Selected description |
| --- | --- | --- |
| For native code (S1b), should we use the same split you chose for the interpreter? Memory the store program itself uses gets fully priced and pre-paid either way: its closure, captures, array and cleanup. The native runtime also keeps its own bookkeeping: an object table, freed/immortal lists, an event log, call frames and JIT code memory. That machinery is shared and existed before S1b. Codex B and D want it priced too, which means designing an accounting scheme for it, probably 2–4 extra rounds. | **Same split (Recommended)** | Price everything the program allocates. Runtime bookkeeping stays bounded and is recorded NOT OBSERVED, never zero, exactly like the interpreter in S1a. Installed as a one-line brief clarification, the same way as before. |

No extra annotation accompanies this selection. The assistant's claims about current funding, shared machinery or expected rounds are question context, not independently executed evidence established by this decision record.

## The account scope

**SOURCE — required program-owned native account.** Independently price, pre-fund and enforce the generated RcHeap closure (header, prefix and payload), captures, the sequence store, initialization, RC release and backing/root cleanup, including terminal and failure paths. A program-owned allocation does not become bookkeeping because the native runtime performs it. Required custody, initialization/publication, quotas, failure/terminal reserves, logical ownership events and final physical releases remain. No store-owned cleanup cost is assigned zero or deferred.

**SOURCE — runtime bookkeeping disposition.** The object table, immortal/freed environment sets, normalized ownership-event log, native frames and marshalling buffers, and artifact/JIT code memory are outside this program-owned store account. They stay bounded and are reported **NOT OBSERVED against the named baseline, never zero**, as the owner selected. The bookkeeping's physical storage is distinct from the store's logical RC/cleanup obligations; omitting a matched bookkeeping measurement neither removes those obligations nor establishes that bookkeeping has no allocation or failure cost.

This is an account-scope requirement and reporting disposition, not a measurement or proof of a complete aggregate native-runtime memory ceiling. Existing applicable bounds remain; no numeric quota, frame tariff, new baseline or runtime guard is selected. In particular, the live runtime's existing recursion depth limit is not evidence of a measured whole-runtime memory bound. Actual bookkeeping allocator attempts, capacities, overlapping lifetimes, peak and final baseline restoration remain NOT OBSERVED here. An allocator abort stays fatal/uncompleted.

**SOURCE — unchanged boundaries.** S1a's installed store-owned account split, source-fuel separation, host-side diagnostic disposition and unchanged Interpreter step/depth limits retain their bytes. Native owning/quota, status/output-sentinel, host-result refusal, static/heap environment and failure/terminal evidence remains required. Full S1 stays PARTIAL while S1b or common completion/acceptance is open. S1a alone opens neither S2 nor no-loop; H1's native/runtime S1, S2/no-loop and actual source/account entry requirements are unchanged.

## Why the sentence is clarified

**SOURCE — bounded review context.** B0168's B168-1/2 and D0149's D149-01 read the prior independent native account as covering the runtime's shared bookkeeping as well as the program's native store allocations. The owner selects the narrower program-owned account and truthful NOT OBSERVED reporting for bookkeeping. This record does not declare those whole findings closed or accept the R4/R5/R6 successors.

The generated RcHeap backing/capture account, initialization, actual prechecks and price-to-existing-quota connection, full-request boundaries and program-owned terminal/failure RC/root/backing cleanup still need their applicable independently reviewed implementation and evidence. The owner's bookkeeping disposition does not assert that those parts of B168-1/2 or D149-01 have been repaired. Existing exact native control selections, independent exact-funded/one-short evidence, counterpart/matrix predicates, fresh subject bindings, compiler-meter separation and writer/commit gates remain. No historical native pass transfers to an unexecuted successor.

## Bounded runtime source observation

**SOURCE.** The card-named live `src/codegen/native_jit/runtime.rs` hashes `0a5dece95382aaca5f75dd401336e6e9ecbf36eaae3c9d8a4a49c4b96e392ce0`. Its lines 148–173 distinguish RcHeader/ObjectRecord from object and immortal/freed bookkeeping; lines 406–479 compute and allocate the header/prefix/payload, insert the object record and append Allocate; lines 629–718 perform RC release/drop/deallocation and append tracking events. Lines 126–137 retain the ordinary 1024 native recursion limit. These bounded reads identify categories only. They are not a fresh whole implementation review, R4 postimage inspection, runtime execution, bookkeeping-account proof or native fit result. Artifact/JIT and marshalling categories are the owner/card's required reporting scope, not newly traced implementation claims.

## Exact documentary subjects

| Subject | SHA-256 |
| --- | --- |
| Adopted brief preimage at raw HEAD `039b715ad7f370e7cfff1a7559608a8bbf62f1e5` | `f7670c3e7fe3f8dd0b78eb3e88dc9e338a2bcf2eb5e1180fe5c9a435bc7fc763` |
| Live machine-policy preimage | `f9e96927c521e4a14a72144aa8ad3fd54e1ed6061a8d1733523db1a464c39767` |
| A0197 preceding clarification-package HANDOFF | `52b180870223a835ad97445f292a51bcd7ccedac5af71ea338d309e65da9adb7` |
| Its installation receipt HANDOFF; reported historical installation/context only | `64d4b84f2e659c1473b466c1f3c63954538f6d4f89651a257242220d7947a96c` |
| B0168 R4 account-review HANDOFF, REVISIONS REQUIRED at that subject | `f2fae90c2b1a1b32453e72c8986d4ad66c63e914aaf89632fcb0aec7db2e14e7` |
| D0149 R4 conformance-review HANDOFF, REVISIONS REQUIRED at that subject | `9ecffe30b9ee56735373c2315e3a717371dcf59c7c0b3dd4e315e9609294c319` |

## Installation and verification boundary

The transaction changes only the one S1b brief sentence and adds this dated decision record. All existing brief routes are re-pinned to its new whole-file hash; every other machine-policy byte/field stays identical. S1a's dated record and complete section, H1, baseline contracts, numeric profiles, ordinary limits and remaining brief bytes are unchanged. No source, executable command, guard, tariff or profile is installed by this clarification.

Codex C independently reviews package exactness; Claude B then commits only the two documentary paths, and Claude A applies the separately reviewed machine-policy postimage. Application and a fresh completed-installation context receipt remain pending at author delivery. The author's context attempt is blocked by the repository ownership guard; no Git trust/global setting is changed. The named prior installation receipt's PASSED result is attributed history on its own exact subject, not a fresh pass for this postimage.

Program-owned account/refusal/cleanup controls and actual source/Interpreter/native/checker runs are **NOT RUN by this record**. No implementation acceptance, complete native account, full S1, S2/no-loop, H1 execution or phase advancement follows. The owner record supplies this scope; a matching card, coordination state, dates, filenames and assistant summaries grant no further authority.
