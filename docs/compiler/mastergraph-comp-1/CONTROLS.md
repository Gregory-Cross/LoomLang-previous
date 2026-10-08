# Required control matrix

**Required by the adopted Stage B target; every control in this file is NOT RUN.** These names specify future implementation obligations, not tests found in the repository. Each owning suite must enumerate exact selections, reject zero selection, record actual outcomes and retain nonpasses. Source inspection and the sealed packets' finite illustrative checks do not turn any row into PASS.

The baseline fixtures are independently formed from raw declarations on each path. A corruption control first checks the unchanged subject successfully, then changes only its stated fields and demands the named target error after reaching it. An arbitrary earlier failure is not a pass. A valid alternate declaration is distinguished from corruption of a source-bound declaration. All resource controls preserve predecessor/custody and record prior expenditure.

## 1. Identity and formation

| ID | Concrete subject/change | Required discriminator / result |
| --- | --- | --- |
| I01 | Direct SG and MON from WIRE_FORMAT, independently formed and reconstructed | Six unique templates, 3 and 6 occurrences; no SG key in MON; complete canonical equality between builder/checker |
| I02 | Equal structure bytes under two source artifacts/qualified names | Same structure/occurrence keys, different declaration keys; provenance pair still distinguishes declarations |
| I03 | Two binary operation slots using Tmul; associativity bound to first vs second | Same template, distinct occurrences; maps selecting the wrong operation fail `LawBindingMismatch` |
| I04 | Two same-universe sort slots, both interpreted as Bool | Two slots remain; a noninjective exact query map rejects `NonInjectiveMap` |
| I05 | Repeated and reordered argument sorts `[s0,s0,s1]` vs `[s0,s1,s0]` | Complete argument order/multiplicity preserved; wrong correspondence `SignatureMismatch` |
| I06 | Change display names/bound-variable spelling only | Template/content unchanged; source/declaration provenance can change |
| I07 | Change profile, universe AST, arity or Curried→Tupled | Content changes or unsupported profile explicitly refuses; no implicit equality |
| I08 | Swap same-shaped operation slots and consistently rebind laws | Structure/occurrence keys change; exact supplied slot permutation succeeds; identity map fails |
| I09 | Missing or surplus universe/sort/operation binding | `BindingCountMismatch`, before use of that binding |
| I10 | Out-of-range formal index, term variable, actual slot or operation argument | Exact scope/type error at intended reference; no name fallback |
| I11 | Add duplicate indexed binding key in malformed input / valid repeated occurrences | Malformed indexed input refused; two ordered duplicate-shaped occurrences remain legal and distinct |
| I12 | Delete a law in source-bound stored output and coherently recompute all output hashes | Internal altered structure may form; independent source census rejects `SourcePopulationMismatch` |
| I13 | Same coherent deletion in an explicitly different synthetic declaration | Forms a genuinely different structure, not a spurious integrity error; expected old declaration/subject cannot be reused |
| I14 | Same digest injected for different complete template bytes | `DigestCollision`; no intern/lookup acceptance on digest alone |
| I15 | Unknown variant, trailing field, relation/partial-domain payload or dependency naming Structure | `UnsupportedProfile`/`InvalidTag`/`TrailingBytes`; no `Other` bypass |
| I16 | Forge occurrence key from declaration instead of structure-content key | `OccurrenceKeyMismatch` |
| I17 | Coherently alter advertised result sorts/cache/member index while source bodies stay fixed | Independent type derivation/reconstruction catches exact inconsistency |
| I18 | Empty declared population / overflow count / extreme depth | Empty structures with universe counts 0 and 1 both form and independently reconstruct as distinct canonical content; unused template parameters still refuse, as do out-of-scope actuals. Full declared context is retained. Overflow/depth refuse before allocation/traversal |

## 2. Exact comparison, model admission and mode separation

| ID | Concrete subject/change | Required discriminator / result |
| --- | --- | --- |
| E01 | Offered MON, requested SG, complete map `[0]/[0]/[0]/[0]` | Matches exact containment; no relation persisted in MG |
| E02 | Offered SG, requested MON | Completed fixed-map/population nonmatch; not mathematical Refuted |
| E03 | Two eligible same-shaped operations/interpretations, no explicit choice | Selection remains ambiguous; first convenient candidate is not authority |
| E04 | SG vs SG plus reversed associativity | Exact presentation nonmatch; logical query in Exact mode returns NotEstablished, not Refuted |
| E05 | Complete given bijection and all member/formula bytes checked | SamePresentation positive; omit a law or reverse equation silently → mismatch |
| E06 | Wrong universe/sort/symbol map or duplicate image | Exact named map error; no weakening by hash/signature coincidence |
| E07 | AND SG/MON (unit true), OR SG/MON (unit false) | Distinct model cores, complete finite evidence; both valid at stated Bool scope |
| E08 | NAND table `[1,1,1,0]` | Complete signature fits, associativity admission fails at a checked valuation |
| E09 | Pair AND multiplication with OR's unit false, or opposite | Intended unit-law counterexample; do not repair by silently selecting another whole instance |
| E10 | Replace evidence for unchanged admitted table | Model-core key unchanged; admission/justification commitment changes as appropriate |
| E11 | Explicit MON→SG model view | Complete target interpretation, fresh target obligations/certification; no automatic named/implicit model registration |
| E12 | Replay Proof result/admission through Exact cache key | `ModeMismatch`; cold independent Exact reconstruction still possible when literal evidence exists |
| E13 | Proof provider or SRE unavailable on Exact request | Exact behavior/requirements unchanged; provider is never called |
| E14 | Same source/request inputs with option omitted versus explicitly Exact; separate explicit Proof opt-in | Omission resolves to the same explicit Exact Request and uses no proof provider/SRE; Proof attempts require a finite per-compile budget. Exact nonmatch/refusal never triggers Proof fallback; ordinary resource refusals remain possible |
| E15 | Unknown-map discovery runs out of allowance / finds two maps | NotEstablished / Ambiguous respectively; no false absence/uniqueness |
| E16 | Checked fresh exact index vs cold reconstruction; warm index stale | Same completed answer with honest different costs; stale index refuses, never grants authority |

## 3. Proof checker and three outcomes

| ID | Concrete subject/change | Required discriminator / result |
| --- | --- | --- |
| P01 | SG vs SG+AssocSym under identity signature map | Checked proofs for every law both ways; ProvedEquivalent despite literal inequality |
| P02 | MON-RIGHT vs MON; left-projection table, unit0, x=1 | Exhaustively verify satisfied side, then falsify left-unit; Refuted under this map |
| P03 | Delete one reverse-direction goal proof | `GoalPopulationMismatch`; a forward implication is not equivalence |
| P04 | Add unbound theorem/global axiom or use the target as assumption | `AxiomScopeMismatch` / circular dependency refusal |
| P05 | Wrong variable sort, wrong operation in Congr, wrong arity | Independent type/operation error, not an advertised-proof-type check |
| P06 | Trans middle terms have same type/digest but unequal complete content | Full-byte mismatch/collision refusal |
| P07 | Forward DAG reference, cycle, extra unreachable proof node | Explicit proof-shape refusal |
| P08 | Reversed law with Sym removed | Final complete equation mismatch; symmetry is not implicit normalization |
| P09 | Counterexample checks only some assumptions / sampled valuations | `CounterexamplePopulationMismatch`; no Refuted result |
| P10 | Missing table entries, zero carrier, out-of-range value or false claimed witness | Counterexample validation refuses at intended check |
| P11 | Search budget/depth/term/table bounds exhausted | NotEstablished with exact bound; never Different or Refuted |
| P12 | Two binary operations: X requires o0(x,y)=x, Y requires o1(x,y)=x; identity versus swapped signature map | Identity-map counterexample gives Refuted; swap gives checked equivalence and a separate exact presentation positive. Wrong-map Result reuse rejects; see the complete P12 fixture below |
| P13 | Correct supplied certificate; search cannot find it at its bound | Check-only success separately recorded; original failed search remains failed |
| P14 | Matching valid proof and counterexample appear for same claim (injected checker fault) | Integrity stop; no precedence-based answer |
| P15 | Unsupported dependent/conditional/partial law enters query | Unsupported-profile NotEstablished/error; no erasure to FOEQ-1 |
| P16 | Different proof encodings for same selected meaning | Same mathematical commitment, distinct justification bytes; no automatic content merging |

### P12 fixture: two legal signature maps (NOT RUN)

**Required fixture; NOT RUN.** Form X and Y independently. Each has one universe parameter, one carrier sort at `Param(0)`, and two distinct operation occurrences `o0` and `o1` using the same binary Curried signature `(s0,s0)->s0`. Each has exactly one law occurrence. Use one shared law template with one formal binary operation and two ordered variables `x,y:s0`, equation `op(x,y)=x`. X binds that formal operation to slot 0; Y binds it to slot 1. Both bind the sort to slot 0 and the universe to `Param(0)`. There is no unit, no associativity law and no reference to P02's MON subject.

Supply two `SignatureBijection` maps Y→X: both have universe vector `[0]`, sort vector `[0]` and empty law vector; their operation vectors are respectively `[0,1]` and `[1,0]`. Both must pass signature/map formation before either result is checked. For the identity map, close the carrier universe at Zero and interpret X on `{0,1}`: `o0=[0,0,1,1]` (left projection), `o1=[0,1,0,1]` (right projection), in the grammar's lexicographic table order. Enumerate all four valuations to check X's complete law population, then require Y's translated law to fail at `(x,y)=(0,1)`. This establishes `Refuted` for that map only.

For the swapped map, Y's sole law translates exactly to X's law; the inverse swap translates X's law exactly to Y's. Supply and independently check both source-Axiom goals for `ProvedEquivalent`. As a separate Exact request, a `PresentationBijection` with operation vector `[1,0]` and law vector `[0]` must produce `Matches` for `SamePresentationGivenMap`. Keep map kind and query kind distinct; neither query may borrow the other's Result by relabelling.

Hold all other Request fields fixed between the two Proof queries. Their complete Map and Request bytes must differ. Reusing the identity-map Result as the swapped-map answer must reject at the complete Request/map binding check before consumption; changing its label, outer reference or cached answer key cannot turn the first counterexample into a second-map result. Preserve the valid baseline and require this discriminator, not an arbitrary earlier failure. Neither result asserts that all possible correspondences are refuted. The finite arithmetic/byte illustration accompanying R1 does not execute this control.

## 4. Receipts, session and persistence

| ID | Concrete subject/change | Required discriminator / result |
| --- | --- | --- |
| J01 | One used relationship plus two speculative results | PSG bundle retains only used certificate; speculative entries absent, or bundle validator rejects extras |
| J02 | Two distinct per-use wrappers share the same checked Result, proof and dependencies; then reuse one wrapper across sites | Baseline outer/body sites agree in complete bytes. Cross-site reuse, including preparation-subject-only mismatch, rejects as UseSiteMismatch; no duplicate mathematical meaning or orphan wrapper |
| J03 | Full offline replay with all exact bytes and sufficient budget | Checks without search, network or live SRE |
| J04 | Missing subject/template/checker/policy/source byte object | Named availability refusal; digest/path hint is insufficient |
| J05 | Swap source context/access policy/checker identity or permitted use | Re-admission refuses; core meaning is not rewritten |
| J06 | Delete all SRE cache entries | Completed cold answers unchanged; search/replay resource completion may differ honestly |
| J07 | Add OR to session after a sealed AND program | New implicit uniqueness may fail; sealed explicit AND meaning unchanged |
| J08 | Map selects another operation while author labels it provenance-only | Semantic-dependency/use binding rejects the false label |
| J09 | Certificate/availability manifest includes its own hash or future PSG root | Cycle/phase error; no circular authority |
| J10 | Store Map/ImplementationOf/consumed receipt as an MG relation arena | Location/schema refusal even if its bytes check independently |
| J11 | Stage templates/SG/MON/models in different batch orders | Equal canonical roots for equal complete inventory; local slot order still meaningful |
| J12 | Failure at final reconstruction/index/publication charge | Original snapshot/owners unchanged; no partially published records |
| J13 | Successor save/load plus complete independent reconstruction | Exact canonical bytes and commitments reproduce; no cached producer state |
| J14 | Proof-only admission indirectly reachable through an Exact model view | Transitive mode policy rejects, even if top-level label was changed to Exact |

### J02 use binding (NOT RUN)

**Required fixture; NOT RUN.** Under `MG-COMP-1-TEST-USE`, choose one preparation subject and distinct coordinates `U32(0)` and `U32(1)`. Build two wrappers whose body sites are those exact sites, sharing one checked Result and its proof/dependency closure. The baseline bundle has `(site0, cert0)` and `(site1, cert1)`, retains exactly both wrappers, and has unchanged mathematical-content commitment.

Then retain only cert0 and use `(site0, cert0)` and `(site1, cert0)`, updating the wrapper inventory and availability consistently. All references resolve and every retained wrapper is used; the second row must still reject specifically as `UseSiteMismatch`. This prevents an orphan-inventory failure from standing in for the missing site check. Also change only the outer preparation-subject digest while retaining its coordinate and wrapper, requiring the same site discriminator. Restore the unchanged baseline before each mutation. These are J02 subcases, not additional executed controls or a multisite certificate grammar.

## 5. Legacy and every inherited path

| ID | Concrete subject/change | Required discriminator / result |
| --- | --- | --- |
| M01 | Old snapshot through ordinary successor loader | `LegacySchemaRequiresOfflineMigration`; no live adapter |
| M02 | Supported old SG/Monoid snapshot through isolated converter | Full old validation/expansion, complete new records/keys, fresh model evidence; original bytes unchanged |
| M03 | Old malformed ancestor/map/effective population, unknown tag or missing dependency | Named legacy validation failure; no partial output publication |
| M04 | Unsupported old relation/domain/evidence in whole-snapshot request | Explicit refusal, not silent deletion; selected-subset migration must list omitted members |
| M05 | Two old declarations convert to same new structure content | Content may deduplicate, exact old→new declaration mappings both retained |
| M06 | Public `MasterGraphEdge::ImplementationOf` serialized into successor | Reject at decoder/API boundary; D97-F1 closure covers public exports, formation, query and publication |
| M07 | Reintroduce edge through `ImplementationMapsOp`, Theory dependency, Dummy/Other payload, extension table or inherited-model evidence | Reject every bypass; finite source/export dependency inventory names the retired paths |
| M08 | Failure/one-short during converter; attempted same source/destination | Original artifact preserved; path conflict refuses before writing; no rollback fiction |
| M09 | Old proof/admission label copied to new subject without replay | New admission refuses; historical metadata remains historical |

## 6. Lean G3 R0 → R1 crosswalk

The source census is bound to the authentic 658,119-byte export; every row below is **NOT RUN** on the adopted Stage B target. Retain R0's controls as historical intentions, not old passes.

| ID / old control | Successor subject and required boundary |
| --- | --- |
| G01 `g3_semigroup_relates_exactly` | Direct SG slots/templates with independently reconstructed full bytes; no ancestry evidence |
| G02 `g3_monoid_extends_semigroup` | Direct MON algebraic core with no SG/other structure reference; explicit NPow/Nat qualification |
| G03 `g3_field_total_dispositions` | Separately census 17 fields, 17 projections, 2 helpers, 6 constructors, 6 recursors, six class-like declarations, outside dependencies and metadata; one primary checked disposition per item |
| G04 `g3_law_field_matches_projection_theorem` | Full receiver/universe/operation substitutions yield exact equation correspondence; field name is insufficient |
| G05 `g3_monoid_to_muloneclass_checked_not_stored` | Check the foreign helper body/type/path and its output bindings; keep extraction receipt, never an authoritative MG relation |
| G06 `g3_diamond_mul_paths_cohere` | Both captured helper paths resolve exactly the same Monoid receiver-relative mul slot; source lineage retained outside MG |
| G07 `g3_two_interpretations_same_carrier` | Complete synthetic AND/unit-true vs OR/unit-false instances remain separate; cross-pair negative; no new Lean-native-instance claim |
| G08 `g3_swapped_receiver_fails` | Baseline succeeds; changed receiver reaches `ReceiverMismatch` |
| G09 `g3_swapped_operation_fails` | Change exact selected slot with equal signature; `FieldOperationMismatch`/`LawBindingMismatch`, not arbitrary earlier failure |
| G10 `g3_missing_dependency_fails` | A referenced declaration body/type actually absent; `MissingDeclarationDependency` before reduction; name-table entry does not supply it |
| G11 `g3_changed_universe_fails` | Exact noncumulative universe substitution mismatch |
| G12 `g3_wrong_model_fails` | Intended operation/evidence binding mismatch on complete selected interpretation; replace ancestry-specific error with explicit `ModelSubjectMismatch` |
| G13 `g3_fuel_exhaustion_is_an_error` | Named reduction-work refusal, plus separate term-growth/allocation refusal; no partial extraction published |
| G14 new | Wrong projection index/constructor arity; independently checked field/type boundary rejects |
| G15 new | Unexpected extra field or omitted unsupported NPow row | Complete census mismatch; unsupported fields cannot disappear |
| G16 new | Reuse normalized memo entry for another receiver/universe/profile | Memo scope mismatch; no false shared slot |
| G17 new | Treat G2 `Absent` module/instance/telescope metadata as Present by name heuristic | Explicit derivation or refusal; no invented source file/priority/fingerprint |
| G18 new | Alter source and coherently rehash only extracted MG records | Source/export/receipt binding refuses; internal formation alone does not establish extraction |

## 7. Resource controls

**All NOT RUN.** Instantiate each R row with independent fixture/layout operands and exercise both exact and one-short thresholds in its owning path. Also check overflow, allocation failure and failure after a successful earlier debit. A comparison test that only replays its own total event count does not meet this specification.

| ID | Intended event | Extra preservation/discriminator |
| --- | --- | --- |
| R01 | Header/count parse | Exact 55 header bytes and 8-byte vector counts; no allocation on impossible count |
| R02 | Template canonical encoding and hashing | Exact body/header bytes independently enumerated; refused write/hash not performed |
| R03 | Structure binding/type lookup and index construction | Cold index cost included; complete binding input unchanged |
| R04 | Full-key collision comparison | Price both lengths, including unsuccessful lookup; no early-mismatch debit discount |
| R05 | Given-map/member/law comparison | Correct operation reached; no wrong map failure accepted as a resource refusal |
| R06 | Bounded map discovery / proof candidate | Charge rejected candidates, index probes and repeated states; no false absence |
| R07 | Axiom substitution / Congr / Trans middle comparison | Complete typed terms; later refusal retains earlier rule work |
| R08 | Finite counterexample tables and exhaustive valuation census | No Refuted before all satisfied-side axioms checked |
| R09 | Fresh buffer and later copy | `2*n` storage allowance precedes `n` content copy; later one-short retains storage debit and empty encoded content |
| R10 | Snapshot/source independent reconstruction | Producer-produced cache cannot make the check free; predecessor/source unchanged |
| R11 | Final publication with old/new overlap | Full live peak priced; no partial visible root |
| R12 | Refusal diagnostics and release | Fixed 27-byte diagnostic storage/cleanup prepaid; same-stage distinct charged operations retain distinct registered event codes even when the same counter refuses. Exact/one-short controls reach the named event, preserve the first code through later refusals, and reject unknown or mismatched registry decoding. No unbounded Vec/backtrace/reconstruction on failure |
| R13 | Offline proof/source receipt replay | Full dependency availability plus new replay charge; original search cost not incorrectly rerun or treated as credit |
| R14 | G3 normalization/substitution/memo path | Complete receiver-bound keys, expanded terms, allocations and traversals charged |

The written gate is deliberate: the successor is not implementation-ready for a capacity claim until its concrete container layouts and all called work are priced against these operands. That is bounded implementation work, not a reason to invent fixed production ceilings in Stage A.
