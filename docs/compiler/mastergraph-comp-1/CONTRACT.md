# MasterGraph direct composition: Stage A successor contract

**For the owner.** Each structure will state all its own sorts, operations and laws. Semigroup and Monoid can share constituent templates, but neither structure will contain or inherit the other. A program keeps a receipt only for a relationship it actually uses, outside MasterGraph in its justification bundle. Old snapshots remain intact and require an offline converter.

Both requested comparison modes are specified here. **Exact** checks the stated parts under an explicit correspondence. **Proof** can additionally establish that differently stated equations impose the same requirements. A failed proof attempt means **not established**, not different. A mathematical negative requires a checked counterexample.

**The owner selected Exact by default, with proof attempts opt-in per compile and explicitly budgeted.** Exact checks the supplied correspondence without a proof attempt; proof can establish more, but can exhaust its budget without answering. Both modes remain available through the compiler option. The default decision alone did not remove resource refusals or adopt the particular proof kernel, grammar or budget mechanism; the later Stage A adoption is recorded below.

**Default mode: Exact — owner answer “Exact by default (Recommended)”, original session line 47515.**

The first implementation should be one small, generic Semigroup/Monoid-core vertical using the existing encoding, storage and checking foundations, followed by the revised Lean G3 extraction. No ordinary-compiler wiring, Foundation gate, runtime behavior, production limit or SRE service changes are authorized by this Stage A adoption.

## 1. Status, authority and inputs

**SOURCE — historical R0 routing.** Card 0146 matched `c65ebcfc077930af60caa43724a8ed3c83051c3c70f1fe1f7882bfcf4979c175`. It routed the paper assignment, not owner authority. The sealed R1 `OWNER_RECORD_CHECKS.json` and the original owner records are cited by absolute path and complete SHA-256 in [README](README.md#owner-records); they preserve copied records, UUIDs, answer/question association and raw-line hashes excluding only the terminator.

| Original session line | Owner decision used here | Raw-line SHA-256 |
| --- | --- | --- |
| 45596 | Composition without imported inheritance; export-level Lean identity | `45c59e589d68bd2135c685038ce13a33dc699cc6ddceb33842469b5b23cebac3` |
| 45660 | Structures comprise constituents; no interstructure MG edges | `53947c612da1707767a3748f2d89b07f7875ff7626e02334daf1b930e5f73571` |
| 45675 | Consider optional external SRE facts and direct queries | `dfdf099485e155eaf9cb231e56943fb3e4da4a7e3f6b06561249ee45324d2fee` |
| 45712 | Address SSG and PSG as well | `fd834fcd9c60ab515625f97485d4dbc69395da9839ff540c4926abdf503c0fc7` |
| 46915 | Used receipts only; try proofs; offline converter; small slice first | `85ea4a00f1231a03a789fa7c4d219808106f6d5ac9904b1b5147bfd2612aa4c7` |
| 46929 | Both comparison modes, selected by compiler option | `b698c3bcf62ef012cef9b4a56d79845552e6c7a334cbd5234b6552991d2ed61b` |
| 47515 | “Exact by default (Recommended)”; budgeted proof attempts opt-in per compile | `901e0baf0e915d5078995c2ac0cd40d9a40f2481dc63502481dcaa67c20bf689` |

**SOURCE — historical R0 source inspection.** The earlier brief and D97 review are sealed at the identities in [README](README.md#sealed-review-chain). D97 found no High or Medium issue; its public `ImplementationOf` omission and occurrence-key/reconstruction prerequisites are resolved explicitly below. R0 inspected HEAD `606aa5e14424fe0277df0744f76661e4c6ef389c` and recorded the expected G2 decoder and AGENTS changes. R1 copied its `LIVE_SOURCE_CHECKS.json` and `D97_MEMBER_CHECKS.json` unchanged. Their exact sealed locations/hashes are cited in README; they are not fresh repository-source inspection or native results.

**ADOPTED STAGE B TARGET, 2026-10-08.** The owner selected “Adopt and start (Recommended)” at original session line 48265, after independent closure of the reviewed R1. This document and its three parts define the Stage B successor target. Adoption is not implementation acceptance, conformance, CURRENT routing or compiler phase advancement. Every required control remains NOT RUN. The original question/answer, exact option scope and SHA-256 bindings are in [README](README.md#adoption-and-scope). The contract has four inseparable parts:

- this document: formation, publication, modes, migration and stages;
- [WIRE_FORMAT.md](WIRE_FORMAT.md): exact encodings, keys and reconstruction;
- [PROOF_AND_METER.md](PROOF_AND_METER.md): proof logic, checking, budgets and refusal;
- [CONTROLS.md](CONTROLS.md): required subjects and discriminators, **all NOT RUN**.

Existing hierarchy contracts retain their historical meaning until a routed successor replaces their applicable clauses. No pinned predecessor is edited by this delivery. The writer must align the clause map in the [prior inventory](README.md#predecessor-clause-map), including target ALG/MG requirements, normalized-declaration §10, and SSG/PSG §11. `loom_dev context`, route checks and project checks are **NOT RUN** under this no-Git card; there is no claim of CURRENT routing.

## 2. One narrow semantic profile, with room for explicit successors

**ADOPTED STAGE B TARGET.** `MG-COMP-1 / FOEQ-1` supports finite ordered presentations of many-sorted, total, first-order operations and universally quantified unconditional equations. The Stage B positive fixtures use one carrier sort, a binary operation, an optional nullary operation, and associativity/identity laws. Multiple same-shaped slots are allowed and tested. Universe expressions and source application conventions remain explicit; no implicit universe cumulativity or curried/tupled quotient is introduced.

Relations, partial domains, conditional laws, dependent operations, arbitrary recursive definitions, external definitional bodies and logical equivalence beyond this equational fragment are **unsupported by this first profile**. They are not silently erased or declared impossible in Loom. New typed profiles can add them later; `Other(bytes)` and untyped dependencies are forbidden. The full target's obligations remain separate outstanding scope. Lean's NPow/Nat fields are retained foreign data, not smuggled into this fragment.

The fixed normalization rules are only bound-index encoding, exact universe ASTs, fixed integer/framing encodings, and ordered slots. No associativity, commutativity, equation symmetry, definitional reduction, proof irrelevance across types, or graph-isomorphism canonicalization is hidden in serialization.

## 3. Records and identity: content, occurrence, declaration

**ADOPTED STAGE B TARGET.** A template is closed over its explicitly numbered parameters; it has no owner structure. A sort template specifies a universe. An operation template specifies formal sorts and its signature/application convention. A law template specifies formal sorts, formal operation signatures, quantified variables and an equation. A binding chooses actual local slots for every formal parameter.

A structure stores its **complete** ordered sort, operation and law occurrences plus every binding. The body has no field capable of holding another structure, a model, an extension, a foreign source term, or a proof. Templates are pooled by exact canonical bytes. Reusing a template does not identify its occurrences.

**D97-N1 resolution: one key basis.** Every occurrence key is derived from the finished **structure-content key**, its kind and its ordinal. Declaration identity is never substituted as the basis. Equal content declared in two places shares content-relative occurrence keys while its declaration keys differ. This choice is fixed in the version, not selectable by each producer. A declaration-scoped use is the pair `(declaration key, content occurrence key)` when that distinction matters.

Structure bytes contain only local slot numbers and template references, not occurrence keys referring back to the structure. Compute the complete structure key first; derive occurrence keys second. Display names, qualified source names and construction order among separately staged structures do not enter template/structure content. Local slot order does. Permuting slots changes content and occurrence keys; a checked bijection may recognize the same presentation without coalescing those keys.

Two same-universe sort slots remain distinct. Two `(T,T)->T` operations remain distinct. Repeated argument positions, operation selection, nullary arity, quantifier order and law multiplicity survive. Model interpretation of two distinct sorts as Bool also leaves two slots. Alpha-renaming display variables changes neither template nor content; changing universe/profile/arity/application convention or a bound slot does.

SHA-256 is the existing digest primitive, not sole equality authority. A digest-index hit requires complete typed canonical-byte equality; same digest with unequal bytes is `DigestCollision`, not deduplication. Every reference must resolve within the checked base+staged closure. No pointer address, display name or unvalidated stored key is authority. The exact grammar and domains are in WIRE_FORMAT §§1–5.

## 4. Formation and independent reconstruction

**ADOPTED STAGE B TARGET.** Formation proceeds through private typed states `Decoded → Formed → Reconstructed → Publishable`. These are obligations, not names of already implemented Rust types.

1. Bound the complete input population and resource envelope before allocating variable-sized workspace. Decode the closed grammar and reject extra/trailing fields, unknown versions/tags, arithmetic overflow, dangling references and any unsupported profile.
2. Independently validate each template context and term: universe indices, formal-sort indices, operation arities, variable sorts, equation result sorts, totality, and full parameter usage. There is no untyped dependency field.
3. Read all structure slots. Check every universe substitution and exact sort binding; then every operation signature; then every law's complete operation/sort binding and term instantiation. Duplicate-shaped occurrences are legal; duplicate/missing entries in a claimed slot/binding population are not. Preserve the complete counts and order.
4. Encode checked content, compute its key, then derive occurrence identities. Build exact lookup indexes from this complete inventory. Indexes are derived workspace, not independent record populations that can outlive a mismatch.
5. **Independent reconstruction:** a separate checker re-decodes authoritative record bodies, resolves their template closure, revalidates scopes/types and bindings, and re-encodes them. It compares full bytes and all keys, not a previously cached `valid` bit or the builder's member vector. Reconstruct every derived occurrence, lookup and obligation population. Sharing elementary framing/hash functions is allowed; reusing the builder's populated authority objects as evidence is not.
6. For source-derived records, independently repeat the source-to-constituent selection from the bound source and extraction profile, including its complete field census. Rehashing a coherently altered record cannot establish fidelity to an unchanged source. For an explicitly declared synthetic structure, a coherent change describes a different subject and must not be mislabelled malformed; stale expected subject/declaration/source bindings still reject it.
7. Close all required model/evidence and source dispositions, then seal the publication manifest. A resource or integrity refusal preserves the old snapshot and leaves no visible partially admitted structure/model.

Checking a stored successor snapshot can prove internal formation and exact closure. It cannot by itself prove a claimed historical source relationship; that requires the source receipt and available source bytes. This separates internal reconstruction, source reconstruction and current policy admission instead of attributing all three to one hash.

## 5. Models: meaning and permission remain different

**ADOPTED STAGE B TARGET.** A model core names one checked structure-content subject, its universe specialization and the complete ordered interpretation of every sort and operation. This model→structure reference is permitted; it does not define one structure through another. There is no prerequisite Semigroup model for constructing a Monoid model.

The first executable model profile uses explicit Bool carriers and finite operation tables. AND and OR are different complete interpretations. Their respective Monoid units are true and false. NAND has the same binary signature but fails associativity. A table is checked for complete domain coverage, range and exact row order; source text labels such as `and` do not select its semantics.

Model admission separately records the complete instantiated law obligations, subject keys, checker/profile, exact evidence and current policy context. Derive those obligations again from the selected model and all the structure's laws; check every one. No skipped obligation because it resembles a previously admitted one. Existing Bool finite checkers can be adapted only after their inputs and subject binding are reviewed. They do not certify arbitrary Lean functions or arbitrary carrier sorts.

Replacing a proof of an unchanged obligation does not rename the model core. Changing operation, unit, domain, selected substitution or semantic witness does. A proof of equivalence of *presentations* neither proves two models equivalent nor admits an arbitrary implementation of their operations.

For a requested model view, check the explicit requested→offered constituent map, construct the whole requested interpretation and freshly certify its complete target obligations under the target's policy. Proof mode may discharge mapped law obligations only by its checked derivations. This is a new view/admission artifact with an exact subject, not an installed MG relationship or automatic implicit model registration. Multiple eligible interpretations remain ambiguous unless the caller selects one or completes an authorized uniqueness check.

## 6. Exact comparison and compiler-option isolation

**ADOPTED STAGE B TARGET.** The option has two values, `Exact` and `Proof`; a request records one before resolution starts. Suggested eventual spelling is `--mg-compare=exact|proof`, not a current CLI promise. An omitted option resolves to Exact before constructing the Request; the Request still records an explicit mode. Proof attempts require an explicit per-compile opt-in and finite budget. An Exact nonmatch or resource refusal does not trigger a Proof fallback. Every result includes mode, query kind, ordered subjects, full correspondence, checking-profile identity and resource disposition.

The first exact queries take an explicit map, never assume the only same-shaped operation is intended:

| Query | Positive guarantee | Completed negative means |
| --- | --- | --- |
| `ContainsGivenMap(X,Y,m)` | A total injective mapping of Y's universe parameters/sorts/operations/law occurrences into X preserves complete signatures, equations, bindings and multiplicity | This **given map** fails literal containment at a named occurrence |
| `SamePresentationGivenMap(X,Y,m)` | The above is bijective on all four populations and preserves them in both directions | This map does not identify the two finite presentations |
| `ExactContentEqual(X,Y)` | All canonical content bytes agree, with full reference closure checked | The canonical encodings differ |

None of these negatives is mathematical inequivalence. For logical-equivalence requests in exact mode, a complete structural bijection supplies a checked trivial proof of equivalence; a mismatch is `NotEstablished(LiteralMismatch)`, never `Refuted`. Literal query results keep their narrower `Matches`/`DoesNotMatchGivenMap` discriminants to avoid conflating the two APIs.

Cost follows brief §4 with its premises made explicit. With checked X indexes, a supplied containment map visits the whole requested representation and collision candidates: `O(BY + nY log nX)` plus reference/collision bytes and index construction actually needed. Checking a supplied bijection is linear in the full mapped incidences/bytes once lookups are available. These are traversal bounds for the specified profile, not unpriced operations or timing guarantees. Binary-search comparisons and every full-byte check are metered. Without the index, its build must be charged; it is not free because another query could reuse it.

Optional **map discovery** is a separate bounded enumeration of injective candidate mappings. The first two valid answers establish ambiguity for selection. Zero answers proves absence only if the finite mapping universe was completely enumerated; otherwise `NotEstablished(SearchBudget)`. No polynomial claim applies to unknown-map search. Stage B must implement fixed-map checks first and may report discovery unsupported rather than disguise an incomplete search as absence.

An Exact request cannot read, depend on, or import a Proof result, a proof-enabled admission, or a cached proof-enabled uniqueness result. It can independently rerun an exact check on the same ordinary source constituents. That new result is Exact and retains its own checker identity. Admission/resolution caches are mode- and policy-partitioned; raw checked structure content is shareable because its formation has no comparison premise. Replay of a program built in Proof mode remains explicitly Proof-mode replay, not an Exact compile.

The owner selected both comparison modes as a compiler option; this contract supplies a bounded proof facility. This does not move general SRE/LoomLab goals into the compiler. The equational checker is a small admission boundary; bounded attempts can run as an isolated local provider of untrusted certificates. Ordinary Exact compilation invokes neither that provider nor SRE. External SRE remains optional and cannot mutate MG, session availability or compiler permission. No theorem database, network service or general-purpose reasoning engine is implied by the option.

## 7. Proof mode

**ADOPTED STAGE B TARGET.** The full kernel, certificate grammar and search budget are in PROOF_AND_METER. Its question is narrowly defined: **do these two finite equational presentations impose equivalent law requirements under this fixed signature bijection?** It does not infer equivalence between different signatures, arbitrary models, categories or arbitrary Lean theories.

Require a total bijection of universe parameters, sort slots and operation slots preserving exact universes/signatures/application conventions. Law counts may differ. Prove every mapped Y law from X's complete axioms, then every X law from the mapped Y axioms. Proof nodes are only typed axiom instantiation, reflexivity, symmetry, transitivity and congruence. Both proof directions and their complete obligation census are checked independently of search. A substituted source axiom is not evidence for an unrelated model.

| Result | Required evidence and permitted meaning |
| --- | --- |
| **ProvedEquivalent** | Checked signature bijection and a derivation for every law in both directions; scope is that map/profile/assumption population |
| **Refuted** | A complete checked finite counterinterpretation satisfying every axiom on one side and falsifying one mapped law on the other at a checked valuation; scope is that map, not all alternative maps |
| **NotEstablished** | Unsupported fragment, signature mismatch, missing input, bounded search exhausted, term-growth refusal, invalid candidate certificate or insufficient replay budget; no negative mathematical claim |

A refutation must survive independent total-table/type checking and exhaustive checking of all the asserted side's axioms. A search failure or malformed proof is never a counterexample. If the subjects are wrong or tampered, the API returns a typed input/checking error rather than a valid mathematical result; an outer attempt can report `NotEstablished(InvalidInput)` without legitimizing that input. A previously sealed proof can be mathematically valid yet unavailable under today's policy or replay budget; preserve that distinction.

One-way implication is allowed as a separately labelled certificate component for an explicit model-view request. It must not be serialized as `ProvedEquivalent` unless both directions were checked. No result merges content keys or rewrites stored laws. An extra derivable law can therefore yield different canonical bytes, an exact nonmatch and a successful proof-mode equivalence—all consistent.

## 8. SSG, PSG and consumed certificates

**ADOPTED STAGE B TARGET.** SSG pins explicit package/declaration/model availability, visibility, supported profiles and checking policy. A structure's presence adds no model of another structure. Session-local structures form an immutable direct-content overlay, not a new global hierarchy. Resolution uses the pinned session/local context, never the future PSG root it is constructing.

PSG keeps three identities separate: selected mathematical meaning; consumed justification; admission/resolution provenance. A map that chooses which operation/unit/sort the program uses belongs in the mathematical commitment. Merely replacing a proof of that unchanged choice changes justification, not the model core. The compiler mode and policy remain reproducibility inputs even if two successful modes select equal mathematical content.

A **consumed-use certificate** contains exactly:

1. schema/checker version; request mode, guarantee, query direction and both complete typed subject references;
2. the complete checked signature/occurrence map and selected substitutions;
3. source admission assumptions and applicable profile/policy identifiers, plus the exact operation/use site it authorizes and its permitted use (comparison, requested view, or explicit obligation discharge);
4. the exact structural witness, or the complete equational proof DAG/counterexample, with all checker dependencies available by bound content;
5. exact predecessor environment/local-scope identifiers and the actual selected model/evidence identities where applicable; any relied-upon candidate-completeness/uniqueness evidence is separate and complete;
6. independent-check result and resource-profile identifier; replay requirements and an availability manifest of every required byte object.

Its canonical body, domains and result tags are in WIRE_FORMAT. The **bundle contains only certificates referenced by completed program uses**. Each distinct UseSite requires its own ConsumedCertificate wrapper. Wrappers may share the same checked Result, proof and dependency objects when their complete bindings agree. Each outer bundle UseSite must equal the resolved wrapper's body UseSite in complete bytes, including both the program-preparation subject and local coordinate; a cross-site wrapper reuse is rejected as `UseSiteMismatch`. No orphan speculative entries are admitted. Failed attempts, unconsumed equivalences and general caches stay outside the PSG bundle, in optional SRE/diagnostic storage. Counterexamples ordinarily remain diagnostics; if a program-level admitted negative decision actually depends on one, its use and permission must be explicit—no implicit negative-resolution rule is introduced by this slice.

**Offline replay:** obtain only the bound artifacts, reconstruct all subjects and model obligations, recheck the exact witness or proof with the declared checker/profile, revalidate current permitted use and required source/model evidence, and bind the result to the unchanged program-use site. Never call the original search process, live SRE or a network. Missing bytes, checker/profile, source scope, admission evidence or budget yield a named refusal. Source bytes can live in a separate preserved archive, but offline availability must be real rather than a dangling hash.

Changing access view or policy prevents blindly reusing an old admission result. Removing an SRE cache may change completion cost, not a completed answer's meaning. Adding a new OR interpretation can defeat a *new* implicit-uniqueness query; it cannot rewrite a sealed program that explicitly chose AND. These are future consumer controls, not a claim that SSG/PSG are already implemented.

## 9. Snapshot and publication

**ADOPTED STAGE B TARGET.** Keep the existing immutable-store/transaction architecture, with a disjoint successor schema and checked constructors. A successor snapshot admits only the closed record kinds listed in WIRE_FORMAT. Its mathematical-content root covers the sorted template, structure and model-core inventories. A separate catalogue/admission root binds declarations, provenance, admissions and policy. The artifact hash covers the exact serialized object package; the publication record binds all three. No proof or provenance swap silently changes the mathematical-content root; it still changes the applicable catalogue/artifact/publication commitment.

The transaction builds a combined read-only base+private-staged reference view, checks every new record and source/model receipt, reconstructs the complete affected closure and indexes, and verifies a publication manifest. Staging order of separate records cannot change content; local occurrence order can. No Stage B reliance on the old extension-specific staging sequence. Missing same-transaction dependencies refuse before publication.

Publication is one atomic root/pointer replacement after all metered checks and writes are authorized. A failed allocation, malformed record, collision or one-short budget leaves the original snapshot and admitted populations untouched. Retained predecessor, staged bytes, reconstructed bytes, publication workspace and fixed failure diagnostics overlap in the live-storage account. A successful earlier debit remains spent after a later refusal; no fictitious transaction-wide work refund.

The persistence layer may physically co-locate foreign archives and PSG artifacts. Typed domains and API boundaries must stop those from becoming MG edges. The successor query API exposes direct constituents, fixed-map checks and explicit model-view requests. It exposes no `extends`, parent, inherited-member or structure adjacency authority.

## 10. Legacy retirement and offline migration

**ADOPTED STAGE B TARGET.** The default successor loader recognizes the old version and returns `LegacySchemaRequiresOfflineMigration`. It neither loads legacy authority nor invokes migration as a convenience. An isolated offline executable/module owns the old reader; production successor code does not re-export or depend on its hierarchy APIs. Preserve historical source fixtures and snapshot bytes exactly.

| Legacy path identified by source | Required disposition |
| --- | --- |
| `lib.rs::MasterGraphEdge::ImplementationOf { implementation: StructureId, contract: StructureId }` | **D97-F1:** retire from every successor constructor, decoder, serializer, query and public export. The raw legacy type is offline-only; `ImplementationMapsOp`, `Dummy` or a generic edge must not become a bypass. |
| `TheoryExtension`, `StagedTheoryExtension.parent`, `TheoryMorphism`, `FlattenedTheoryView`, `ExtensionTypedEdges`, `theory_extends_theory` | Decode only in the legacy migration boundary. No successor arena, index, query alias or renamed surrogate stores them. |
| Theory-owned child keys and ordinal-bearing reusable content | Rebuild new templates from full old members; rebuild structure slots and all occurrence keys. Never reuse an old key with a new interpretation. |
| Generic proposition dependencies naming another Theory | Unsupported in FOEQ-1; reject rather than import it through a law or opaque payload. |
| Snapshot extension/Monoid populations and ancestry queries | Replace by direct-content/model populations and checked explicit queries. No mixed-schema snapshot authority. |
| Specialized Monoid staging, inherited evidence, derived-parent-model records | Reconstruct the complete direct interpretation and freshly check each law; no original evidence acceptance bit transfers. |
| Old source syntax, draft “inclusions”, normalized-IR output hierarchy, SSG/PSG stored maps | Versioned clause successors needed, as mapped in prior INVENTORY §5. Foreign source syntax survives only as source evidence. |

The migration input is an immutable exact old snapshot plus explicit selected records, legacy schema/checker identity, target profile and finite budget. First run the old independent reconstruction and validate every ancestor/map/member in the complete supported closure. Expand the full effective population, preserving its complete bindings and multiplicity. Then translate that population into new direct slots/templates, reconstruct the new records independently, and re-certify selected model interpretations. A migration report maps each old exact record/member to its successor or a named exclusion/refusal and retains original bytes and hashes.

Migrating one explicitly selected subpopulation is legal only with a complete inventory of omitted old records. A purported whole-snapshot migration cannot silently drop an unsupported relation/model/axiom. Any incoherent path, unresolved dependency, cycle not allowed by the legacy reader, unsupported domain/profile, missing evidence, unknown tag, output collision, budget refusal or unavailable required original byte causes refusal for the selected subject. No partially published successor. Source and destination paths must be distinct; failed conversion cannot edit or replace originals.

Legacy proof/admission metadata may be preserved as historical provenance but never acquires successor authority by translation. An unchanged Bool table can be rechecked; a foreign theorem requiring unavailable policy cannot be invented. Canonically equivalent new content from two old declarations may be deduplicated, but both declarations and the complete old→new provenance mapping remain distinct.

## 11. Lean G3 R1 output contract

**SOURCE.** The committed G2 decoder now exposes lossless NDJSON 3.1 records and a normalized view. `normalized.rs` explicitly retains absent package/module/source hashes, class/instance metadata, environment fingerprints and telescope policy as `Provided::Absent`; a kernel `Definition` does not establish “projection” or “instance”. The old seven-line placeholder is no longer the input. The sealed R0/R1 paper packets used the bound decoder source, not earlier G2 intentions; see the historical source bindings in README.

**ADOPTED STAGE B TARGET.** G3 R1 consumes a checked G2 export with the **exact export-file digest** as source identity, plus an explicit extraction profile and selected declarations. It must not invent absent per-file identity, instance priority, class metadata or a declaration fingerprint. A G3-specific receiver/telescope analysis derives what it needs from complete declared types/bodies, records its rule, and rechecks it; it must not pretend G2 already supplied that field. No trust in display-name resemblance alone.

The authentic fixture remains `monoid-A.ndjson`, SHA-256 `a1dc829d0410acbd99e6bbf0fc9e07f797674eebdbc8e0ffecf4544ac2f3ceec`, 658,119 bytes. R1 must independently confirm the same named population: six class-like declarations; 17 constructor fields; 17 projection declarations; six constructors; six recursors; two selected helper definitions; plus complete reachable outside dependencies and normalized metadata. These populations are separate (a constructor field and its projection are not one evidence row). Nothing here reruns Lean or certifies the capture in the kernel.

Required output is:

- checked direct Semigroup and **Monoid algebraic-core view** records in FOEQ-1, their complete templates/bindings, and export-bound named declarations;
- a separate extraction receipt with every census item, checked source path, receiver, universe substitution, field/type/theorem comparison, exact output slot or exclusion, dependency closure and resource disposition;
- unchanged authentic foreign bytes, including all unsupported NPow/Nat material, reachable by that receipt;
- no MG structure-to-structure relationship, whether “stored”, “unstored but authoritative”, or encoded as `ImplementationOf`.

Disposition tags are closed: `DirectSort`, `DirectOperation`, `DirectLaw`, `CheckedProjectionToSlot`, `CheckedHelperPathToSlot`, `RepresentationOnlyForThisView`, `RetainedUnsupported`, and `Rejected`. Each census member gets exactly one primary disposition, with a finite vector of explicit output/source bindings if it relates several items. `RepresentationOnly` does not say a constructor/recursor has no Lean semantics; it says this view does not publish it. Unknown additional fields cannot inherit a blanket unsupported tag without checking their identity and declared type. Unsupported essential input causes extraction refusal.

For Monoid's eight fields: `toOne`/`toMul` supply the exact receiver-relative unit/multiplication; `mul_assoc`, `one_mul`, `mul_one` supply the three equations after checked substitution; `toNPow`, `npow_zero`, `npow_succ` remain retained unsupported in this named core view. The proof that these omitted fields are redundant is neither needed nor claimed. Never label the result “complete Lean Monoid”.

`Monoid.toSemigroup` and `Monoid.toMulOneClass` are helper definitions constructing dictionaries, not two MG parent records. G3 checks their captured bodies/types and resolves both multiplication paths to the same receiver-relative operation occurrence. Preserve both checked foreign paths in the receipt. Receiver equality, projection index, universe substitution and operation identity must each be checked; matching names or signatures alone fails.

Carry over G3 R0's allowed δ/β/ζ/projection steps only under the reviewed extraction profile, with term growth, memoization-key construction, dependency lookup and repeated instantiation charged. The complete memo key includes export, source expression, receiver and substitutions/profile. A normalized result for one receiver cannot be recycled for another without checking. Opaque axioms/theorems are not unfolded; unsupported recursion and missing declaration bodies fail explicitly. R0's 10,000-step proposal is not adopted as a sufficient storage bound. Use explicit finite per-request limits under the same owning account; its exact implementation account belongs to the G3 R1 review.

No extracted structure or foreign dictionary is automatically a Loom model. Whole-instance operation/unit selections must stay paired and require the supported model checker. The two-interpreted-model fixture is synthetic unless genuine separately bound Lean instances are actually available. All successor G3 controls in CONTROLS §6 are **NOT RUN**.

## 12. Implementation sequence and review exits

**ADOPTED STAGE B TARGET.** These are finite implementation subjects with the review exits below. The owner adoption authorizes the first Stage B slice as a separately reviewed outside patch in `tools/master_graph_types`, followed by Lean G3; the assigned writers and task boundaries are recorded in [README](README.md#adoption-and-scope). No implementation acceptance, ordinary-compiler wiring or phase advancement follows from this documentation.

**SOURCE — 2026-10-08 schedule amendment:** [D1](../../roadmaps/LOOM_PLANS_ROUND_DECISIONS_2026-10-08.md#d1-literal-g3-may-overlap-b2) permits literal G3 extraction after reviewed B1 is usable, alongside B2; model/proof-dependent controls still wait for B2, and all G3 source, account and independent-review exits remain.

| Subject | Implement and verify | Exit / what remains |
| --- | --- | --- |
| B1: direct-content vertical | Versioned templates/structures/occurrence keys; independent reconstruction; fixed-map Exact queries; successor snapshot transaction; Semigroup/Monoid-core fixtures | Peer review plus exact resource/refusal and collision/mutation tests. No legacy or proof fallthrough. |
| B2: bounded comparison and controlled models | Bool cores/admissions, exact restricted views, FOEQ checker, bounded attempt provider, three outcomes, mode partition and consumed-certificate offline replay in a test consumer | This is part of the selected small slice, not indefinite deferral of “try proofs”. Independent checker review precedes accepting its results. No ordinary pipeline phase advance. |
| G3 R1: extraction | Revise G3 output/census controls to this contract, against committed G2; keep original export and all exclusions | Independent source/foreign-path/resource review. Authenticated decoder output alone is not Lean theorem verification. |
| Offline migration | Isolated legacy loader, complete expansion/reconstruction, explicit model recertification, immutable originals | Can be delivered after the first vertical; until then old snapshots explicitly reject. No live adapter required. |
| Real SSG/PSG consumer | Concrete session policy, program use and offline replay; use-only bundle population | Separate implementation card/authority alignment; no broad SRE/compiler integration from this contract. |

No new database, generic graph canonicalizer, general theorem prover, broad Lean import, existing-limit increase or compiler cutoff change is a prerequisite of B1. Conversely B1 success alone cannot be reported as complete proof mode, G3, model migration or production use.

## 13. Recorded default-mode decision and evidence limits

**SOURCE.** At 2026-10-08 00:03:49.286 CDT, the owner answered **“Exact by default (Recommended)”** to “Which comparison mode should the compiler use by default (both are always available via the option)?” The selected option makes proof attempts opt-in per compile with an explicit budget. The two-line record is cited in [README](README.md#owner-records), SHA-256 `1d38eacdc7b96c5b2f6499cc822d21a539bbda2c47e159f907182f3d58699b58`; original question/answer locators are 47513/47515, and the answer raw-line SHA-256 excluding its terminator is `901e0baf0e915d5078995c2ac0cd40d9a40f2481dc63502481dcaa67c20bf689`. The sealed R1 `DEFAULT_OWNER_RECORD_CHECK.json` is cited by path/hash in README. Cards 0148/0102 are routing, not owner authority. This closed the default question; the subsequent Stage A adoption establishes this contract as the Stage B target, while implementation acceptance remains open.

No new decision is requested about receipts, legacy handling, no hierarchy, export identity or the first small slice; those are already answered. Detailed budgets are explicit request/profile operands in this contract, not a new universal production ceiling. A default budget or broader logic profile would require a later measured implementation proposal, not an invented capacity guarantee here.

**SOURCE / verification limits.** The sealed R1 author and independent D101 review packets contain the finite input, authority, grammar and mathematical checks cited in [README](README.md#sealed-review-chain). They establish their paper scopes only. All required Rust, native, Lean, migration, project Python, route, publication and compiler-option controls remain NOT RUN here. Stage A is adopted as the Stage B target; implementation acceptance, conformance and CURRENT routing are not established. No repository write, Git command, build, network, incoming author/peer script or migration is performed by this outside documentation patch.
