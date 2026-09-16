# Lean transpiler and memory-management recovery

**Date:** 2026-09-12  
**Ledger increment:** Draft9, RC-455–RC-502 (48 records).  
**Predecessor ledger:** Draft8, 454 preserved records.  
**Role:** Focused reading companion to the complete 502-record ledger. Section numbering matches that ledger; cross-references to RC-001–RC-454 resolve in the complete ledger.  
**Authority:** Historical recovery, verified external context and proposed constructions—not compiler implementation or semantic adoption.

The exact four sources, original-byte locators, bibliography, predecessor, documentary patch and executed miniature controls are in the companion ZIP.

---

## 56. Lean-transpiler and memory-management recovery: source and authority boundary

### 56.1 Scope and principal reconstruction

This increment continues the open-minded recovery method used in Draft8. Its inputs are three historical conversations and one supplied research report. **MM means memory management here**, as in the supplied allocation/lifetime/RC material. The principal focus is the Lean transpiler: what its actual embedded code preserves, what its proposals intended, and how a sound, useful import boundary can be reconstructed without implementing all of Lean inside Loom.

The strongest recoverable architecture is not “transpile all mathematics into plausible Loom text.” It is **preserve the mathematical subject, establish a selected interpretation, and separately establish the executable resource contract**. That makes a rich mathematical archive useful even when only a small native language fragment is executable. It also lets the memory model learn from Lean without inheriting Lean’s runtime ABI, ownership policy or proof assumptions silently.

The 48 appended records are RC-455–RC-502. They strengthen earlier Lean leads, especially RC-083, RC-112, RC-203 and RC-350, rather than claiming those ideas were previously absent. RC-139 and the recent recipe/observation records remain important MM cross-references. Earlier statuses are retained as historical text; the appended judgment is the reassessment.

This is a recovery and proposed-design artifact. It is **not a live compiler audit, a Lean proof, a verified transpiler, an implemented memory manager, a specification adoption, or permission to reopen a frozen gate**. A report inside a conversation that a test passed remains a historical report unless its actual executable subject and receipt are available. The current compiler’s separately adopted semantic/physical boundaries continue to govern.

### 56.2 Sources and reading coverage

| Key | Uploaded source | Recovery emphasis |
|---|---|---|
| LM-S1 | `Language Spec and Codebase Exchange(1).md` | Lean importer planning, discovery of fake export fixtures, two embedded parser generations, proof/instance/phantom handling, recursion-family sketch, linker/runtime code |
| LM-S2 | `Loom Compiler Code Review.md` | Namespaces, universes, instance registration/directory, later parser/generator implementation, semantic testing request and native integration |
| LM-S3 | `Loom Spec_ Ready For Code(1).md` | Inference and specialization evolution, constructor representation, allocation, drop, escaping closures and the move-versus-RC mistake |
| LM-S4 | `Weaving Memory_ A Provably Correct Approach for the Loom Language(1).md` | Hybrid ownership/regions/sharing thesis; overclaims about GC, linearity, zero cost and global optimality |

All four original files are preserved in the bundle. Source ranges below use their byte-backed Markdown’s **physical lines**. Several lines contain entire multi-file code drops; `source-locators.json` provides literal-symbol offsets inside those original bytes. Reformatted working views are not substituted for the originals.

The conversations were read by their chronological design exchanges and targeted embedded implementations. The large backend listings were inspected for the recovered issues relevant to this task; this is **not** a line-by-line acceptance review of every bundled legacy Rust module. In particular, no present repository comparison was performed and no historical module is declared currently installed.

LM-S1’s arc matters. It first presents invented export records; later it notices their mismatch with an actual exporter format; then it supplies a substantially more structured indexed parser. That is real conceptual progress. Nevertheless, the later parser still discards meaning in specific places. LM-S2 then adds model-directory and mutual-group information but continues using some string-based reconstruction and empty method-map scaffolding. The later reviewers’ praise does not settle those defects.

LM-S3 also shows progress rather than one uniformly wrong design: the initial in-place constructor pass becomes contextual inference and finally specialization by cloning. The useful endpoint is stronger than the literal sketch: complete substitution/context keys, scoped unknowns, transactional recursion and delayed physical layout.

LM-S4 is treated as a supplied research proposal. Its cited mix of forums and explanatory sources is not adopted as verification; selected claims were checked against the primary sources in §62.

### 56.3 Reading map

Read §58 for the reconstructed Lean import architecture; §59 for concrete positive constructions; §60 for the MM consequences; §61 for a bounded experimental sequence and placement in existing lanes. §57 is the detailed recovery register. §62 gives external sources and exactly what was checked. §63 gives executable-control limits and documentary preservation.

## 57. Recovered and strengthened records

The labels in this section are editorial recovery dispositions, not compiler capability or authorization states. RECOVER-INTERFACE identifies a useful boundary; RECOVER-CONSTRUCTION a concrete mechanism; RECOVER-PRINCIPLE a general design constraint; RECOVER-EXPERIMENT or RECOVER-HYPOTHESIS a proposed investigation; HISTORICAL-POINTER a source-recovery lead; RECOVER-NEGATIVE a discriminating counterexample. None by itself supplies implementation evidence. Proposed experiments are future work except where §63 explicitly identifies an executed miniature control.

### RC-455 — Versioned authentic exports, rather than a universal “Lean export” parser

**Historical source:** LM-S1:L278, L473–566; LM-S2:L7 and L505; exporter investigation and RealExportParser.

**Historical claim or mechanism.** The early fixtures were invented human-readable declarations, and the later correction still prescribed an assumed lean --export command. A version string was retained without a complete compatibility decision. The discovery of the fixture mismatch is valuable historical evidence, not proof that every later indexed example was authentic.

**Grounded reconstruction and disposition.** RECOVER-INTERFACE. Select an exporter/Lean/environment/format tuple and retain its inputs and authentic outputs. Keep an explicit adapter for each recovered format actually needed. Current web research observes the separate lean4export tool and NDJSON 3.1.0; that observation does not automatically retire the historical 2.0.0 lane or select a Loom toolchain. A generated artifact and a hand-written parser unit fixture have different provenance, and both can be useful.

**Proposed discriminating experiment.** Generate a pinned small declaration closure; record executable, module roots, options and output. Reject an unselected format version. Retain a deliberately malformed hand-written fixture without calling it producer evidence.

**Earlier ledger connections:** RC-083, RC-112.

**Primary-source checks:** LM-E01, LM-E02, LM-E03 (scopes and limits in §62).

### RC-456 — A faithful imported term graph before native Loom projection

**Historical source:** LM-S1:L278, L375, L566; LM-S2:L13–72 and L505.

**Historical claim or mechanism.** The proposed .loom emitter was made the canonical mathematical source, even while reconstructed terms were converted back to strings and interpreted heuristically.

**Grounded reconstruction and disposition.** RECOVER-PRINCIPLE / INTERFACE. Keep an exact imported kernel-language graph and raw source archive; derive a separately checked Loom semantic projection for a selected fragment. Human-readable .loom can be an inspection view or an independently checked ordinary library source, not an unverified semantic bottleneck. “Normalized IR” should mean a specified data schema unless actual reduction is explicitly selected; fully normalizing every proof or definition is neither implied nor free. These are responsibilities, not a demand for three new compiler IRs.

**Proposed discriminating experiment.** Roundtrip the selected wire schema without losing meaning-bearing fields. Then mutate a projection while leaving the import unchanged: wire roundtrip may pass, but correspondence must fail.

**Earlier ledger connections:** RC-083, RC-112, RC-203.

**Primary-source checks:** LM-E02, LM-E04 (scopes and limits in §62).

### RC-457 — Universe arguments belong to each constant occurrence

**Historical source:** LM-S1:L566 and LM-S2:L505: Expr::Const, parse_expr_const, reconstruct_universe, to_loom_syntax; LM-S2:L100–106.

**Historical claim or mechanism.** Const(name) drops level applications; Type u is flattened or all Sort nodes are rendered as Type. The IMax comment also gives the wrong positive-second-argument formula.

**Grounded reconstruction and disposition.** RECOVER-INTERFACE. Preserve universe expressions and each occurrence’s complete substitution, even when the selected Loom surface exposes none of them. Distinguish Sort 0 from Type 0 and a universe parameter from a theory Sort. Executable specialization may erase universe information only after its effect on the selected meaning is bound. An unsupported universe profile must remain unsupported rather than be silently collapsed to level zero.

**Proposed discriminating experiment.** Two occurrences of one constant at different universe substitutions must remain distinguishable before justified specialization. Exercise imax(5,0)=0 and imax(1,4)=4. Test unknown level references and omitted substitution arguments.

**Earlier ledger connections:** RC-372.

**Primary-source checks:** LM-E02, LM-E05 (scopes and limits in §62).

### RC-458 — Binder-aware dependent terms, with display names kept nonauthoritative

**Historical source:** LM-S1:L566; LM-S2:L505: LoomType::Arrow/Var and to_loom_syntax.

**Historical claim or mechanism.** The reconstruction retains some binder data but printing drops the binder from dependent Pi expressions; free variables may be rendered as plausible placeholder names.

**Grounded reconstruction and disposition.** RECOVER-INTERFACE. Preserve binding structure and the dependent codomain, with capture-avoiding substitution. Alpha-renaming display names must not change the selected term, while changing a de Bruijn reference must. A shared open expression can be legal under one binder context and not another; validate occurrence scope instead of globally banning open subterms in an expression table. Ordinary arrows are a verified nondependent special case, not the default replacement for Pi.

**Proposed discriminating experiment.** Rename a binder without changing references; preserve canonical meaning. Change Var(0) to an outer Var(1), remove its binder, or substitute beneath a lambda; require the appropriate distinct result or rejection.

**Earlier ledger connections:** RC-372, RC-454.

**Primary-source checks:** LM-E02, LM-E05 (scopes and limits in §62).

### RC-459 — A projection must retain the actual model or value being projected

**Historical source:** LM-S1:L566 and LM-S2:L505: LoomType::Proj and its to_loom_syntax arm.

**Historical claim or mechanism.** The stored projection includes struct_expr, but the emitter prints only structure-name and field ordinal. This discards the receiver, so two distinct implementations can collapse to the same output.

**Grounded reconstruction and disposition.** RECOVER-PRINCIPLE. Bind a field projection to the exact selected receiver expression, structure identity, field position and applicable substitutions. Display can abbreviate that structure only without becoming the semantic identity. This is especially consequential for algebra imports: two models over Bool may choose different operations or units. No operation index can recover a receiver that was already discarded.

**Proposed discriminating experiment.** Project the unit from Boolean conjunction and disjunction monoids. The same structure/field label has different receiver-dependent values. A lossy emitter should be rejected by the translation checker.

**Earlier ledger connections:** RC-203, RC-350.

**Primary-source checks:** LM-E02 (scopes and limits in §62).

### RC-460 — Constructor telescopes separate parameters, indices, proofs and payload

**Historical source:** LM-S1:L566; LM-S2:L505: extract_fields_from_arrow and extract_fields_from_arrow_with_translation.

**Historical claim or mechanism.** The later structured path still turns every Pi input into a field and then passes its pretty string through the old type translator. Explicit num_params/num_indices information is not enough if the generator ignores its role.

**Grounded reconstruction and disposition.** RECOVER-INTERFACE. Interpret the complete constructor telescope against its parent declaration. Instantiate uniform parameters, preserve index equations and dependent relationships, and separately determine computational relevance. Implicit syntax is not a synonym for erased data; explicit syntax is not proof of runtime relevance. Only a selected runtime realization chooses payload fields and layout. This keeps constructor meaning independent of a particular Lean or Loom heap layout.

**Proposed discriminating experiment.** Use a parametric List constructor, a length-indexed vector constructor and a proof-bearing subtype. Check semantic binder classification independently of payload-field classification; reject a missing constructor instead of silently emitting a smaller AVS.

**Earlier ledger connections:** RC-372, RC-483.

**Primary-source checks:** LM-E02, LM-E06 (scopes and limits in §62).

### RC-461 — Mutual declarations as atomic groups, not a blanket DAG prohibition

**Historical source:** LM-S1:L278 and L566; LM-S2:L7 and L505: inductive-group information and graph construction.

**Historical claim or mechanism.** One plan forbids all graph cycles while also proposing mutual inductives. Another reserves placeholders without defining which partially constructed groups may escape.

**Grounded reconstruction and disposition.** RECOVER-CONSTRUCTION. Distinguish recursive declaration groups from proof-dependency cycles and runtime reference cycles. Reserve local identities for the declared group, validate the complete group and external dependencies, and publish it atomically. Condense the group graph only where the selected dependency relation warrants it. Kernel acceptance of an inductive group and executable support for its eliminator remain separate questions.

**Proposed discriminating experiment.** Import a two-member mutual group successfully; omit one constructor or corrupt one member’s universe and ensure neither member is published as accepted. A separate cyclic proof justification must not acquire authority from the inductive-group mechanism.

**Earlier ledger connections:** RC-083, RC-139.

**Primary-source checks:** LM-E02, LM-E03 (scopes and limits in §62).

### RC-462 — Declaration kind, opacity, reducibility and safety are independent facts

**Historical source:** LM-S2:L7, L108–142 and L505; LM-S1:L566 declaration variants.

**Historical claim or mechanism.** The plan maps reducibility hint letters into operation/law/axiom classifications and suggests skipping partial or unsafe forms as though one hints field expresses all of these properties.

**Grounded reconstruction and disposition.** RECOVER-INTERFACE. Retain declaration kind, body availability, reduction policy, safety classification and trust assumptions separately. A theorem with an opaque proof still has a proof; an opaque computational definition is not thereby an axiom. A safe mathematical declaration need not have an executable realization in Loom. Keep unsupported data archived and unadmitted rather than coercing it into another declaration kind.

**Proposed discriminating experiment.** Use a definition, opaque definition, theorem and axiom with similar-looking types. Changing only one status must not silently change the others. Require a separate selected route for partial/unsafe runtime use.

**Earlier ledger connections:** RC-083, RC-203.

**Primary-source checks:** LM-E02, LM-E07 (scopes and limits in §62).

### RC-463 — Instance registration is not inferred from spelling or class inhabitation

**Historical source:** LM-S2:L79–142, L505 and L507–559: is_instance and final advice.

**Historical claim or mechanism.** The code tries inst-name patterns first, then type shape; later advice treats a class-typed definition as sufficient proof of instance registration. Neither establishes Lean’s actual registration and scope.

**Grounded reconstruction and disposition.** RECOVER-INTERFACE. Export registration and relevant elaboration metadata in a sidecar when reproducing source-level search is a selected goal. Otherwise consume the already selected instance term in elaborated expressions and avoid reproducing search at all. A class inhabitant can be a useful explicit model without being registered for implicit resolution. Heuristics can propose candidates for review, not grant registration.

**Proposed discriminating experiment.** A registered non-inst-named definition, an inst-prefixed ordinary Nat definition, and an unregistered class inhabitant must be distinguished. Test a local instance overriding a global candidate without globally publishing it.

**Earlier ledger connections:** RC-203, RC-350.

**Primary-source checks:** LM-E08, LM-E09 (scopes and limits in §62).

### RC-464 — A model directory preserves alternatives; resolution selects one meaning

**Historical source:** LM-S2:L7 and L505: InstanceDirectory::add/find.

**Historical claim or mechanism.** The dictionary maps (Contract,Carrier) to one name; adding another candidate overwrites the first. Sorting final output does not repair this insertion-order-dependent semantic loss.

**Grounded reconstruction and disposition.** RECOVER-CONSTRUCTION. Index candidates by exact class application and witness identity; retain all admissible alternatives. Selection is a separate operation with explicit context, policy, substitutions and ambiguity behavior. Bind the selected witness in downstream artifacts. A discovery index may be incomplete, but must not claim completeness or unique implicit resolution from its current contents.

**Proposed discriminating experiment.** Insert additive and multiplicative models in opposite orders; candidate content remains the same. Explicit requests choose their named witness. An ambiguous implicit request must follow the selected Loom contract, not HashMap last-writer behavior.

**Earlier ledger connections:** RC-203, RC-350.

**Primary-source checks:** LM-E08, LM-E09 (scopes and limits in §62).

### RC-465 — Extract model members by receiver-bound projection and checked reduction

**Historical source:** LM-S2:L505: generate_impl and empty implementations; existing RC-203/RC-350 exporter recovery.

**Historical claim or mechanism.** The recovered directory can name a model while leaving its member map empty. Earlier recorded recovery contains the more promising projection/WHNF approach, but these conversations do not demonstrate its later completion.

**Grounded reconstruction and disposition.** RECOVER-CONSTRUCTION / HISTORICAL-POINTER. For each selected structure field, construct its projection from the exact witness and instantiate its full telescope. Bounded reduction may expose a constant implementation, a lambda, an inherited substructure or a residual expression. Preserve that result’s full term and type; do not require every implementation to reduce to a global function name. Bind inherited field origins explicitly.

**Proposed discriminating experiment.** Check direct fields, inherited fields, wrapper instances, parameterized models and a method remaining as a lambda. Missing or incompatible fields block model realization; the directory entry alone never supplies the method.

**Earlier ledger connections:** RC-203, RC-350.

**Primary-source checks:** LM-E02, LM-E08 (scopes and limits in §62).

### RC-466 — Operation names are useful search vocabulary, not universal identities

**Historical source:** LM-S2:L24–32, L85–98 and L133–142.

**Historical claim or mechanism.** The claim that add is one universal concept makes short spelling stand in for meaning. It also confuses search across candidates with resolving a source use.

**Grounded reconstruction and disposition.** RECOVER-PRINCIPLE. Preserve exact declaration identity and selected model/operation application. Retain simple-name and structural indexes as optional discovery interfaces. The positive ambition survives: a navigator can search many mathematically related operations, but its result includes the relationship and selected interpretation rather than asserting that same-spelled operations are interchangeable.

**Proposed discriminating experiment.** Two add operations with identical signatures but different behavior remain distinct. A namespace rename can alter presentation without authorizing a semantic merge. A user can still find both through the short-name index.

**Earlier ledger connections:** RC-203, RC-399.

**Primary-source checks:** LM-E09, LM-E10 (scopes and limits in §62).

### RC-467 — Module provenance, namespaces, visibility and filesystem placement remain distinct

**Historical source:** LM-S2:L46–54, L85–98, L124–142; LM-S1:L278.

**Historical claim or mechanism.** The plan alternates between deriving namespaces from paths and deriving paths from names, assumes all declarations are public, and treats a hierarchical module path as a declaration name.

**Grounded reconstruction and disposition.** RECOVER-INTERFACE. Store original module/environment provenance and exact hierarchical names independently from output packaging. File grouping is a replaceable view. Preserve source visibility metadata only to the extent the selected source-reproduction interface promises it; raw kernel declarations used as explicit mathematical inputs need not mimic every open command. No private helper is automatically a public Loom API.

**Proposed discriminating experiment.** Move a declaration to another emitted file without changing its exact import identity. Keep same-named declarations from different namespaces distinct. Test private/generated names and case-folding collisions in the host filesystem.

**Earlier ledger connections:** RC-399.

**Primary-source checks:** LM-E10 (scopes and limits in §62).

### RC-468 — Proof-term retention and dependency indexes are complementary products

**Historical source:** LM-S1:L312–340 and L375/L566; LM-S2:L108–122.

**Historical claim or mechanism.** Proof terms are dismissed as unreadable and theorem-only dependency comments are proposed as the entire useful proof record. Runtime irrelevance is confused with archival uselessness.

**Grounded reconstruction and disposition.** RECOVER-PRINCIPLE. Preserve exact proof terms or recoverable references under their environment and checking policy, while deriving compact dependency indexes for browsing, scheduling and diagnostics. Exclude neither instance proof fields nor computational dependencies just because they are less readable. Human source/tactic text can be an optional provenance view; it generally cannot be reconstructed from an elaborated term.

**Proposed discriminating experiment.** Change a theorem’s body while retaining its name/dependency list. The exact proof subject changes, even if a reviewed policy later admits both proofs of the same statement. Demonstrate retrieval after proof-body eviction without treating a missing body as a newly checked proof.

**Earlier ledger connections:** RC-083, RC-350.

**Primary-source checks:** LM-E06, LM-E11 (scopes and limits in §62).

### RC-469 — A selected semantic correspondence checker is the useful recovery of loom-diff

**Historical source:** LM-S1:L346–371: the owner requests formal diff/equivalence; proposed deferral to Week 10.

**Historical claim or mechanism.** The response claims golden files give roughly 80% semantic confidence and postpones semantic comparison until broad translation is complete. No basis for that confidence percentage is supplied.

**Grounded reconstruction and disposition.** RECOVER-CONSTRUCTION. Start with an independently specified source-to-target meaning relation for the selected supported fragment. Compare exact operators, binders, domains and assumptions, then check the applicable preservation argument. A structural diff is a discriminator, not a universal semantic-equivalence decision procedure. A reversible serializer can validate fidelity without proving that either side denotes the intended theorem.

**Proposed discriminating experiment.** Translate a small Boolean law correctly, then change its selected operator or unit while retaining all names and parseable syntax. The semantic correspondence check must reject the mutation even if both sides parse and the source proof is valid.

**Earlier ledger connections:** RC-083, RC-112.

**Primary-source checks:** LM-E11, LM-E12 (scopes and limits in §62).

### RC-470 — Logical statements, Boolean decisions and temporal claims need separate bridges

**Historical source:** LM-S1:L278, L375 and L566: translate_proposition and generated law syntax; LM-S2:L34–44.

**Historical claim or mechanism.** Wrapping every proposition in □ and replacing numeric equality by ⇔ does not preserve logical meaning. Parsing such a law establishes neither its typing nor proof.

**Grounded reconstruction and disposition.** RECOVER-INTERFACE. Translate logical constructors against an explicitly selected logic interpretation. Keep equality on a carrier, equivalence of propositions, executable Boolean predicates and trace-temporal modalities distinct. A theorem can justify pointwise invariance on a trace only after specifying the state interpretation and the quantification/definedness conditions; the box is not supplied by theoremhood alone.

**Proposed discriminating experiment.** Keep a numerical equality and a proposition equivalence distinct; reject an unbound variable hidden by pretty output. A correct pointwise Boolean invariant over an explicit finite trace is a separate positive example, not a general temporal import rule.

**Earlier ledger connections:** RC-372, RC-454.

**Primary-source checks:** LM-E06, LM-E07 (scopes and limits in §62).

### RC-471 — A trusted mathematical import can precede executable translation

**Historical source:** LM-S1:L278–342; LM-S2:L13–72 and L108–142.

**Historical claim or mechanism.** The original plan makes complete mathlib import a prerequisite for ordinary compiler progress, while discarding unsupported logic to meet a percentage target.

**Grounded reconstruction and disposition.** RECOVER-CONSTRUCTION. Preserve rich mathematics in a separately interpreted, pinned archive even when native Loom can consume only a bounded theory fragment. Admit useful statements through the existing selected bridge and keep their scope explicit. Alternatives include a checked embedded fragment, independently checked external evidence, or retained opaque research material. None requires the ordinary compiler to call Lean live or implement all dependent syntax first.

**Proposed discriminating experiment.** Import a rich declaration for inspection without making it executable. Admit one finite algebraic interpretation with exact evidence and use it in two ordinary clients. Reject an attempt to promote an unsupported dependency through the inspection interface.

**Earlier ledger connections:** RC-083, RC-112, RC-350.

**Primary-source checks:** LM-E11, LM-E12 (scopes and limits in §62).

### RC-472 — Refinement representations recover a bounded part of dependent-type translation

**Historical source:** LM-S1:L278, L292–298, L375 and L566; LM-S2:L505: phantom laws.

**Historical claim or mechanism.** A name like Vec, Fin or Matrix automatically generates length/bound/dimension laws; a phantom marker is treated as sufficient proof of the invariant.

**Grounded reconstruction and disposition.** RECOVER-CONSTRUCTION. Define an explicit representation relation, for example ρ(n,xs) iff length(xs)=n. Constructors establish it and operations preserve or deliberately transform the index. A hidden proof field may be erasable after validation, but the invariant is not optional. An existentially hidden index can use a dependent package with explicit elimination. General Sigma families can require varying runtime shapes, so the List-plus-phantom example is not a universal encoding.

**Proposed discriminating experiment.** Check empty/cons/map/append against their exact index equations; reject a mismatched index. For a tagged family with fibers of different cardinality, require the payload to inhabit the selected fiber. See finite controls and §59.3.

**Earlier ledger connections:** RC-372, RC-454.

**Primary-source checks:** LM-E05, LM-E06, LM-E13 (scopes and limits in §62).

### RC-473 — Quotients can be exposed through invariant operations without universal canonicalization

**Historical source:** LM-S1:L278 and L566; LM-S2:L7 and L505: quotient handling/deferred imports.

**Historical claim or mechanism.** Quotients are treated mainly as a source of failures or as requiring all advanced dependent machinery. The supplied quotient parser representation is too weak to establish executable semantics.

**Grounded reconstruction and disposition.** RECOVER-CONSTRUCTION. Keep a quotient mathematical subject and expose only operations proved compatible with its equivalence relation. In selected decidable cases, canonical representatives give an executable model; otherwise use a setoid-style representation or retain nonexecutable mathematics. Different representative bytes need not mean unequal quotient values, and arbitrary representative inspection cannot be exported as a quotient operation.

**Proposed discriminating experiment.** Use parity classes over a finite integer sample. Parity is well-defined on classes; raw representative order against a fixed threshold is not. A canonical finite model is a positive control, not proof of a generic quotient normalizer.

**Earlier ledger connections:** RC-112, RC-372.

**Primary-source checks:** LM-E13 (scopes and limits in §62).

### RC-474 — Erasure distinguishes proof irrelevance from computationally relevant evidence

**Historical source:** LM-S1:L566; LM-S2:L108–122 and L505; LM-S4:L53–57.

**Historical claim or mechanism.** Proofs are globally called ignorable; some typeclass values and implicit binders are treated as if they were merely proof metadata.

**Grounded reconstruction and disposition.** RECOVER-PRINCIPLE. Determine relevance from the selected semantics, not spelling, binder visibility or the word evidence. The tag of a decision object can direct execution even when its attached proof erases. An algebra model can contain executable methods. Preserve the exact selected method/index relationship through erasure, then separately validate Loom usage and failure obligations. Lean natural/integer semantics also must not silently become checked i64 behavior.

**Proposed discriminating experiment.** Keep both outcomes of a decision object after removing its proof payload. Compare total integer associativity with checked-i64 ordered outcomes at the overflow boundary. Two proofs of the same meaning may share a specialization; two selected meanings may not.

**Earlier ledger connections:** RC-139, RC-372.

**Primary-source checks:** LM-E06, LM-E08, LM-E14 (scopes and limits in §62).

### RC-475 — Best-effort import has a dependency-closed admission boundary

**Historical source:** LM-S1:L278; LM-S2:L55–72 and L129–142.

**Historical claim or mechanism.** Continue-on-error is paired with a percentage-success criterion, without defining whether declarations depending on failed items remain usable.

**Grounded reconstruction and disposition.** RECOVER-CONSTRUCTION. Continue collecting independent records and diagnostic information, but compute admission from local validation plus the required dependency closure. An unavailable constructor, universe, model or proof assumption blocks its relying declaration. Quarantined content remains useful for recovery and future adapters. Keep failures, unsupported fragments and incomplete attempts distinct; no dummy declaration fills a semantic hole.

**Proposed discriminating experiment.** A valid independent component publishes while a root depending on a missing declaration stays unadmitted. Repairing that dependency can later enable the root through fresh closure validation. Partial mutual groups must not publish.

**Earlier ledger connections:** RC-083.

**Primary-source checks:** LM-E02, LM-E11 (scopes and limits in §62).

### RC-476 — Measure preserved useful declarations rather than file-count success

**Historical source:** LM-S1:L278, L346 and L566; LM-S2:L7, L50–62 and L133–142.

**Historical claim or mechanism.** Targets such as 50,000 files, 35,000 instances and 80% successful transpilation are treated as correctness or planning facts without a pinned corpus census.

**Grounded reconstruction and disposition.** RECOVER-EXPERIMENT. Count requested declarations, decoded records, validated source declarations, semantically projected declarations and actually admitted consumers separately. Bind denominators to a selected dependency closure and record repeated/generated aliases. Report reasons for unsupported cases. A small successfully reused theory relationship is a more informative milestone than many parseable empty impl blocks.

**Proposed discriminating experiment.** Compare a corpus producing many inspection records but no executable method with one producing a small complete model used by two clients. The report must not rank them as the same support claim. No historical count is promoted to a current mathlib statistic.

**Earlier ledger connections:** RC-083, RC-350.

**External-check status:** Source-based reconstruction or direct reference reasoning; not presented as an independently verified external result.

### RC-477 — Incremental import reuses immutable subjects, not mutable truth

**Historical source:** LM-S2:L64–72; LM-S1:L278 live updates/handshake proposals.

**Historical claim or mechanism.** An API accepting changed files and an existing graph is treated as sufficient preparation for incremental mathematics. Files alone omit selected instance and assumption dependencies.

**Grounded reconstruction and disposition.** RECOVER-CONSTRUCTION. Preserve immutable imported subjects; let a session select exact versions and admitted evidence. Track dependencies used by each result, including resolution-policy/candidate-set dependencies where implicit selection was involved. Changed source may invalidate applicability without falsifying a theorem about the previous source. First reuse complete module/closure summaries; a universal incremental engine is not required.

**Proposed discriminating experiment.** Reuse a theorem after changing an unrelated emitted filename; reject reuse after changing its actual selected operator. Adding a competing implicit model can affect selection without modifying either model’s own mathematics.

**Earlier ledger connections:** RC-399, RC-454.

**Primary-source checks:** LM-E09, LM-E11 (scopes and limits in §62).

### RC-478 — The two-stage .loom workflow is an inspection and restartability feature

**Historical source:** LM-S2:L13–22 and L64–72; LM-S1:L278 pipeline.

**Historical claim or mechanism.** Separation of transpilation from graph building is useful, but re-parsing display-oriented .loom is declared uniquely necessary and canonical before semantic fidelity is established.

**Grounded reconstruction and disposition.** RECOVER-INTERFACE. Preserve the restartable stage boundary while allowing a checked structured package as the authoritative input. A .loom library can be generated and passed through the ordinary source pipeline when that projection is complete; otherwise provide a readable projection with exact backlinks. Do not maintain an independently editable duplicate definition of the same imported law.

**Proposed discriminating experiment.** Rebuild the graph from a retained semantic package without re-running Lean. Editing only the readable view cannot silently amend imported authority. A fully selected .loom projection must survive ordinary binding and evidence admission.

**Earlier ledger connections:** RC-112, RC-399.

**Primary-source checks:** LM-E01, LM-E02 (scopes and limits in §62).

### RC-479 — Shared expression DAGs reduce archive expansion but need contextual caches

**Historical source:** LM-S1:L566 and LM-S2:L505: reconstruct_type_impl recursively produces Box trees.

**Historical claim or mechanism.** Indexed sharing is expanded back into nested boxed trees; a later naive memoization by expression ID alone could reuse a context-dependent name interpretation.

**Grounded reconstruction and disposition.** RECOVER-CONSTRUCTION. Retain immutable DAG references and perform context-sensitive operations with appropriate environment/substitution keys. Structural decoding can share an open term; scope checking and semantic normalization depend on the use context. Bound recursion, node count, normalization work and retained bytes independently. Do not infer that compact DAG storage makes every occurrence-sensitive computation cheap.

**Proposed discriminating experiment.** For T₀=leaf and Tₙ₊₁=pair(Tₙ,Tₙ), retain n+1 nodes while distinguishing the 2^(n+1)-1 unfolded occurrences. Reuse Var(0) under two contexts without confusing their binders. Exercise cyclic malformed table references.

**Earlier ledger connections:** RC-112, RC-372.

**Primary-source checks:** LM-E02, LM-E03 (scopes and limits in §62).

### RC-480 — Proof storage has its own lifetime and retrieval obligations

**Historical source:** LM-S1:L312–340; LM-S2:L108–122; LM-S4:L19–35.

**Historical claim or mechanism.** The only choices offered for large proof bodies are comments, immediate retention, or discard. This misses the distinction between immutable evidence content and hot working memory.

**Grounded reconstruction and disposition.** RECOVER-INTERFACE. Keep small semantic claims, source bindings and admission records available to the consumer while storing large proof bodies as immutable recoverable content. Eviction is a storage act, not proof invalidation; rechecking requires the body and its dependencies or the applicable retained-evidence policy. Borrowed views into an archive must keep their backing alive. This applies to importer memory before any runtime MM redesign.

**Proposed discriminating experiment.** Evict a proof body after recording a checked subject. A permitted retained claim stays applicable; a request requiring rechecking either reacquires exact content or remains unestablished. A session must not retain a dangling view into unmapped storage.

**Earlier ledger connections:** RC-083, RC-139.

**Primary-source checks:** LM-E11 (scopes and limits in §62).

### RC-481 — Recover the actual transpiler inventory and test provenance without inventing completeness

**Historical source:** LM-S1:L375/L566; LM-S2:L505; embedded file inventories and test_real_export.

**Historical claim or mechanism.** Large code drops contain real module bodies, placeholders and tests, while responses call them complete. Several so-called real export tests are still literal hand-written strings; a file path alone does not identify exporter provenance.

**Grounded reconstruction and disposition.** HISTORICAL-POINTER / RECOVER-NEGATIVE. Preserve the named parser/generator/emitter/instance-directory/test modules as recovery evidence. Record which bodies are present and which reported runs are only narrative. Distinguish an authentic imported corpus fixture, a hand-written unit vector, a parser smoke test and a semantic consumer test. None establishes current code availability or whole mathlib conformance.

**Proposed discriminating experiment.** Use the source locator register to recover the exact embedded symbol. Require a producer-bound sample for exporter integration while retaining hand-written malformed inputs as legitimate unit tests. Do not overwrite old fixtures to make provenance look stronger.

**Earlier ledger connections:** RC-083, RC-203, RC-350.

**Primary-source checks:** LM-E01 (scopes and limits in §62).

### RC-482 — Match the intended theorem in a trusted context as well as checking its proof

**Historical source:** LM-S1:L346–371; LM-S2:L34–44; web validation update.

**Historical claim or mechanism.** Name/statement-string matching and successful proof checking can still certify a statement interpreted under unintended local notation, definitions or instances.

**Grounded reconstruction and disposition.** RECOVER-CONSTRUCTION. Bind the challenge or intended source statement in a trusted environment separately from an unreviewed producer. Match full elaborated statements and dependencies, then validate proofs and the Loom interpretation. Comparator-style tooling is a relevant current precedent, not a substitute for Loom’s own translation correspondence. Import/build tasks execute code and need an appropriate isolation boundary when producers are untrusted.

**Proposed discriminating experiment.** A proof of a same-spelled but redefined relation fails intended-statement matching. A valid proof using an unselected axiom is rejected by the chosen assumption policy. A correct Lean statement paired with a wrong Loom projection still fails the bridge.

**Earlier ledger connections:** RC-083, RC-112.

**Primary-source checks:** LM-E11, LM-E12 (scopes and limits in §62).

### RC-483 — Derive bounded structural maps from datatype descriptions, not names

**Historical source:** LM-S1:L89–224 and L375; LM-S2:L505 class-generation ambitions.

**Historical claim or mechanism.** The historical discussion assumes generic structure and recursion notation make map/fusion laws available automatically.

**Grounded reconstruction and disposition.** RECOVER-CONSTRUCTION. For an admitted positive polynomial datatype description, synthesize its structural mapping and a derivation of the selected identity/composition laws. Keep handwritten maps as separately justified alternatives. Imported datatype parameters must be distinguished from indices and computational fields first. This extends the Draft8 constructive-functor recovery rather than installing a global functor axiom.

**Proposed discriminating experiment.** Derive map for Option and finite List structure and compare against the defined action. A candidate that reverses a list or drops an element must fail the selected identity law. Effectful or failing callbacks require the separate executable account.

**Earlier ledger connections:** RC-206, RC-394, RC-454.

**External-check status:** Source-based reconstruction or direct reference reasoning; not presented as an independently verified external result.

### RC-484 — Imported mathematics reaches MM through a separate executable resource contract

**Historical source:** LM-S1:L278/L566; LM-S2:L505; LM-S3:L568–768; LM-S4:L49–57.

**Historical claim or mechanism.** A preserved mathematical function or law is treated as if it already determines allocation, duplicability, callback invocation and cleanup for every Loom realization.

**Grounded reconstruction and disposition.** RECOVER-INTERFACE. A useful imported witness package binds mathematical meaning and exact selected operations; its executable realization additionally states input modes, capture usage, output ownership/borrow roots, possible failures and cleanup. Mathematical equality can ignore proof payloads while the program must preserve operational observations. A repeated mathematical variable is not automatically permission to duplicate an effectful evaluation or a linear resource.

**Proposed discriminating experiment.** Use the same mathematical collection function with a borrowed input, an owned result and an explicit callback protocol. Reject a realization that returns a reference into a destroyed region, duplicates an affine capture or changes ordered checked failure.

**Earlier ledger connections:** RC-139, RC-394, RC-449.

**Primary-source checks:** LM-E06, LM-E14, LM-E16 (scopes and limits in §62).

### RC-485 — Semantic ownership is invariant under physical allocation strategy

**Historical source:** LM-S3:L664–751: LifetimeVerifier changes moves to RcInc when AllocationStrategy::RC; LM-S4:L49–57.

**Historical claim or mechanism.** The storage plan decides whether a let-binding or call consumes a value. That makes source semantics depend on whether a compiler happened to choose RC.

**Grounded reconstruction and disposition.** RECOVER-PRINCIPLE. Establish permitted use, transfer, borrowing, duplication and discharge before choosing stack/region/heap/RC realization. Physical sharing does not grant semantic duplication. A closure retaining a linear resource can use reference-counted backing internally without exposing multiple independently usable owners. Different approved storage realizations must implement the same selected source contract.

**Proposed discriminating experiment.** The same source move has identical semantic consumption under unique heap and RC-backed implementations. Attempting to clone a nonduplicable closure rejects under both, even when incrementing a hardware counter would be easy.

**Earlier ledger connections:** RC-139, RC-449.

**Primary-source checks:** LM-E16, LM-E17 (scopes and limits in §62).

### RC-486 — Retains follow ownership-token creation, not every let or argument

**Historical source:** LM-S3:L700–727 and L739–750.

**Historical claim or mechanism.** Every let alias and function argument causes rc_inc, and the increment may be inserted after publishing the new reference. Movement and borrowing are treated as copies.

**Grounded reconstruction and disposition.** RECOVER-CONSTRUCTION. Classify the selected operation as ownership transfer, borrow or permitted owner duplication. A transfer usually preserves physical count; a scoped borrow need not increment; a second owning handle requires the chosen retain operation before that new ownership escapes or can be consumed. State exact call-entry and failure behavior. Optimizations may elide physical updates only under their justified lifecycle relation.

**Proposed discriminating experiment.** Test move, borrow, authorized duplicate and rejected duplicate separately, with object-specific events. The positive one-allocation/one-increment/two-decrements trace is useful but not a universal expected trace for passing a closure.

**Earlier ledger connections:** RC-139, RC-449.

**Primary-source checks:** LM-E14, LM-E16, LM-E17 (scopes and limits in §62).

### RC-487 — An escaping closure needs surviving storage, not inherently reference counting

**Historical source:** LM-S3:L690–716; LM-S4:L53–55.

**Historical claim or mechanism.** The proposal hard-wires every escaping capturing closure to RC and every nonescaping capturing closure to an arena.

**Grounded reconstruction and disposition.** RECOVER-CONSTRUCTION. Treat escape/lifetime, ownership multiplicity and storage strategy as different analyses. A uniquely owned escaping closure can move a heap allocation; a nonescaping closure may use stack, caller-owned or region storage under the appropriate lifetime proof. RC is a useful selected shared-ownership implementation, not the definition of escape. Closures retain semantic capture and call guarantees independent of layout.

**Proposed discriminating experiment.** Return a uniquely owned capturing closure and consume it once without an artificial duplicate. Separately duplicate an admitted shared closure. A captured borrowed root that dies before the returned closure is used must reject or be promoted through an authorized construction.

**Earlier ledger connections:** RC-139.

**Primary-source checks:** LM-E16, LM-E17 (scopes and limits in §62).

### RC-488 — Region reset and semantic finalization are separate operations

**Historical source:** LM-S4:L19–35; LM-S3:L590–598.

**Historical claim or mechanism.** Arena/stack Drop is a no-op, and freeing the region is said to be O(1) regardless of object contents.

**Grounded reconstruction and disposition.** RECOVER-CONSTRUCTION. Bulk storage reclamation can be cheap while contained resources still require destruction. Distinguish trivial payload reclamation from finalizers releasing heap children, shared handles or external resources. A selected region contract must state finalization order, transfer/adoption, failure and cancellation treatment. Stack storage likewise does not eliminate a nested resource obligation.

**Proposed discriminating experiment.** Reset an arena containing a file-like resource and a heap-owned child: raw storage reset alone fails the resource trace. Finalize exactly the remaining obligations, then reclaim storage; transferred values must not be finalized twice.

**Earlier ledger connections:** RC-139, RC-449.

**Primary-source checks:** LM-E18, LM-E19 (scopes and limits in §62).

### RC-489 — Region safety follows transitive roots and actual completion boundaries

**Historical source:** LM-S4:L24–35; LM-S3:L575–580 and L611–623.

**Historical claim or mechanism.** Function/task scope and graph independence are treated as enough to prove no reference escapes and no synchronization is needed.

**Grounded reconstruction and disposition.** RECOVER-INTERFACE. Track region-backed roots through nested closures, container fields, returned borrows, asynchronous work and FFI. Task termination/cancellation is not necessarily the last access; joins, callbacks and external retention matter. A region can be passed explicitly or adopted by a longer-lived owner under a checked transfer. The analysis may conservatively reject when evidence is unavailable without declaring the mathematical computation invalid.

**Proposed discriminating experiment.** Return a nested container with an arena-backed inner borrow; catch the transitive escape. Contrast a safe caller-owned region and an explicitly joined child task with an unjoined callback retaining the pointer.

**Earlier ledger connections:** RC-139, RC-449.

**Primary-source checks:** LM-E14, LM-E18 (scopes and limits in §62).

### RC-490 — Allocation descriptors bind size, alignment, allocator and finalizer

**Historical source:** LM-S3:L568–658 and L700–748; LM-S4:L55.

**Historical claim or mechanism.** A fixed sixteen-byte refcount-and-size header is treated as a complete deallocation protocol, and every field is assumed i64/aligned to eight bytes.

**Grounded reconstruction and disposition.** RECOVER-INTERFACE. A runtime representation must recover the exact allocator contract, allocation extent/alignment and payload destruction behavior, whether from a descriptor, static specialization or a versioned header. Compute header padding and size arithmetic before allocation. A size field alone does not describe managed child ownership. Omit redundant metadata only under the selected representation; no universal constructor layout is inferred.

**Proposed discriminating experiment.** Use a payload aligned to 32 bytes after a 16-byte header, a nested managed child, and a size-overflow request. Require valid payload offset, matching deallocation and no publication on failed allocation/initialization.

**Earlier ledger connections:** RC-139.

**Primary-source checks:** LM-E17, LM-E20 (scopes and limits in §62).

### RC-491 — Reference counts and recursive destruction need explicit failure and depth bounds

**Historical source:** LM-S3:L594–598 and L700–750; LM-S4:L13–15.

**Historical claim or mechanism.** The runtime is expected to recursively drop arbitrary structures “smartly,” while count overflow, destructor depth and worklist allocation remain unspecified.

**Grounded reconstruction and disposition.** RECOVER-INTERFACE. Preserve the existing distinction between stack-safe linear-tail destruction and separately selected branching/cyclic support. Reference-count arithmetic needs a no-premature-free overflow policy. A fallible worklist cannot silently enter a no-fail destruction contract. Destruction latency/work and memory safety are distinct observables; do not promise constant-time cleanup because the decrement itself is small.

**Proposed discriminating experiment.** Drop a deep linear-tail list without native-stack growth under its selected implementation. Exercise count saturation/overflow according to the chosen policy. A branching destructor requiring allocation must meet its own failure contract or remain unsupported.

**Earlier ledger connections:** RC-139, RC-449.

**Primary-source checks:** LM-E16, LM-E17, LM-E21 (scopes and limits in §62).

### RC-492 — Recover uniqueness-guided reuse as a checked MM optimization

**Historical source:** LM-S4:L49–57; LM-S1:L89–224; external Lean/Perceus research.

**Historical claim or mechanism.** Compile-time ownership and RC are framed as competing purity choices; in-place reuse is largely omitted.

**Grounded reconstruction and disposition.** RECOVER-HYPOTHESIS / EXPERIMENT. Combine statically established ownership/borrowing with runtime uniqueness guards where the language admits them. The guard selects an implementation of the same pure result: reuse unshared storage, copy when an observable alias exists. Lean and Perceus provide concrete precedents; Loom still needs its own failure, resource and observation correspondence. A guard is not a proof that arbitrary mutation is safe.

**Proposed discriminating experiment.** Run a collection transformation with unique input and with a retained alias. Both return the selected mathematical result, and the alias keeps its original value. Compare allocations and whole-run work only after semantic controls pass.

**Earlier ledger connections:** RC-139, RC-394.

**Primary-source checks:** LM-E16, LM-E21, LM-E22 (scopes and limits in §62).

### RC-493 — Thread reachability and cycle formation are explicit capability boundaries

**Historical source:** LM-S4:L9–17, L34–35 and L55; LM-S3:L756–768.

**Historical claim or mechanism.** All RC operations are called atomic; immutability is said to mostly remove cycles; thread-local arenas supposedly eliminate contention automatically.

**Grounded reconstruction and disposition.** RECOVER-INTERFACE. Distinguish local shared ownership from cross-thread ownership and bind the relevant synchronization/Send-style obligations. Distinguish recursive datatype syntax from cyclic allocated objects. The verified Lean fragment has a specific no-cycle property; Loom must establish its own construction/FFI/effects restrictions before borrowing that conclusion. Weak references or collection are selected lifecycle capabilities, not a patch applied by the word immutable.

**Proposed discriminating experiment.** A shared acyclic DAG reclaims correctly. A cycle introduced through an admitted mutable/foreign route is rejected or handled by its selected capability, not silently accepted as leak-free. A local RC handle cannot cross threads without the required contract.

**Earlier ledger connections:** RC-139.

**Primary-source checks:** LM-E16, LM-E17 (scopes and limits in §62).

### RC-494 — Memory safety, eventual discharge, bounded retention and latency are different claims

**Historical source:** LM-S4:L3–17, L37–57; LM-S3:L684–692.

**Historical claim or mechanism.** Affine/linear typing and static verification are claimed to imply leak-freedom, zero overhead and optimal memory management for arbitrary execution.

**Grounded reconstruction and disposition.** RECOVER-PRINCIPLE. State separately safety of permitted accesses, obligations on completed exits, liveness assumptions for eventual cleanup, retention bounds and timing/resource policies. Linear use constraints alone do not prove termination or eventual destruction. Tracing GC is not categorically incompatible with correctness or real-time analysis; nor does RC guarantee short pauses. Choose the guarantee needed by the selected runtime profile.

**Proposed discriminating experiment.** Contrast a safe but nonterminating computation retaining a resource with a completed computation that must discharge it. An interrupted observation is neither a successful cleanup proof nor proof of divergence. Keep resource-retention measurements separate from use-after-free tests.

**Earlier ledger connections:** RC-139, RC-449.

**Primary-source checks:** LM-E19, LM-E23 (scopes and limits in §62).

### RC-495 — Failure-aware construction publishes only a fully initialized owned value

**Historical source:** LM-S3:L568–658 and L700–750; LM-S4:L47–57.

**Historical claim or mechanism.** Direct stores and last-use Drop nodes are described as sufficient MM implementation without a complete failed-allocation or partial-initialization account.

**Grounded reconstruction and disposition.** RECOVER-CONSTRUCTION. Track the initialized owning-field prefix and its exact cleanup obligations until publication transfers the complete value. On failure, release only acquired obligations; borrowed fields are not owned drops, and moved children must not be dropped again by the caller. Deallocation of the parent storage is separate. Use existing Loom path-state and physical-discharge boundaries rather than a new generic runtime object.

**Proposed discriminating experiment.** Inject failure before allocation, after the first owning child and before final publication. Compare per-object cleanup and returned status; no incomplete constructor or restored duplicate owner escapes. The successful path must also exercise the real consumer.

**Earlier ledger connections:** RC-139, RC-449.

**Primary-source checks:** LM-E14, LM-E20 (scopes and limits in §62).

### RC-496 — Allocation planning optimizes only inside a declared admissible candidate set

**Historical source:** LM-S4:L35, L51–57; LM-S3:L648–650.

**Historical claim or mechanism.** The compiler is claimed to select the globally optimal strategy for every allocation, while performance benefits are described as self-evident.

**Grounded reconstruction and disposition.** RECOVER-EXPERIMENT. First rule out strategies that violate lifetime, ownership, failure or target constraints. Rank the remaining explicit candidates under a stated workload/cost model. Last-use/lifetime interference can guide placement, but general storage packing is not automatically a matroid-greedy problem. A conservative plan or a measured local improvement is valuable without a global optimality claim.

**Proposed discriminating experiment.** Compare unique heap, region and RC realizations of one admitted workload. Record payload volume, retained dead memory, peak live storage, updates, finalization and elapsed time separately. A cheaper but dangling-borrow plan is never a candidate.

**Earlier ledger connections:** RC-139.

**Primary-source checks:** LM-E18, LM-E21, LM-E22 (scopes and limits in §62).

### RC-497 — A Lean foreign implementation is an explicit alternative, not semantic fallback

**Historical source:** LM-S1:L278 fallback-to-Lean idea; LM-S3:L568–650; external Lean FFI account.

**Historical claim or mechanism.** Calling Lean is suggested as a generic escape hatch for dependent types without an ownership/initialization contract, potentially turning offline import into a live dependency.

**Grounded reconstruction and disposition.** RECOVER-INTERFACE. A separately selected foreign implementation can retain Lean runtime objects and their own ABI rather than copying their heap representation into Loom. Bind module initialization, owned/borrowed arguments, result ownership, native symbols, threading and failure behavior. This is distinct from offline mathematical ingestion and does not satisfy native Loom translation by itself. Do not silently switch to it when a native bridge fails.

**Proposed discriminating experiment.** Contrast offline theorem use requiring no Lean runtime with an explicitly linked executable implementation. Test consumed/borrowed argument behavior, initialization failure and unsupported cross-thread use. A same-typed logical function without ABI evidence is insufficient.

**Earlier ledger connections:** RC-139, RC-203.

**Primary-source checks:** LM-E14 (scopes and limits in §62).

### RC-498 — A type-family recursion interface repairs the Rust sketch without abandoning generic folds

**Historical source:** LM-S1:L89–224 and L230: Recursive/Functor/cata proposal.

**Historical claim or mechanism.** The supplied finite Fix nesting is mistaken for the only possible recursive encoding. The proposed associated Mapped type does not establish equality with Base<A>, and ordinary cata is unnecessarily constrained by Clone.

**Grounded reconstruction and disposition.** RECOVER-CONSTRUCTION. A family interface can expose Layer<A> and a map operation whose signature returns Layer<B> of the same family. Concrete recursive carriers supply project/embed operations. A consuming cata needs no universal Clone; para can borrow the original substructure or require explicitly permitted duplication. Finite data, general recursion and productive observations remain different contracts. §59.6 gives an uncompiled Rust sketch, not recovered working code.

**Proposed discriminating experiment.** Compile the selected family sketch in an isolated future task; use a payload that is not Clone. Exercise List and Tree, inspect traversal order and stack use, and separately test failure-preserving fusion. No source-language higher-kinded capability follows from a Rust GAT.

**Earlier ledger connections:** RC-206, RC-394.

**Primary-source checks:** LM-E24 (scopes and limits in §62).

### RC-499 — Unknown constructor parameters are metavariables, not Bottom values

**Historical source:** LM-S3:L73–116 and L336–407.

**Historical claim or mechanism.** Nil is assigned List<Bottom> and the algorithm relies on a fixed bottom-up then top-down traversal to complete all type information.

**Grounded reconstruction and disposition.** RECOVER-CONSTRUCTION. Infer fresh scoped unknowns and solve constraints generated from full constructor signatures, expected results and sibling uses. Distinguish unification variables from a semantic empty ValueSpace or never-returning computation. A solved substitution precedes semantic specialization; context-sensitive dependency work may require a worklist or rejection rather than a magic fixed pass count. This is inference, not target layout selection.

**Proposed discriminating experiment.** Cons(1,Nil) constrains its tail to List<Int>; independent empty lists can acquire different instantiated types when source polymorphism permits it. A genuinely underconstrained source use remains unresolved rather than receiving a Bottom layout.

**Earlier ledger connections:** RC-372, RC-454.

**External-check status:** Source-based reconstruction or direct reference reasoning; not presented as an independently verified external result.

### RC-500 — Specialization keys and publication cover full semantic context

**Historical source:** LM-S3:L411–556.

**Historical claim or mechanism.** The switch to graph cloning correctly avoids one in-place conflict, but a cache keyed only by NodeId/expected result and populated after recursion omits substitution/model context and recursive reservations.

**Grounded reconstruction and disposition.** RECOVER-CONSTRUCTION. Bind the originating definition plus exact concrete substitutions, selected models/operations and applicable semantic context. Separate immutable generic templates from occurrence uses. Reserve recursive specializations transactionally with no placeholder escape; publication covers all dependent structures, not only a root-pointer swap. Some monomorphic nodes can be reused, while differing substitutions or meanings require distinct results.

**Proposed discriminating experiment.** Two specializations with the same result type but different selected operations remain distinct. Re-enter the same recursive key using its reserved identity, reject unsupported expanding specialization, and fail a child before commit without leaving a consumable partial graph.

**Earlier ledger connections:** RC-203, RC-372.

**External-check status:** Source-based reconstruction or direct reference reasoning; not presented as an independently verified external result.

### RC-501 — Shared native lowering keeps AOT target-aware and JIT code lifetime explicit

**Historical source:** LM-S1:L7–85, L230–271; LM-S2:L148–505.

**Historical claim or mechanism.** The linker fix defaults to gcc based on host OS; backend success is sometimes equated with object emission or a raw JIT function pointer. Later shared codegen is a useful genuine simplification.

**Grounded reconstruction and disposition.** RECOVER-INTERFACE. Reuse the already selected validated LIR/native contracts for JIT and AOT rather than resurrect direct legacy PCG lowering. Choose linker/runtime against the target triple and object/ABI requirements, not an ambiguous executable name or host platform. Keep executable-code ownership alive while JIT entry points are usable. A Linux/WSL run is not Windows linking evidence.

**Proposed discriminating experiment.** Detect coreutils link as the wrong tool, reject an incompatible runtime/object combination, and execute a supported linked artifact. Verify JIT entry points cannot outlive their owning compiled module. Compiler-binary delivery remains distinct from standalone Loom emission.

**Earlier ledger connections:** RC-083, RC-112.

**Primary-source checks:** LM-E25, LM-E26 (scopes and limits in §62).

### RC-502 — Small real verticals recover the integration strategy without permissive fallbacks

**Historical source:** LM-S2:L148–287 and L379–500; LM-S3:L179–191, L498–502 and L752–768.

**Historical claim or mechanism.** Tests are sometimes silenced by wildcard success, name-based fallback, “infrastructure compiles,” or by deferring every integration until an entire backend is complete.

**Grounded reconstruction and disposition.** RECOVER-PRINCIPLE. Build the smallest selected producer-to-real-consumer path and its boundary-specific negative. Preserve test-only construction separately from normal admission. Unknown semantic variants and missing bound identities fail closed instead of re-resolving names or returning Ok. A prior implementation report remains evidence of historical work, but a compiling RC scaffold is not an executed shared-ownership vertical.

**Proposed discriminating experiment.** A real source capturing closure must produce its expected value and discharge its actual owned resources on normal and selected failure paths. A missing binding or generic constructor cannot take the old tuple/name fallback. No new feature is added merely to improve a test count.

**Earlier ledger connections:** RC-083, RC-139, RC-449.

**External-check status:** Source-based reconstruction or direct reference reasoning; not presented as an independently verified external result.



## 58. Reconstruct the Lean importer around preserved meaning

### 58.1 What changed externally—and what did not

The official exporter inspected on 2026-09-12 documents a separate `lean4export` executable, invoked in the selected Lake environment. Its observed format is **NDJSON 3.1.0**; the observed `lean-toolchain` names **Lean 4.34.0-rc2**. These are web observations, not a new Loom toolchain selection. The current wire description includes level arguments on constants, receiver-bearing projections, separate declaration kinds and grouped inductive metadata. [LM-E01–LM-E03, LM-E27]

A recovered `2.0.0` parser should therefore be assessed against the exact historical format it claims to consume. It should not be declared universally wrong merely because a newer format exists. Conversely, renaming its fixtures or recognizing a version header is not an adapter to the new format. The future importer must select and bind compatible producers/decoders, with explicit unsupported outcomes.

“Lossless” also needs a selected subject. The inspected exporter normally removes expression metadata; its implementation normalizes a nondependency annotation when doing so. An archive can preserve that export exactly without preserving all elaborator annotations, tactic scripts or original source formatting. A kernel-semantic preservation claim and an exact-source preservation claim are different. [LM-E01, LM-E03]

The binary/exporter revision was not recovered as an immutable Git commit in this run. Moving web sources are dated reference evidence only. The next actual export experiment must pin the producer, Lean/mathlib commits, options and resulting bytes rather than treating this web observation as a reproducible toolchain receipt.

### 58.2 Three useful products, without a mandatory three-IR redesign

The following separation describes responsibilities that may reuse existing representations.

**The faithful import product** records the exact mathematical input: names, universes, binders, expressions, declarations, dependency groups and source/checker context. It can be useful for navigation, explicit theorem selection and unsupported-fragment inspection. It does not have to be a Loom runtime value.

**The selected Loom interpretation** explains what a consumer may infer from that subject: which Lean carrier denotes which Loom ValueSpace or theory Sort, which operation term is selected, how propositions/domains are translated, and which assumptions the consumer admits. A rich Lean declaration can have several possible projections, or none yet. “Unsupported by this projection” must not destroy the preserved declaration.

**The executable realization** states how a selected operation actually runs through Loom’s admitted compiler/runtime path: argument use, effect/failure behavior, output ownership, borrowing, cleanup and target/ABI. A mathematical witness does not supply this automatically. A linked Lean implementation is another explicitly selected realization, not an invisible fallback.

The stages yield genuinely useful intermediate results. A user can inspect a preserved theorem before a native translation exists. A static law can be used by two library clients without each client author regenerating its proof. A computational function can be compiled only after the appropriate operational bridge exists. None makes global mathematics ingestion a prerequisite for the scalar Foundation path.

A blanket sequential status such as `IMPORTED → VERIFIED → EXECUTABLE` is too coarse: interpretation choice, admissible assumptions and runtime capability can vary independently. Use the existing authority distinctions and exact subjects rather than inventing a new universal status solver.

### 58.3 Specific losses in the supplied later parser

The following are findings about the **embedded historical source**, not the live compiler. They are recorded so recovery does not reintroduce them.

| Embedded implementation | Information at risk | Regrounded requirement |
|---|---|---|
| `Expr::Const(usize)` and `parse_expr_const` | Universe instantiation attached to each constant use | Retain full applied meaning before any justified erasure |
| `Sort(u) → Type<u>` | Prop/Sort/Type level distinction | Preserve the source universe expression and selected interpretation |
| `LoomType::Proj { … }` emitter | Receiver expression | Project from the exact selected model/value, not a field label alone |
| `LoomType::Arrow` emitter | Dependent binder/codomain connection | Retain Pi binding; ordinary arrows are a validated restriction |
| `extract_fields_from_arrow*` | Parameters, indices and proof/data relevance | Classify the full constructor telescope before layout |
| `InstanceDirectory` single-value map | Multiple models and deterministic selection | Preserve candidates; bind a separately selected witness |
| `is_instance` spelling/type heuristic | Registration, priority and local/scoped eligibility | Sidecar when search reproduction is needed; otherwise explicit elaborated witness |
| Empty `implementations` in generated impl | Executable member map | Establish every relied-upon member’s receiver-bound term and type |
| `generate_phantom_laws` | Proof of dependent invariant | Derive from constructors/operations, never from names like Vec or Fin |
| Missing-reference placeholders / skipped constructors | Dependency completeness | Quarantine the affected projection; no fabricated usable declaration |

The recoverable achievement is the switch from brittle whitespace parsing to structural records. The next improvement is not another “smarter string parser.” It is keeping the recovered structure until its meaning has been deliberately interpreted.

### 58.4 Kernel declarations and elaboration metadata answer different questions

An already elaborated application has supplied its implicit instance arguments. Preserving that application is often substantially smaller and safer than reimplementing Lean’s entire search policy in Loom. The alternative remains useful when the task is explicitly to reproduce source-level instance lookup: export the relevant registration/scope information, then give the importer a selected search-compatibility contract. [LM-E08–LM-E09]

This rehabilitates two old ideas without conflating them. The **instance directory** becomes a useful query index over witnesses; the **semantic navigator** becomes a discovery interface that can propose structurally suitable mathematics. Neither is the source-binding authority. A selected model or operator must remain bound after discovery.

A definition inhabiting a class is a valid candidate for explicit mathematical use if the appropriate conditions are established. It need not be registered for implicit search. A registered instance can be parameterized, nested or locally supplied; its member can remain a lambda after bounded reduction. Naming conventions alone cannot decide any of these facts.

The import package can keep kernel terms and source-search metadata separately pinned. That avoids making optional reconstruction of `open`, scoped registration or source notation prerequisites for every explicit theorem import.

### 58.5 Proof checking and translation checking are two independent obligations

Suppose a source proof establishes `Γ ⊢ p : P` in a selected Lean environment. That does not establish the proposition represented by an arbitrary emitted `law{...}`. A translation must also connect `P` with the target proposition under its exact carrier, operation and assumption mapping.

For a selected fragment, the intended obligation has the form:

\[
\text{LeanValid}_{E,A}(p:P)\quad\land\quad
\text{Interprets}_{J}(P,\varphi)\quad\land\quad
\text{Admitted}_{L}(E,A,J)
\quad\Longrightarrow\quad L\models\varphi.
\]

This is a proposed specification shape, **not an implemented proof rule**. `Interprets` needs a real argument for the supported grammar; an asserted JSON field or matching pretty string is not enough. The target logic need not be all of Lean. It may be a bounded first-order/partial-theory projection, a selected dependent interpretation, or a retained external-evidence account with its own trust boundary.

The owner’s historical request for formal diff tools was therefore directionally important. The practical early deliverable is a small semantic correspondence checker with independently specified positive and negative cases—not a universal theorem-equivalence oracle, and not a confidence percentage inferred from goldens.

Current Lean validation guidance explicitly distinguishes a valid proof from the meaning of its statement, and describes stronger checking against a separately supplied trusted challenge. This is relevant precedent for preserving intended statements and isolating unreviewed proof-production code. It does not validate a subsequent Lean-to-Loom interpretation. [LM-E11–LM-E12]

### 58.6 Keep trust assumptions exact and version-sensitive

Preserve the axioms and imported definitions on which a theorem actually relies. A custom axiom may be a legitimate explicitly selected assumption; `sorryAx` cannot silently be treated as a completed proof. Do not mark every theorem using classical reasoning invalid merely because Loom has a different default evidence envelope. Either supply an admitted interpretation/assumption policy or retain the theorem outside that executable claim. [LM-E07, LM-E11]

Likewise, declarations used only during proof production and native execution are not automatically the same trust surface. Current and historical native-evaluation checking mechanisms are version-sensitive. The record should name the actual kernel/checker and exported proof subject rather than classify every future `native_decide` by an old diagnostic rule. This increment does not select or run such a method.

The robust positive direction is **small consumer-facing evidence with explicit support**, not requiring every ordinary caller to own an entire proof graph. Large proofs can be archived, while a checked law/use interface is reused under its exact admitted policy.

## 59. Positive constructions worth developing

### 59.1 Two models on one carrier expose the projection issue

Let the carrier be `{false,true}`. There are two familiar monoids:

\[
M_\land=(\{0,1\},\land,1),\qquad
M_\lor=(\{0,1\},\lor,0).
\]

These are finite mathematical models, not generated Mathlib declarations. Both satisfy their monoid laws, but their unit projections differ. A translation that preserves only `Monoid.unit` or `(Monoid, field 0)` has lost the information required to answer which unit was selected.

The repair is not to prohibit multiple models. It is to preserve the receiver:

```text
project(unit, M_and) = true
project(unit, M_or)  = false
```

This also shows why `(class,carrier) → one implementation` is an inadequate semantic directory. Candidate discovery can return both; an explicit use can select either. The importer should extract a field by projecting from that witness, with its substitutions and inherited origins, rather than zipping a list of names with a list of constructor arguments.

For a nonconstant method, the projection may reduce to a lambda. Retaining that lambda is more faithful than forcing a made-up global operation name. The future executable path then determines how to materialize the callable and its captures.

### 59.2 A valid source proof can accompany an invalid translation

The source equation `true ∧ x = x` holds for every Boolean `x`. If a lossy emitter or later re-resolution substitutes disjunction, `true ∨ x = x` fails at `x=false`.

A proof of the source equation remains valid. A parser can accept both formulas. A printer roundtrip can be perfect. The target claim is nevertheless wrong.

The bundled control tests this distinction directly. It is a finite semantic discriminator, not a substitute for a general translation soundness proof. It explains why the selected operation belongs to the theorem’s interpreted subject and why later model discovery cannot silently change it.

### 59.3 Dependent collections as checked representation relations

For a selected finite-sequence interface, define

\[
\rho_A(n,xs)\iff xs\in\operatorname{Seq}(A)\land |xs|=n.
\]

Then the intended operations have small constructive obligations:

\[
\rho_A(0,[]) ;\qquad
\rho_A(n,xs)\Rightarrow\rho_A(n+1,a::xs);
\]
\[
\rho_A(n,xs)\land\rho_A(m,ys)
\Rightarrow\rho_A(n+m,xs{+}{+}ys).
\]

A pure total map preserves `n`. These claims can be derived from the chosen sequence model and then connected to a runtime representation. They do not follow from calling the type `Vec`.

For `Fin n`, use a selected integer/natural carrier with the invariant `0 ≤ i < n`, not an arbitrary integer plus a decorative phantom parameter. The behavior at `n=0`, arithmetic overflow, constructor checks and evidence erasure must remain explicit.

Existentially hiding an index means retaining a value from some indexed fiber, not replacing all fibers with one unconstrained carrier. A tagged family can require different payload representations in different fibers. A general dependent pair therefore needs its own interpretation; the simple sequence relation is a useful bounded case, not a universal compiler trick.

This is a viable middle route between losing all dependent information and requiring a full dependent Loom surface immediately. It can produce ordinary checked library interfaces. Its admission still belongs to the selected theory/domain and executable profiles.

### 59.4 Quotient interfaces can preserve useful observations

For an equivalence relation `~` on `A`, an operation `f:A→B` gives a well-defined observation of an equivalence class when

\[
x\sim y\Rightarrow f(x)=f(y).
\]

If a selected canonicalization `q:A→C` satisfies `q(x)=q(y)` exactly when `x~y` and covers the intended class representation, it can provide an executable quotient model. Some useful cases have this property; it must not be assumed for every mathematical quotient. The official Lean quotient interface similarly requires compatibility for elimination. [LM-E13]

The finite parity control accepts parity as an observation and rejects a representative-sensitive threshold test. A larger import can retain quotient mathematics and expose a handful of justified operations without implementing arbitrary canonicalization, arbitrary representative inspection or automatic equality for every quotient.

### 59.5 Sharing proof syntax is not sharing semantic authority or runtime ownership

Consider the expression family `T₀=leaf`, `Tₙ₊₁=pair(Tₙ,Tₙ)`. A shared DAG needs `n+1` nodes, while its unfolded tree has `2^(n+1)-1` occurrences. At `n=20`, the control reports 21 stored nodes and 2,097,151 unfolded occurrences.

This is a concrete reason to retain an indexed expression graph rather than repeatedly expand it into owned trees during import. It is not a proof that all later semantic work becomes linear: a consumer may genuinely care about occurrences, and a context-sensitive operation may need separate contexts for the same node.

Three kinds of sharing must stay separate:

```text
Share an immutable syntax node.
Reuse a checked mathematical claim under its exact support.
Share a runtime object under its ownership protocol.
```

The same broad word “sharing” does not discharge the obligations of the other two. For importer MM, immutable tables with lifetimed views and bounded working caches are a promising first design; there is no need to redesign Loom’s whole runtime to stop proof-DAG expansion.

### 59.6 Recover the generic recursion interface, not the erroneous Rust signature

The historical `Recursive::Base<R>: Functor<R>` requirement does not say that `<Base<T> as Functor<T>>::Mapped<A>` equals `Base<A>`. That missing relationship is why the generic `cata` sketch cannot be accepted merely because each concrete example has the desired shape.

A family-oriented sketch expresses the intended equality directly:

```rust
// Illustrative, not compiled in this recovery task.
trait Family {
    type Layer<A>;
    fn map<A, B>(
        layer: Self::Layer<A>,
        f: &mut impl FnMut(A) -> B,
    ) -> Self::Layer<B>;
}

trait Recursive: Sized {
    type F: Family;
    fn project(self) -> <Self::F as Family>::Layer<Self>;
}

fn cata<T: Recursive, A>(
    value: T,
    algebra: &mut impl FnMut(<T::F as Family>::Layer<A>) -> A,
) -> A {
    let layer = value.project();
    let folded = <T::F as Family>::map(
        layer,
        &mut |child| cata(child, algebra),
    );
    algebra(folded)
}
```

Generic associated types are an existing Rust feature; the example is a proposed encoding, not an executed Rust result. [LM-E24] The family’s lawfulness and child traversal order require their own contract. `FnMut` permits state, so the mathematical functor laws cannot be inferred from the host signature alone. A consuming fold does not require every payload to implement Clone. A paramorphism that exposes the original child needs a borrowing or permitted-duplication account.

The recursive host implementation also does not promise stack safety. A bounded-depth recursive implementation, an explicit stack or a specialized tail traversal are separate implementation choices. No universal `Fix` law identifies finite induction, arbitrary recursive programs and productive observation.

### 59.7 Total mathematical arithmetic and checked executable outcomes differ

Let `M=2^63−1`. Over mathematical integers:

\[
(M+1)+(-1)=M+(1+(-1))=M.
\]

With left-to-right checked i64 addition, the left grouping fails at `M+1`, while the right grouping returns `M`. The exact control models these distinct outcomes.

Thus a Lean integer associativity proof cannot make checked i64 addition an unrestricted total monoid operation. Positive routes include exact integers, a domain-restricted operation with established intermediate bounds, or an outcome-aware correspondence that preserves the permitted failures. This is precisely where imported mathematics, operation domains and the MM/effect boundary meet: a mathematical equation alone does not license changed failure prefixes or cleanup.

## 60. What these sources should change in MM design

### 60.1 Preserve the hybrid idea; replace its decision rule

The hybrid proposal—semantic ownership, useful regions and explicit shared ownership—is worth retaining. The incorrect rule is that choosing one of those storage mechanisms decides the source’s permitted uses.

The better order is:

```text
Selected meaning and source-use obligations
    → established capture/borrow/exit requirements
    → admitted physical realization
    → checked allocation, retain, release and cleanup behavior
```

The old “RC allocation makes ordinary let and pass nonconsuming” rule reverses that order. A unique ownership transfer does not become a semantic copy because its backing uses a reference counter. A shareable immutable mathematical value and a closure owning a nonduplicable external resource also need not have the same source-use capability.

This principle reinforces the existing Loom separation of semantic usage from target layout and physical discharge. It does not call for moving W1-UL’s responsibilities into CM or for importing the historical LifetimeVerifier wholesale.

### 60.2 A useful resource realization relation

A narrow MM proof obligation can relate semantic resource state `S` to physical heap/ownership state `H` through `ρ(S,H)`. For an admitted operation `o`, the intended simulation is:

\[
\rho(S,H)\land S\xrightarrow{o}S'
\Longrightarrow
\exists H'.\ H\xrightarrow{\operatorname{impl}(o)}H'\land\rho(S',H').
\]

This is only the successful-step skeleton. The real relation must include declared failures, ownership transfer points, relevant observations and the states allowed on interruption. It must not promise a successful allocation where the execution policy permits failure.

For a selected simple RC implementation, each live owning handle contributes one logical ownership token to the object’s count. A move transfers a token; a borrow refers through another live owner; an admitted clone creates a second token. A concrete implementation may optimize updates or use immortal/scalar cases, so this toy equation is not a mandatory representation of all runtime objects.

The payoff is concrete: the same semantic move can be implemented by a stack move, a unique heap handle or an RC-backed handle without changing the source-use law. The verifier checks the correspondence; the allocator does not invent the law.

### 60.3 Lean supplies a constructive MM precedent, not an imposed runtime

Lean’s documented runtime combines reference counting with borrow analysis and uniqueness-based reuse, including different handling for values reachable from multiple threads. Its verified fragment’s inability to create cyclic data is a stated restriction, not a consequence of merely printing “functional” in a language description. [LM-E16]

The *Counting Immutable Beans* paper develops borrow-based update reduction and reuse in eager functional compilation. *Perceus* gives a separately formalized reference-counting and reuse approach. These provide serious candidate mechanisms beneath the report’s “compile-time management” ambition. Neither supplies Loom’s proof obligations or a measured Loom speedup. [LM-E21–LM-E22]

The promising experiment is one admitted collection/closure operation with unique and shared inputs. The unique path may reuse storage; the shared path preserves observable aliases. Compare failure behavior, cleanup and actual costs. Do not replace a deterministic source guarantee with a heuristic prediction that the value is probably unique.

### 60.4 Two kinds of region work: finalization and storage reclamation

A task arena may contain only trivially reclaimable data, or it may contain resource-owning objects. Those cases differ. A bump allocator’s own documentation explicitly warns that its allocations do not automatically run contained destructors. [LM-E18]

For a selected resource-bearing region, define the remaining owned obligations at the reset boundary. Complete or transfer those obligations before reclaiming backing storage. If a value escapes, either its storage outlives the use or a checked promotion/adoption creates a valid successor owner. The rule must follow transitive interior roots, not only the outermost container.

The amount of storage-reset work, the number of finalizers, total retained dead bytes and destruction latency are distinct metrics. Some region resets are constant-time pointer changes; that does not prove O(1) cleanup of arbitrary resources or bound all backing-block deallocation costs.

### 60.5 Allocation and failure form one contract

The historical fixed header is only a possible layout sketch. A real implementation must account for payload alignment and overflow, the allocator’s deallocation requirements, and the means of finding a payload finalizer. The finalizer may be statically known, descriptor-selected or otherwise supplied by an admitted ABI; it need not reside in a universal header. [LM-E20]

For example, a 16-byte header followed by a 32-byte-aligned payload cannot simply return base+16. The miniature control computes a payload offset of 32. An allocator may impose additional padding or extent conventions, which must match deallocation.

Construction tracks what has actually been initialized and owned. A failure after acquiring the first child must release that child exactly once, not pretend the full object exists and not return ownership twice. A borrowed field must not be discharged as though it were owned. Publishing an initialized constructor is a separate commitment from allocating its raw storage.

Cascading destruction also needs its selected depth/work guarantee. A recursion-shaped datatype does not mandate separate heap allocation at every recursive field, and it does not by itself provide a stack-safe destructor. Retain Loom’s per-profile linear-tail versus branching/cyclic distinctions.

### 60.6 The Lean-to-Loom execution boundary needs more than a function type

The current Lean FFI documents owned and borrowed arguments, initialization and runtime lifetime requirements. Borrow annotations affect the compiled ABI/runtime behavior without changing the logical type. That makes the FFI a particularly clear counterexample to the claim that importing a theorem-level signature automatically imports its physical use protocol. [LM-E14]

For native Loom code, mathematical imports must be paired with Loom’s admitted executable realization. For an explicit foreign implementation, retain the foreign runtime and bind its ownership protocol rather than guessing object layout. These are alternative realization paths, not interchangeable evidence claims.

A small library witness package can therefore contain references to both a mathematical interpretation and its executable contract. This is a documentation/interface pattern, not a new mandatory artifact schema. It should fit the existing model/realization/authorization distinctions.

### 60.7 Correct the report without turning it into an anti-ownership argument

The report overstates zero cost, global optimality and leak guarantees. Reject those claims, not the useful design ambition.

Rust’s safe `mem::forget` documents that memory safety does not guarantee destructor execution. Real-time tracing work such as Metronome demonstrates that tracing is not categorically incompatible with bounded-latency analysis. These observations prevent a false universal dichotomy; they do not select a tracing collector for Loom. [LM-E19, LM-E23]

“Provably correct MM” is meaningful when it names a model, guarantees and trust boundary: which accesses are safe, which completed exits discharge obligations, which executions are live, which resource failures are permitted and which retention/latency bounds have actually been established. There is no need to weaken those goals merely because the historical essay bundled them into one unsupported promise.

## 61. What to capture now and what to experiment with later

### 61.1 First Lean recovery experiment: a small authentic semantic import

A separately authorized experiment should select a pinned Lean/exporter/mathlib combination and produce one small authentic dependency closure. A good discriminating scope is an explicitly selected algebraic witness, its operation and one law, plus a second valid witness on the same carrier. Use the already selected supported theory fragment rather than assuming every class or arbitrary integer model is admitted.

The experiment should demonstrate preservation of universe applications, bindings and receiver projections, then an independently specified semantic projection. Include the two-model mutation, missing dependency and wrong-operator controls. It should emit a readable view and a source-linked diagnostic for an unsupported case. Do not optimize corpus throughput before this relationship is established.

This is stronger than another parser smoke test and smaller than a complete Mathlib importer. It also answers the user’s original desire for semantic diff early.

### 61.2 Second Lean experiment: one ordinary consumer with exact resource meaning

After the chosen executable bridge is authorized, use a small library relationship from two clients. One client should exercise a useful positive result; another should fail for an intentionally altered prerequisite, not an unrelated parser or resource error.

Then add a single resource-sensitive realization: borrowed input with owned output, or an owned capturing callback whose transfer and cleanup are explicit. This tests the mathematical-to-operational handoff directly. Do not silently implement dynamic dictionaries or introduce a live Lean process merely to make the example run.

### 61.3 MM experiments should compare implementations of one unchanged contract

For a selected operation, first specify required result, failure and resource observations. Compare a baseline allocation strategy with one justified alternative. A useful small experiment is uniqueness-guided reuse on a finite list or vector, with a retained-alias negative. A useful region experiment contains a real nested owned resource and a rejected escape.

Record actual cost dimensions separately: allocations, copied bytes, retained dead storage, peak live memory, counter operations, finalization and elapsed time. The recovery controls do not measure any of these in Loom. A candidate can be cheaper under the declared model without being globally optimal.

### 61.4 Placement in the existing architecture

| Recovered responsibility | Natural future consumer | What is not implied |
|---|---|---|
| Exact names, substitutions, model/member identity | Selected W2 identity/local-algebra/generic boundaries | New physical database or globally persistent representation now |
| Full offline Lean preservation and selected semantic bridge | W4 MG/Lean import work, beginning with existing controlled profiles | Lean import as a Foundation prerequisite |
| Semantic use, capture, borrow and failure obligations | Existing usage/effect/callable contracts | Moving final usage fulfillment into CM |
| Physical allocation, cleanup and ownership correspondence | Selected native/runtime and collection profiles | Historical PCG allocation plans become current authority |
| Recursive list and branching destruction | Their separately selected existing profiles | One universal Fix/drop implementation |
| Region/reuse/storage optimization | Measured conditional experiments and the applicable owning decisions | Raising limits, bypassing independent checks or mandatory universal GC |
| Explicit foreign Lean implementation | A separately selected ABI/runtime capability | Silent fallback or native Loom support claim |

This table is an interpretation of recovery implications, not a gate-registry amendment. Current accepted repairs, parked specification expansion and separate review stops remain intact.

### 61.5 Decisions that should survive recovery

Retain: authentic exports; complete terms; exact chosen meanings; reusable library evidence; small semantic diff; constructor-based dependent invariants; typed recursion families; hybrid MM; caller-visible lifetime contracts; target-aware shared native lowering.

Replace: universe flattening; name-guessed proofs; parser-success-as-semantics; model last-writer wins; context-free projection printing; RC-choice-as-duplication-permission; arena-reset-as-finalization; universal zero-cost/optimality claims.

Do not replace an overclaim with an equally broad prohibition. Dependent imports, quotients, external proof checking, regions and RC reuse all have viable scoped constructions. The task is to state their hypotheses and demonstrate a real consumer.

## 62. Primary-source verification register

The LM-E keys below belong only to this increment. They are distinct from earlier revisions’ source keys. All entries were consulted on 2026-09-12. Current documentation is a dated observation; an actual implementation experiment must pin its own dependencies. Links identify external references rather than bundled, hash-verified copies. No full paper or external source repository is redistributed.

### LM-E01 — leanprover/lean4export — official repository and usage

Source: <https://github.com/leanprover/lean4export>. Accessed 2026-09-12.

**Checked:** Separate exporter executable, Lake-environment invocation, module/declaration selection and optional unsafe/metadata export.

**Limit:** Moving repository view; no immutable exporter commit or actual export execution was obtained here.

### LM-E02 — Lean 4 export format — observed NDJSON 3.1.0

Source: <https://raw.githubusercontent.com/leanprover/lean4export/master/format_ndjson.md>. Accessed 2026-09-12.

**Checked:** Typed name/level/expression tables; constant universe applications; receiver-bearing projections; declaration kinds and grouped inductive metadata.

**Limit:** Current wire description, not a claim that the historical indexed 2.0.0 format was identical or that parsing establishes semantic preservation.

### LM-E03 — lean4export Export.lean — inspected exporter implementation

Source: <https://raw.githubusercontent.com/leanprover/lean4export/master/Export.lean>. Accessed 2026-09-12.

**Checked:** Expression sharing and serialization; optional metadata removal and nondependency-annotation normalization.

**Limit:** Web source inspection only; no compiled exporter or immutable downloaded-source snapshot.

### LM-E04 — Type Checking in Lean 4 — export format account

Source: <https://ammkrn.github.io/type_checking_in_lean4/export_format.html>. Accessed 2026-09-12.

**Checked:** Author-maintained discussion of exported declarations as inputs to external type checking.

**Limit:** Independent technical account, not the authoritative schema for every exporter version.

### LM-E05 — Lean Language Reference — Universes

Source: <https://lean-lang.org/doc/reference/latest/The-Type-System/Universes/>. Accessed 2026-09-12.

**Checked:** Sort/Prop/Type distinctions, universe expressions and instantiation; imax depends on whether its second argument is zero.

**Limit:** Does not establish a Loom universe translation or permit flattening all levels.

### LM-E06 — Lean Language Reference — Propositions

Source: <https://lean-lang.org/doc/reference/latest/The-Type-System/Propositions/>. Accessed 2026-09-12.

**Checked:** Proof irrelevance and relevant restrictions on eliminating propositions into data; propositions are not automatically Boolean decision procedures.

**Limit:** Does not erase computational model fields, decision data or Loom operational obligations.

### LM-E07 — Lean Language Reference — Axioms

Source: <https://lean-lang.org/doc/reference/latest/Axioms/>. Accessed 2026-09-12.

**Checked:** Axioms as explicit assumptions, with proof dependencies determining the assumptions of a result.

**Limit:** An assumption may be legitimate under a selected policy; this is not blanket admission into Loom.

### LM-E08 — Lean Language Reference — Instance Declarations

Source: <https://lean-lang.org/doc/reference/latest/Type-Classes/Instance-Declarations/>. Accessed 2026-09-12.

**Checked:** Instance registration, named/anonymous instances and local/scoped eligibility; a class-valued definition and implicit registration are distinct.

**Limit:** The source-level registration account is not automatically encoded in a kernel-declaration-only export.

### LM-E09 — Lean Language Reference — Instance Synthesis

Source: <https://lean-lang.org/doc/reference/latest/Type-Classes/Instance-Synthesis/>. Accessed 2026-09-12.

**Checked:** Context-sensitive synthesis, candidate selection and stuck/failure behavior; elaborated terms contain selected implicit arguments.

**Limit:** No complete Lean search-policy implementation in Loom is proposed by this recovery.

### LM-E10 — Lean Language Reference — Namespaces and Sections

Source: <https://lean-lang.org/doc/reference/latest/Namespaces-and-Sections/>. Accessed 2026-09-12.

**Checked:** Hierarchical declaration names and source scoping; names are not equivalent to arbitrary filesystem placement.

**Limit:** Recovered naming and visibility proposals require their selected import policy.

### LM-E11 — Lean Language Reference — Validating a Lean Proof

Source: <https://lean-lang.org/doc/reference/latest/ValidatingProofs/>. Accessed 2026-09-12.

**Checked:** Proof checking, assumption checking and intended-statement validation are separate; stronger replay/challenge approaches are described.

**Limit:** Current and historical native-evaluation trust differ. No external checker was executed and no Lean-to-Loom theorem was established.

### LM-E12 — leanprover/comparator — trusted challenge comparison

Source: <https://github.com/leanprover/comparator>. Accessed 2026-09-12.

**Checked:** Primary tool precedent for checking an untrusted proof contribution against a separately supplied intended mathematical challenge.

**Limit:** Not itself a Loom semantic-translation checker, and not executed in this task.

### LM-E13 — Lean Language Reference — Quotients

Source: <https://lean-lang.org/doc/reference/latest/The-Type-System/Quotients/>. Accessed 2026-09-12.

**Checked:** Quotient elimination requires operations to respect the selected equivalence relation.

**Limit:** Does not supply a universal executable canonical representative or make representative-sensitive observations valid.

### LM-E14 — Lean Language Reference — Foreign Function Interface

Source: <https://lean-lang.org/doc/reference/latest/Run-Time-Code/Foreign-Function-Interface/>. Accessed 2026-09-12.

**Checked:** Owned/borrowed object parameters, ownership tokens, return ownership and initialization; borrowed annotations affect ABI/runtime use without changing logical type.

**Limit:** The documented interface is unstable. A Lean-linked realization needs its own versioned runtime contract, not guessed layout.

### LM-E16 — Lean Language Reference — Reference Counting

Source: <https://lean-lang.org/doc/reference/latest/Run-Time-Code/Reference-Counting/>. Accessed 2026-09-12.

**Checked:** Borrow analysis, uniqueness-based reuse, thread-reachability distinctions and the acyclic-data restriction of Lean’s verified fragment.

**Limit:** Precedent for candidate mechanisms, not a mandate to use Lean’s representation or reference counting everywhere.

### LM-E17 — Rust standard library — std::rc

Source: <https://doc.rust-lang.org/std/rc/index.html>. Accessed 2026-09-12.

**Checked:** Non-atomic single-threaded shared ownership and weak-reference treatment of cycles.

**Limit:** Contradicts the report’s universal atomic-update claim; does not establish automatic cycle reclamation.

### LM-E18 — bumpalo — Bump allocator documentation

Source: <https://docs.rs/bumpalo/latest/bumpalo/struct.Bump.html>. Accessed 2026-09-12.

**Checked:** Bump allocation does not automatically run destructors of allocated resource-owning payloads.

**Limit:** Observed library version is not selected for Loom; region finalization and backing reclamation remain separate.

### LM-E19 — Rust standard library — mem::forget

Source: <https://doc.rust-lang.org/std/mem/fn.forget.html>. Accessed 2026-09-12.

**Checked:** Safe code can deliberately prevent destruction, illustrating that memory safety is not eventual resource discharge.

**Limit:** No claim that intentional leaks should be admitted under Loom’s selected resource obligations.

### LM-E20 — Rust standard library — alloc::Layout

Source: <https://doc.rust-lang.org/std/alloc/struct.Layout.html>. Accessed 2026-09-12.

**Checked:** Allocation size/alignment constraints and checked composition/padding requirements.

**Limit:** The miniature header example is a constructed reference case, not an adopted Loom ABI.

### LM-E21 — Ullrich and de Moura — Counting Immutable Beans: Reference Counting Optimized for Purely Functional Programming

Source: <https://arxiv.org/html/1908.05647v3>. Accessed 2026-09-12.

**Checked:** Primary research on borrow-based reduction of reference-count updates and reuse in eager functional compilation.

**Limit:** Literature mechanism, not a recovered Loom implementation, certified adaptation or measured Loom speedup.

### LM-E22 — Reinking et al. — Perceus: Garbage Free Reference Counting with Reuse (extended version)

Source: <https://www.microsoft.com/en-us/research/publication/perceus-garbage-free-reference-counting-with-reuse/>. Accessed 2026-09-12.

**Checked:** Primary publication account of reference-counting insertion and reuse with a formal resource-oriented foundation.

**Limit:** Publication/abstract-level verification of the precedent, not an independent review of the full proof or Loom integration.

### LM-E23 — Bacon, Cheng and Rajan — Controlling Fragmentation and Space Consumption in the Metronome, a Real-Time Garbage Collector for Java

Source: <https://research.ibm.com/publications/controlling-fragmentation-and-space-consumption-in-the-metronome-a-real-time-garbage-collector-for-java>. Accessed 2026-09-12.

**Checked:** Primary real-time tracing-collector research refutes a categorical incompatibility between tracing and bounded-latency analysis.

**Limit:** Does not select a GC for Loom or promise that arbitrary collectors meet arbitrary latency requirements.

### LM-E24 — Rust Reference — Associated Items

Source: <https://doc.rust-lang.org/reference/items/associated-items.html>. Accessed 2026-09-12.

**Checked:** Generic associated types support type-family-style host interfaces.

**Limit:** The supplied corrected cata sketch remains uncompiled; this reference does not certify it or its traversal laws.

### LM-E25 — Cargo Reference — target linker configuration

Source: <https://doc.rust-lang.org/cargo/reference/config.html#targettriplelinker>. Accessed 2026-09-12.

**Checked:** Linker selection can be bound to the target triple rather than inferred solely from the host operating system.

**Limit:** Does not establish a successful Windows or cross-target Loom build.

### LM-E26 — Cranelift JITModule API

Source: <https://docs.rs/cranelift-jit/latest/cranelift_jit/struct.JITModule.html>. Accessed 2026-09-12.

**Checked:** Finalized code pointers and executable-memory lifetime/freeing obligations.

**Limit:** Current API reference is not the historical dependency version; no claim that dropping an arbitrary wrapper necessarily frees code.

### LM-E27 — lean4export lean-toolchain — observed selection

Source: <https://raw.githubusercontent.com/leanprover/lean4export/master/lean-toolchain>. Accessed 2026-09-12.

**Checked:** The moving repository file observed during this task names leanprover/lean4:v4.34.0-rc2.

**Limit:** Dated observation only; not the latest stable Lean claim, immutable build receipt or Loom toolchain adoption.



## 63. Reference evidence, preservation and remaining work

### 63.1 Executed miniature controls

`controls/reference_controls.py` contains 24 exact Python groups. The final source ran under ordinary Python, `-O`, and `-OO`; all produced byte-identical JSON with 24 PASS records. The source identity, commands, Python version and output hashes are bound in `controls/execution-receipt.json`.

The controls cover constant-level and projection collisions, binder context, candidate preservation, mutual publication, typed index tables, exact literals, theorem-translation mismatch, proof-admission distinctions, refinement collections, dependent pairs, quotient observations, checked arithmetic, dependency-closed partial import, DAG expansion, immutable subjects, finalization, RC ownership tokens, alignment, construction failure, uniqueness reuse, specialization identity and bounded plan selection.

These are **miniature contract models**, not a Lean parser, Lean theorem proofs, tests of the embedded Rust implementation, current Loom executions, a soundness proof for the proposed bridge, or performance results. Some controls deliberately encode the intended condition directly; their value is illustrating discriminating outcomes and preserving counterexamples, not independently verifying a sophisticated algorithm.

The initial `-OO` run completed its checks but failed while serializing the module docstring, because optimization removes docstrings. The final harness uses an explicit scope string. The earlier source and stderr are retained under `controls/attempts/`. The repaired final three runs, not the failed attempt, supply the stated execution result.

### 63.2 What has not been executed or established

No Lean or Rust compiler execution was performed; neither compiler was available on the inspected PATH. No authentic Lean export was generated here, no Mathlib census was run, no native transpiler was compiled, and no Loom/runtime MM benchmark was performed. The family-oriented Rust sketch is uncompiled. External documentation was read via the web; the attempted raw repository download failed, so no unobserved repository commit or full downloaded-source hash is claimed.

The next actual importer experiment still needs a pinned producer, a supported-format decoder, selected interpretation rules, relevant proof/assumption checks and real consumer executions. The recovery artifact supplies designs and source leads, not their future completion.

### 63.3 Documentary preservation

Draft9 preserves the entire Draft8 body from `## 0. Authority boundary` to the end of that predecessor exactly, including all 454 prior record identities. Only the entry frontmatter is replaced and this new increment is appended. New identities are RC-455–RC-502, yielding 502 distinct records. The documentary patch, exact predecessor, four exact sources, record data, source locator register, primary bibliography and reference controls are included in the companion bundle.

Earlier rejection, pending-state and queued-source notes remain historical rather than silently edited. This increment’s source register records that the four supplied sources have now been examined for this scoped recovery.

The two most consequential reconstructed interfaces are: **a faithful Lean mathematical import with consumer-specific semantic projections**, and **an executable resource contract that does not let physical allocation select semantic ownership**. They let Loom preserve more useful mathematics while making fewer unjustified claims.
