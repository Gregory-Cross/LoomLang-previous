# Loom early-conversation recovery — Old TSP, 1G and 2G

**Version:** 0.1-draft.7  
**Date:** 2026-09-10  
**Status:** Historical research recovery and present proposed reconstruction. No governing semantics, compiler source, implementation baseline, owner adoption or release gate is changed.

This is the standalone new increment, RC-352–RC-405. Section numbers match §§40–47 of the cumulative ledger. Source-derived content, proposed interpretations, narrow external checks and new finite experiments are distinguished throughout. The older cumulative body is not repeated here.

# 40. Early-source recovery: scope, ordering and preservation

This increment mines **Old TSP.md, 1G.md and 2G.md**, retaining their exact uploaded bytes. All exported text was read, including the long forwarded specifications and embedded code sketches. There are 22 top-level user prompts in these three exports. A top-level prompt may contain several quoted speakers, prior documents and replies; it is not necessarily a single authored claim.

The owner says Old TSP is probably a couple of conversations earlier than 1G. That tentative relation is retained. No exact date or complete ordering between the actual 1G/2G conversations is inferred. The filename 1G contains quotations addressed to or attributed to 2G and 3G. “February 2025” and “September 19, 2025” are dates inside pasted documents, not verified chat dates. The updated ledger should not reorder historical evidence by the current filename labels.

The files are much easier to inspect than print-to-PDF exports, but 1G still contains entire forwarded plans in single physical Markdown lines, with escaped punctuation and flattened code layout. We preserve those lines instead of manufacturing original source files from them. `metadata/turn-index.json` gives exact turn ranges and byte positions; every new record gives source lines and, for long-line claims, a checked literal anchor with UTF-8 byte positions in `metadata/records.json`.

Several Canvas responses say “here is the document” without supplying its body. The TSP synthesis and “Loom: Design Details, Rationale & Future Directions” are therefore **missing external artifact leads**. Later quoted plans are available in their own right, not assumed to be those missing postimages. This increment does not claim the full underlying Gemini account or every Canvas was exported.

The lexical-overlap diagnostic confirms that large parts of 1G’s second roadmap are repeated: 7,778 distinct nine-token shingles occur in both L40 and L144 (95.41% of L144’s distinct shingles under the diagnostic’s stated normalization). This is evidence of overlap, not an exact code-equivalence test or independent corroboration. Repeated endorsements of a proposal do not become separate successful implementations.

**Most important owner-origin finding:** 2G L58 rejects proof-writing as the default use of Loom. The desired result is routine composition of stable, established libraries with low proof burden, and additional reasoning where it enables useful or necessary transformations. The reply’s stronger claim that everything is a one-time foundational proof or runtime proof purchase is not silently substituted for that instruction.

**Status:** historical recovery and current proposed reconstruction only. No governing specification, ADR, selected profile, compiler source, implementation baseline, adoption record or release gate is edited. The prior ledger body from `## 0. Authority boundary` through §39 is retained byte-for-byte. New records are RC-352–RC-405; records include lineage, refinements and failed claims, not 54 independent inventions.

# 41. Detailed early-source records

### RC-352 — The owner sought reusable library correctness, not proof-writing as the default workload

**Source:** `2G.md` L58; literal anchor: `proofs are unnecessary`; `2G.md` L62–L77. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** DIRECT_OWNER_CORRECTION + ASSISTANT_REINTERPRETATION.  
**Design-capture priority:** HIGH DESIGN INTENT; not a release gate.

**Source account.** The owner directly rejects the reply’s “Proof Over Compilation” emphasis: knowledgeable users composing stable proven libraries should obtain relatively effortless correctness and efficiency, with proof used when it enables useful or necessary transformations. The reply then recasts proof as foundational and opportunistic.

**Present assessment / proposed reconstruction.** Preserve the explicit correction ahead of the copied handoff’s rhetoric. Reusable contracts and automated checking can remove repeated user proof work while retaining actual-use, realization and compilation obligations. “No new proof from the user” is not “no checking,” and library law satisfaction is not fulfillment of every application’s intended specification. The reply’s “one-time” and runtime-only language is an interpretation, not the owner’s full restriction.

**Next discriminating work.** Connect the present library/model/staging chapters to this historical intent. Demonstrate two ordinary clients reusing one exact checked library relationship, with one invalid actual use rejected without requiring a new universal theorem.

**Prior lineage:** RC-128, RC-177, RC-195, RC-212, RC-217.  
**New reference probes:** No execution claimed for this record.

### RC-353 — The earliest flagship sequence starts with an exact solver/controller, then a broader anytime system

**Source:** `Old TSP.md` L114; literal anchor: `purely exact meta-algorithm`; `Old TSP.md` L120–L152. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** DIRECT_OWNER_PLAN + UNSUPPORTED_ASSISTANT_PERFORMANCE_CLAIMS.  
**Design-capture priority:** HIGH FLAGSHIP APPLICATION; not a release gate.

**Source account.** The owner proposes implementing Concorde in Loom, improving its controller and toolkit without sacrificing exactness or performance, and only then pursuing the broader anytime combination. “Strictly superior” is an aspiration for nontrivial sizes, not a measured result. The response asserts future superiority without a demonstrated implementation.

**Present assessment / proposed reconstruction.** Recover a benchmark-driven exactness-preserving research programme, not a new compiler release prerequisite. Separate baseline fidelity, an improved policy, total overhead, and established optimality. The public Concorde documentation describes symmetric TSP; a nonreversible directed distance proposal therefore needs a separately specified adapter or different solver target. Do not silently read Concorde as a general asymmetric-TSP implementation.

**Next discriminating work.** First select a bounded exact reference problem and expose genuine controller decisions. Compare a proposed policy against the same working engine and inputs, accounting for analysis/checking costs. Treat source reuse and licensing as a separately checked integration choice.

**Prior lineage:** RC-174, RC-214, RC-268, RC-273, RC-274.  
**New reference probes:** No execution claimed for this record.

### RC-354 — Finsler-first was a proposed research policy, not proof that every input has a Finsler realization

**Source:** `Old TSP.md` L114; literal anchor: `always begin with Finsler`; `Old TSP.md` L146–L150. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH RESEARCH POLICY; NOT A UNIVERSAL SEMANTIC RULE; not a release gate.

**Source account.** The owner describes starting with Finsler analysis and trying narrower geometries only when metrics make success look likely; the rest of the anytime process is explicitly still open. The reply hardens this into always performing the richest general geometric analysis.

**Present assessment / proposed reconstruction.** Retain a candidate analysis policy and its economic question. The input can instead be a raw cost table, a given geometric realization, or a new proposed representation. Finsler realization, its extraction cost, supported queries, and usefulness are independent claims. Later cheap-first or selective policies are alternatives to compare, not editorial corrections to the original preference.

**Next discriminating work.** Give the proposed governor a declared starting representation, optional analysis choices, acquisition cost and stop/fallback behavior. Compare “given Finsler input” separately from “construct a useful Finsler surrogate from arbitrary costs.”

**Prior lineage:** RC-038, RC-149, RC-229, RC-230, RC-317.  
**New reference probes:** No execution claimed for this record.

### RC-355 — Geometry-inspired search must distinguish a valid cut from an optimality-preserving restriction

**Source:** `Old TSP.md` L129–L140. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH RESULT-CONTRACT CAPTURE; not a release gate.

**Source account.** The response proposes detecting geometric violations, including edge crossings, in a fractional branch-and-cut solution and turning them into new algebraic cutting planes. No validity proof, exact representation map, or actual separation procedure is supplied.

**Present assessment / proposed reconstruction.** A cut valid for the original tour polytope must hold for every legal tour in its stated scope. A restriction that merely preserves an optimum is a different useful object, and branch-local validity differs from global validity. In the new rectangle probe, forbidding both diagonals removes legal crossing tours even though this instance’s Euclidean optima survive. On arbitrary costs the same visual restriction can remove all optima. Proposals can be generated geometrically, then independently checked under the right claim.

**Next discriminating work.** Use four explicit receiving roles: globally valid inequality, branch-conditional inequality, optimality-preserving reduction/dominance restriction, and heuristic proposal. Begin with one known valid cut and one false crossing cut.

**Prior lineage:** RC-174, RC-178, RC-219, RC-220, RC-332.  
**New reference probes:** P01.

### RC-356 — Reanalysis after cuts concerns a changed search state, not an automatically changed distance function

**Source:** `Old TSP.md` L156; literal anchor: `after more cuts`; `Old TSP.md` L162–L173; `Old TSP.md` L201–L216. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH TSP/KNOWLEDGE INTERFACE; not a release gate.

**Source account.** The owner asks whether additional cuts make restrictive geometry easier to fit. The response affirms this and alternates between the unchanged raw graph, active edges, constrained subproblems and optimal/near-optimal tours.

**Present assessment / proposed reconstruction.** With objective coefficients fixed, adding a valid inequality to an LP relaxation does not alter any raw triangle inequality. A branch, support graph, quotient, reduced-cost model or family of feasible completions can nevertheless expose useful structure. Identify that exact derived subject and its relationship back to the original problem. Fewer available completions can make some restricted claims easier; the source supplies no theorem that a metric fit becomes monotonically more likely.

**Next discriminating work.** Let a research trigger request reanalysis of a named branch/support/derived object. Retain the original costs and distinguish new knowledge from coefficient changes. A valid cut removing a disconnected cycle cover is a useful reference while the cost matrix remains untouched.

**Prior lineage:** RC-013, RC-216, RC-219, RC-224.  
**New reference probes:** P01.

### RC-357 — The geometry catalogue needs property-specific interfaces instead of one mandatory hierarchy

**Source:** `Old TSP.md` L175–L197; `Old TSP.md` L218–L237. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH MATHEMATICAL SUBJECT CLARITY; not a release gate.

**Source account.** The reply orders raw graphs, metric spaces, Riemannian manifolds, Finsler manifolds and Euclidean spaces, calling metric structure the prerequisite for all geometric reasoning while simultaneously allowing asymmetric Finsler distances.

**Present assessment / proposed reconstruction.** A conventional nonreversible Finsler length induces a possibly asymmetric forward distance satisfying its directed triangle relation, not a symmetric metric by default. A raw edge cost is not necessarily a shortest-path distance. Many useful geometric surrogates only need a one-sided relationship to raw costs. Record symmetry, directed triangle conditions, nonnegativity, separation, local tangent information and selected distance interpretation separately. This is a present clarification, not a recovered completed geometry engine.

**Next discriminating work.** Use property-specific applicability and allow nonmetric inputs to receive an admitted lower-bound geometry. Do not declare Lorentzian, generalized or other unrelated geometries interchangeable under the name Finsler.

**Prior lineage:** RC-040, RC-042, RC-147, RC-178, RC-222.  
**New reference probes:** P03.

### RC-358 — Higher-dimensional representation requires its own distance correspondence

**Source:** `Old TSP.md` L190–L197; `Old TSP.md` L230–L237. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH REPRESENTATION OPPORTUNITY; not a release gate.

**Source account.** The reply correctly resists an exact metric embedding of a triangle-violating distance table, but says a sphere’s distances can be represented perfectly in Euclidean 3-space and implies every metric can eventually be fitted by increasing Euclidean dimension.

**Present assessment / proposed reconstruction.** Embedding the sphere as a surface does not identify intrinsic arc length with ambient chord distance. A finite metric need not embed isometrically into Euclidean space in any dimension. A productive alternative is the exact distance-coordinate embedding into maximum-norm space; a smaller landmark projection can supply an admitted lower bound rather than exact reconstruction. Norm choice, dimension and requested correspondence are part of the result.

**Next discriminating work.** Keep exact Euclidean, exact maximum-norm, approximate and lower-envelope representations distinct. The new four-cycle example excludes Euclidean realization through a negative Gram quadratic form but has an exact maximum-norm embedding.

**Prior lineage:** RC-134, RC-144, RC-178, RC-223.  
**New reference probes:** P03.

### RC-359 — Moving the starting anchor changes search organization without changing a fixed closed tour

**Source:** `Old TSP.md` L257; literal anchor: `move`; `Old TSP.md` L265–L285. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** DIRECT_OWNER_IDEA + ASSISTANT_HEURISTIC_PROPOSAL.  
**Design-capture priority:** HIGH POSITIVE TSP MECHANISM; not a release gate.

**Source account.** The owner proposes choosing or moving the start for farthest-point, outward/return and recursive bisection strategies. The reply proposes convex-hull candidate starts and shallow balance scoring, asserting a good hull anchor will produce better partitions.

**Present assessment / proposed reconstruction.** Preserve the configurable anchor as an algorithmic decision. Rotating a static closed directed tour retains its oriented edges and cost; reversing it need not. A time-dependent/depot-constrained problem needs a different contract. Neither hull membership nor balance is an established universal predictor of search quality. Score the actual downstream method after paying for anchor trials.

**Next discriminating work.** Test the same instance under several anchors and retain the rotated tour’s exact identity mapping. Separate invariant exact optimum from changed heuristic output and changed execution work. Do not infer speedup from a balanced split alone.

**Prior lineage:** RC-224, RC-315, RC-230.  
**New reference probes:** P05.

### RC-360 — The outward/return idea admits an exact subset-conditioned path decomposition

**Source:** `Old TSP.md` L257; literal anchor: `path forward/path back`; `Old TSP.md` L267–L285. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH CONSTRUCTIVE RESEARCH; not a release gate.

**Source account.** The owner proposes farthest anchors, outward and return paths, bisection and repeated subdivision. The source does not give a boundary-state definition or prove that selecting a single partition retains an optimum.

**Present assessment / proposed reconstruction.** Present reconstruction: for fixed distinct a,z, every Hamiltonian cycle splits into an a-to-z path and a z-to-a path whose internal-vertex sets partition the remaining vertices. Minimizing over all such subsets gives the exact optimum, also for directed costs when the return orientation is retained. A fixed geometric split yields one restricted candidate family, not automatic global optimality. This is constructive lineage for the later Hermit boundary tables.

**Next discriminating work.** Start with complete small path tables. In the new six-cycle metric, two balanced partitions give costs 6 and 10; balance alone loses the optimum. Search for sufficient interfaces and useful decomposition heuristics without hiding the subset-state cost.

**Prior lineage:** RC-160, RC-161, RC-224.  
**New reference probes:** P04.

### RC-361 — The four verification tiers were proposed work, not four interchangeable certificates

**Source:** `Old TSP.md` L25; literal anchor: `Verification Strategy`; `Old TSP.md` L33–L76. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** FORWARDED_PROPOSAL + ASSISTANT_PLAN.  
**Design-capture priority:** HIGH VERIFICATION INTERFACE; not a release gate.

**Source account.** The forwarded proposal separates unit/snapshot/error/performance tests, FFI differential testing, native property tests and selective formalization. The response declares an initial C-compatible shared-library backend and native test harness to be priorities; the file contains no implementation or execution receipts.

**Present assessment / proposed reconstruction.** Preserve complementary test purposes and the explicit missing-tool questions. FFI ABI correctness, reference agreement, finite exhaustive checking, random counterexample search and a formal theorem have different claims. A C-compatible ABI does not require a C source-generation backend. Parameter/tolerance choices must match the selected numerical contract rather than admit generic epsilon equality into exact semantics.

**Next discriminating work.** Recover an application-driven testing interface with exact inputs, selected oracle relation, expected outcome and actual build path. Do not revive v0.6 timing or declared backend status as present compiler authority.

**Prior lineage:** RC-131, RC-175, RC-276, RC-332.  
**New reference probes:** No execution claimed for this record.

### RC-362 — Metamorphic testing should preserve content and assumptions as well as transformations of inputs

**Source:** `Old TSP.md` L25; literal anchor: `Metamorphic Testing`; `Old TSP.md` L55–L62. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH DISCRIMINATING TEST DESIGN; not a release gate.

**Source account.** The proposed metamorphic sorting check compares sorting before and after permuting the input. The source also suggests an insertion contract whose size increases by one and calls tested properties formal laws.

**Present assessment / proposed reconstruction.** An always-empty output passes permutation invariance yet does not sort the input. Add order and content/multiplicity preservation with an exact comparator and intended tie/stability contract. Likewise, set insertion increases size only when the element was absent; a multiset/sequence has a different rule. A tested instance of a law is not universal proof, while exhaustive finite coverage can establish its explicitly bounded claim.

**Next discriminating work.** Use a correct sorter and a content-dropping negative through the same oracle. Keep generation, shrinking and mutation testing as tools for finding counterexamples; do not call survival of those tests a completed general theorem.

**Prior lineage:** RC-015, RC-087, RC-158, RC-175, RC-332.  
**New reference probes:** P10.

### RC-363 — Test purpose is independent of unit-versus-integration granularity

**Source:** `Old TSP.md` L82; literal anchor: `integration tests`; `Old TSP.md` L90–L102. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** NORMAL TEST-STRATEGY CLARIFICATION; not a release gate.

**Source account.** The owner questions low-value unit tests. The reply claims integration tests cover only happy paths, error-case tests are the only way to check failure behavior, and a snapshot guarantees parser stability.

**Present assessment / proposed reconstruction.** Retain the request for high-leverage tests and each useful test purpose, not the false taxonomy. Integration tests can exercise failures, snapshots and performance. A snapshot establishes agreement for its pinned cases, not complete semantic equivalence; timing thresholds detect selected regressions, not general complexity. Exact diagnostic prose should be frozen only where the interface intentionally requires it.

**Next discriminating work.** Choose tests by the boundary and failure they discriminate. Combine small fault-localizing cases with end-to-end tests of actual published artifacts rather than treat either level as universally sufficient.

**Prior lineage:** RC-082, RC-175, RC-264.  
**New reference probes:** No execution claimed for this record.

### RC-364 — Canvas references and dialogue names expose missing artifacts and uncertain chronology

**Source:** `Old TSP.md` L241–L253; `Old TSP.md` L291–L298; `1G.md` L205–L211; `1G.md` L266–L272. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** VISIBLE EXPORT LIMITATION + OWNER-TENTATIVE CHRONOLOGY.  
**Design-capture priority:** HIGH PROVENANCE; NO IMPLEMENTATION BLOCKER; not a release gate.

**Source account.** Old TSP repeatedly promises a summary or a Canvas document, but their bodies do not follow in this export. 1G similarly promises rewritten plans, while several actual plan bodies are available only inside later long quoted prompts. Its quoted names refer to 2G and 3G, so the filename is not a reliable speaker identity.

**Present assessment / proposed reconstruction.** Preserve the uploaded filenames as source identities and separately record visible speaker attribution and quoted reports. The owner says Old TSP is probably earlier than 1G; exact dates and positions of unseen conversations are unknown. February 2025 and September 19, 2025 are embedded document dates, not verified timestamps for whole chats. Missing Canvas text is unavailable, not empty or reconstructed from a later paraphrase.

**Next discriminating work.** Seek the named Canvas “Loom: Design Details, Rationale & Future Directions” and original TSP vision summary if separately available. Do not delay mining the present bodies or treat copied endorsements as independent corroboration.

**Prior lineage:** RC-109, RC-272, RC-349.  
**New reference probes:** No execution claimed for this record.

### RC-365 — Algorithmic recipes independent of collection type are an early concrete flagship beyond TSP

**Source:** `2G.md` L7; literal anchor: `Algorithmic Combinators`; `2G.md` L30–L37. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH POSITIVE LIBRARY/APPLICATION; not a release gate.

**Source account.** The overview explicitly proposes mapping/filtering recipes inspired by transducers, reusable with Sequence building, Stream transformation and Parallel reduction. It is a concrete library/application idea rather than only a philosophical algebra catalogue.

**Present assessment / proposed reconstruction.** Retain separate recipe meaning, reducing/consuming interface, representation and execution strategy. A pure finite recipe can agree across implementations, but demand, early termination, completion, state, effects, failure order and usage can differ. “Same recipe” does not grant unqualified eager/lazy/parallel equivalence. Official transducer contracts make completion and propagation of early termination explicit; they are useful comparison material, not a chosen Loom interface.

**Next discriminating work.** Start with a finite pure recipe realized two ways, then change the consumer to stop after one result. The new overflow contrast shows why eager materialization cannot silently replace an explicitly demand-limited consumer.

**Prior lineage:** RC-123, RC-128, RC-133, RC-177, RC-206.  
**New reference probes:** P07.

### RC-366 — Runtime property acquisition is an investment whose benefit can be reused across consumers

**Source:** `2G.md` L58; literal anchor: `Enriches a problem`; `2G.md` L64–L77. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH DESIGN INTENT; not a release gate.

**Source account.** The owner correction and ensuing reply describe a governor spending computation to establish an instance property, then gaining access to specialized methods. The reply uses an economic “buy information” interpretation.

**Present assessment / proposed reconstruction.** This is early lineage for staged witnesses and the opportunity frontier. Treat the check result as about an exact input/relation/context; account for check cost, reuse and possible mutation. A runtime property is not a replacement mathematical model, and refusal by an incomplete recognizer does not negate the property. Reusing an established producer invariant may be more useful than rediscovering it in every consumer.

**Next discriminating work.** Link this historical account to existing runtime-witness capability work rather than invent another knowledge score. An initial experiment should name what useful method the newly established fact actually enables.

**Prior lineage:** RC-195, RC-217, RC-218, RC-229, RC-230.  
**New reference probes:** No execution claimed for this record.

### RC-367 — The Living Compiler is an optional application of compilation services, not a new definition of execution

**Source:** `2G.md` L7; literal anchor: `The Living Compiler`; `2G.md` L39–L45; `1G.md` L254; literal anchor: `Execution IS Navigation Too`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** LATER APPLICATION; CAPTURE LIFETIME/ADMISSION BOUNDARY; not a release gate.

**Source account.** 2G proposes runtime get_properties and define_structure with compilation, validation and JIT code returned to a running program. 1G later jumps from shared graph navigation to the claim that there is no separate machine code and the Navigator itself is the runtime.

**Present assessment / proposed reconstruction.** Keep the useful runtime generation service without importing the ontological jump. Generated code still has a selected meaning, checked input context, result contract, admission path, lifetime and callable ABI. JIT compilation, graph interpretation and AOT can share semantics without becoming the same operation. A newly defined structure must not silently alter already-bound code or global MG authority.

**Next discriminating work.** Record a future explicit service boundary for one generated callable and its consumer. Require actual accepted code to reach invocation and expose unsupported declarations or expired code handles before use.

**Prior lineage:** RC-135, RC-194, RC-199, RC-233, RC-264, RC-276.  
**New reference probes:** No execution claimed for this record.

### RC-368 — Computational properties require the actual observational and resource contract

**Source:** `2G.md` L43–L45; `1G.md` L102; literal anchor: `Complexity`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH PROPERTY-QUERY CLARITY; not a release gate.

**Source account.** The overview aims to derive complexity, parallelizability, idempotence and convergence. Idempotence is glossed as safe retries, and the complexity discussion elsewhere is presented as replacing heuristic cost judgments.

**Present assessment / proposed reconstruction.** Preserve derivation and estimation as separate useful services. State-transformer idempotence alone does not prevent repeated log events, billing or external writes. An asymptotic upper bound is not a measured speedup or a complete wall-clock model. Convergence needs its own state/limit/topology or protocol meaning, not the name of an algebraic law.

**Next discriminating work.** Ask each property query for its exact observable subject and result strength. A small idempotent-state operation with two observable writes is a useful retry negative.

**Prior lineage:** RC-038, RC-042, RC-076, RC-149, RC-178.  
**New reference probes:** P10.

### RC-369 — A curated mathematical library needs exact inherited operation maps, not a status hierarchy alone

**Source:** `2G.md` L7; literal anchor: `Proof by Deduction`; `2G.md` L49–L54. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** PASTED_OVERVIEW + REPORTED_IMPLEMENTATION.  
**Design-capture priority:** HIGH LIBRARY/IMPORT SOURCE LEAD; not a release gate.

**Source account.** The overview proposes validating Ring from already established additive-group and multiplicative-monoid instances plus their distributive interaction, and reports extensive imported structures including full Finsler geometry. No corresponding exact code or proof artifacts are supplied here.

**Present assessment / proposed reconstruction.** The compositional proof idea is valuable when the component structures use the exact selected carrier, operations and identifications. Names or a common carrier are insufficient. The reported implementation inventory is evidence that these subjects were claimed, not that the current code contains complete realizations. Curation can establish provenance and review without automatically establishing a translated theorem.

**Next discriminating work.** Follow LAGIF, the import pipeline, InstanceValidator and the reported Finsler/geodesic library as source leads. Preserve abstract component certification separately from cross-operation laws and realization.

**Prior lineage:** RC-084, RC-128, RC-196, RC-203, RC-259, RC-350.  
**New reference probes:** No execution claimed for this record.

### RC-370 — The early property taxonomy mixed subject matter with compiler capability

**Source:** `2G.md` L7; literal anchor: `The Property Classification System`; `Old TSP.md` L7–L21. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH FOUNDATIONAL INTENT; not a release gate.

**Source account.** The overview classifies algebraic, relational, mathematical, computational and heuristic properties partly by what the compiler can do with them; Graph is used as an example too complex for direct universal deduction. Old TSP explicitly broadens the project beyond algebraic structures to mathematical structures.

**Present assessment / proposed reconstruction.** Recover the broader ontology and capability-specific queries. Equational, relational, topological and operational descriptions need not form one ranking of supportedness. A graph can support a decidable reachability query while an equational theory may have difficult obligations. A relation is not always supplied with an executable Bool decider. Retain precise objects even when a particular consumer cannot execute or decide them.

**Next discriminating work.** Use independent representability, interpretation, observation, checking and execution capabilities in the design account; connect to the existing retained-mathematics family rather than replacing it with these old keywords.

**Prior lineage:** RC-129, RC-140, RC-178, RC-192, RC-202, RC-260.  
**New reference probes:** No execution claimed for this record.

### RC-371 — The primitive debate already distinguishes mathematical derivability from strategic compiler recognition

**Source:** `1G.md` L7; literal anchor: `Revised Primitive List`; `1G.md` L26–L36; `1G.md` L40; literal anchor: `Monoid IS a strategic primitive`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH PRIMITIVE DISPOSITION; NO RESTORATION AUTHORIZATION; not a release gate.

**Source account.** The source first rejects List as primitive because it can be built using Fix, then names Monoid, Fork and structural composition as strategic primitives despite derivability. Quiver, limits and colimits are removed from the primitive list, not from all mathematics.

**Present assessment / proposed reconstruction.** Preserve the distinction rather than impose “everything derivable must disappear.” Kernel semantic operations, bootstrap intrinsics, compiler-recognized library structures and mathematical library definitions have different responsibilities. Deriving a datatype does not supply every efficient representation or executable eliminator. Calling a primitive strategic does not justify unproved laws.

**Next discriminating work.** Map these historical entries into the already established primitive-restoration tiers. Do not restore a single giant enum of every important mathematical name or make implementation convenience the source of language meaning.

**Prior lineage:** RC-123, RC-187, RC-211, RC-265, RC-298.  
**New reference probes:** No execution claimed for this record.

### RC-372 — Universe levels, theory Sorts and dependent sort families are different concepts

**Source:** `1G.md` L7; literal anchor: `Sort(level: Nat)`; `1G.md` L40; literal anchor: `pub struct Sort`; `1G.md` L215; literal anchor: `Multi-Sorted Structures`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH TERMINOLOGY/IMPORT BOUNDARY; not a release gate.

**Source account.** The primitive list uses Sort(level: Nat) for universe management, while the later specification also uses sorts for Scalar/Vector, Point/TangentVector/Chart and fiber-like dependent families. The code sketch says can_contain when one numeric level is greater than another.

**Present assessment / proposed reconstruction.** These are distinct meanings that later terminology must not flatten. A universe formation rule is not a declared many-sorted theory role, nor does a numeric level comparison establish consistency or the formation/elimination rules of dependent families. The external Lean reference illustrates actual universe rules; it is not authority to copy them into Loom. In particular, the source’s containment helper is not a complete universe checker.

**Next discriminating work.** Retain this as historical lineage for the current Sort-versus-ValueSpace distinction and a separate future universe/import contract. Do not claim historical multi-sort support proves dependent-sort or universe-polymorphic implementation.

**Prior lineage:** RC-093, RC-129, RC-203, RC-235.  
**New reference probes:** No execution claimed for this record.

### RC-373 — One spelling Fix cannot supply recursive datatypes, general recursion and productive real streams without separate semantics

**Source:** `1G.md` L26–L32; `1G.md` L40; literal anchor: `RecursionPrimitive`; `1G.md` L254; literal anchor: `Real is just Fix`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH NUMERIC/RECURSION DESIGN CLARITY; not a release gate.

**Source account.** List is proposed as Fix of a polynomial ListF; Fix is also called general recursion. Later Real is declared derivable from a recursive continued-fraction shape with Term and Final constructors. Free and Cofree are associated with syntax, annotations, elimination and optimization.

**Present assessment / proposed reconstruction.** Preserve the useful abstract datatype/library constructions but distinguish an initial algebra, a recursive equation for computations, and a productive coinductive representation. A well-founded finite Term/Final value alone does not represent every infinite continued fraction. Finite prefixes need interpretation and refinement rules; recursive calls need their selected termination/divergence treatment. Free/Cofree naming does not implement a compiler optimization.

**Next discriminating work.** Keep explicit recursion schemes and later recognition complementary. Recover exact definitions, functor positivity/formation assumptions, destructors and observation contracts before using one primitive to justify all three roles.

**Prior lineage:** RC-043, RC-126, RC-145, RC-206, RC-208, RC-286.  
**New reference probes:** No execution claimed for this record.

### RC-374 — Adding laws does not create the missing operations or existence of universal constructions

**Source:** `1G.md` L17–L20; `1G.md` L40; literal anchor: `Monad is NOT primitive`; `1G.md` L215; literal anchor: `Group`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH CONSTRUCTION-CONTRACT CLARITY; not a release gate.

**Source account.** The prose abbreviates Monad as Functor plus laws while the displayed definition also adds pure and bind. It derives Group from Monoid plus an inverse law and claims limits/colimits can be built from Category plus laws.

**Present assessment / proposed reconstruction.** The additional operations, chosen witnesses and existence hypotheses matter. An arbitrary functor does not acquire pure/bind from a name, and an arbitrary category need not possess specified limits. A general library can represent these constructions and conditional theorems without requiring all instances to support them. Some presentations express inverses existentially; executable inverse selection remains another obligation.

**Next discriminating work.** Keep concise mathematical shorthand in explanatory prose only when the omitted signature and existence conditions are supplied at its owner. Let a missing construction remain an explicit unsupported consumer request, not fabricated structure.

**Prior lineage:** RC-012, RC-014, RC-177, RC-232, RC-259.  
**New reference probes:** No execution claimed for this record.

### RC-375 — Quiver need not be a kernel primitive to remain useful as a generator presentation

**Source:** `1G.md` L7; literal anchor: `Quiver is Unnecessary`; `1G.md` L17; literal anchor: `Quiver`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** RESEARCH/LIBRARY OPPORTUNITY; not a release gate.

**Source account.** The early reviewers remove Quiver from the primitive inventory because Category can stand alone, then call it an implementation detail without benefit.

**Present assessment / proposed reconstruction.** The primitive disposition does not settle research/library usefulness. A directed graph of generating arrows does not yet contain identities or composite paths; a free-category construction is a meaningful additional operation. Preserving incomplete generator presentations can be useful before a complete interpretation is selected. This is a present design opportunity, not a recovered implementation.

**Next discriminating work.** Keep generator descriptions and their admitted completion/interpreter interfaces available to future constructive search. Do not add a kernel primitive merely because the library concept is useful.

**Prior lineage:** RC-166, RC-232, RC-259.  
**New reference probes:** No execution claimed for this record.

### RC-376 — Structural conjunction must specify what happens to models, signatures and shared names

**Source:** `1G.md` L7; literal anchor: `Conjunction`; `1G.md` L215; literal anchor: `Compositional Algebra`; `1G.md` L266; literal anchor: `Name Collisions`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH THEORY-COMPOSITION BOUNDARY; not a release gate.

**Source account.** Several lists define conjunction as union of operations and intersection of laws, and disjunction as the opposite. Later reviews ask for name-collision handling but continue describing a component merge as the answer.

**Present assessment / proposed reconstruction.** For theories over one fixed identified signature, satisfying both means satisfying the union of required clauses: its model class is the intersection of the two model classes. Intersecting two distinct law lists can discard both requirements. With different signatures, exact mappings, shared symbols and additional relationships must be specified before that simple argument applies. A source tagged sum, common-interface projection and logical disjunction are different constructions.

**Next discriminating work.** Use one tiny fixed-signature positive/negative before general theory composition. The new three-element unary example has 10 idempotent maps, 4 involutions, only the identity satisfying both, and 27 maps when both distinct clauses are dropped.

**Prior lineage:** RC-125, RC-144, RC-232.  
**New reference probes:** P08.

### RC-377 — Removing a distinguished element is not automatically restriction of every operation

**Source:** `1G.md` L215; literal anchor: `NonZeroRationals`; `1G.md` L215; literal anchor: `NonZeroInts`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH RESTRICTION-CONTRACT CLARITY; not a release gate.

**Source account.** The proposed structure algebra subtracts zero from Int or Rational as though removing a component produced a complete new mathematical structure, and reuses subtraction notation for module filtering.

**Present assessment / proposed reconstruction.** Nonzero rationals are closed under multiplication but not under addition: 1 plus -1 leaves the carrier. A carrier restriction needs closure, a partial operation/domain, or a changed interface; deleting a named declaration is another act. Preserve the constructive restriction capability with exact induced operations and laws rather than reject restriction wholesale.

**Next discriminating work.** Show a positive multiplicative restriction and the failed inherited total-addition interface. Keep export filtering, carrier restriction and theory forgetting as different requested results.

**Prior lineage:** RC-125, RC-144, RC-178, RC-217.  
**New reference probes:** P08.

### RC-378 — Uniform surface syntax does not remove semantic distinctions or lexical boundary rules

**Source:** `1G.md` L18; literal anchor: `syntactic primitives`; `1G.md` L40; literal anchor: `Semantic Classification`; `1G.md` L266; literal anchor: `Atom(String)`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** NORMAL SURFACE/ELABORATION ACCOUNT; not a release gate.

**Source account.** The proposal replaces many surface forms with Atom/Delimiter/Structure, celebrates eliminating special cases, and later recognizes that classification and literal handling still need precise rules. The grammar, operator examples, anonymous containers and angle-bracket roles are not consistently specified.

**Present assessment / proposed reconstruction.** Keep a small neutral surface grammar as a valid design option. A generic node representation does not make an eager function call, conditional branch, binding or quoted form semantically identical. Lexing must still preserve string/comment boundaries, numeric text, source spans, punctuation and nesting. Choosing where classification occurs is an engineering decision, not proof that its complexity disappeared.

**Next discriminating work.** Use round-trip and invalid-input tests for the exact admitted surface subset. Avoid a fresh parser rewrite solely to match historical line-count goals; preserve semantic role formation and downstream typestates.

**Prior lineage:** RC-188, RC-190, RC-289.  
**New reference probes:** No execution claimed for this record.

### RC-379 — Phased graph views express useful boundaries; a variant tag is not their complete enforcement

**Source:** `1G.md` L40; literal anchor: `Phased Tree`; `1G.md` L152–L172. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH CURRENT-ARCHITECTURE LINEAGE; not a release gate.

**Source account.** The review introduces Raw, Classified, Typed and Optimized forms with phase-indexed diagnostic locations. The follow-up uses a single enum PhaseTree and calls the result type-safe.

**Present assessment / proposed reconstruction.** Preserve role-specific outputs and location provenance. An enum permits variants to be inspected; by itself it does not prevent a public constructor from publishing an insufficiently checked successor or a consumer from accepting the wrong phase. Graph storage can be shared while authority-bearing wrappers and phase contracts differ.

**Next discriminating work.** Link this as earlier design lineage for current mandatory typestate products. Future navigation/diagnostics should retain snapshot, owning definition and phase without a new universal mutable graph.

**Prior lineage:** RC-091, RC-135, RC-179, RC-285.  
**New reference probes:** No execution claimed for this record.

### RC-380 — Binding edges retain resolution results; they do not perform lexical resolution by existing

**Source:** `1G.md` L136; literal anchor: `symbol table is gone`; `1G.md` L215; literal anchor: `NamespaceMap`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH BINDING/IDENTITY CONTRACT; not a release gate.

**Source account.** The ASG proposal says the parser can directly create use-to-definition edges and the graph replaces symbol tables. A later NamespaceMap maps missing names to themselves and PSG construction silently adds only successful global lookups.

**Present assessment / proposed reconstruction.** Exact edges are valuable outputs of scope and module resolution. They do not determine shadowing, imports, ambiguity or missing declarations without a resolution process. Falling back to a string-shaped fully qualified name is not evidence of a resolved target. Missing admitted source objects need an explicit result rather than silent omission.

**Next discriminating work.** Retain bound declaration identity and scope events. Probe local shadowing, missing imports and a same-spelled foreign declaration through the actual future producer, not just the graph API.

**Prior lineage:** RC-084, RC-116, RC-124, RC-289.  
**New reference probes:** No execution claimed for this record.

### RC-381 — Dataflow needs ordered ports and multiplicity, not only an unordered producer relation

**Source:** `1G.md` L215; literal anchor: `Optimization in Action`; `1G.md` L215; literal anchor: `DataFlow`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH REPRESENTATION INVARIANT; not a release gate.

**Source account.** The later specification sketches Transform(tag, arity) and edges between producer/consumer NodeIds, including multiargument applications, without an explicit input-port relation in the shown core representation.

**Present assessment / proposed reconstruction.** This is an omission in the sketch, not proof of a bug in unseen code. Noncommutative arguments and repeated operands require roles: a-b differs from b-a, and pair(a,a) has two occurrences even if one producer is shared. A graph library’s edge iteration order is not a semantic argument convention unless explicitly specified and preserved.

**Next discriminating work.** Compare ordered-input reference evaluation with the proposed graph encoding, including callee position, repeated operands and constructor field roles. Reuse the existing semantic-port contract rather than create another operation vocabulary.

**Prior lineage:** RC-136, RC-291, RC-300.  
**New reference probes:** P06.

### RC-382 — Sharing a node’s representation is not permission to share all of its dynamic evaluations

**Source:** `1G.md` L122; literal anchor: `Sharing is Explicit`; `1G.md` L40; literal anchor: `Shared Structure`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH SHARING/EXECUTION BOUNDARY; not a release gate.

**Source account.** The ASG and persistent-tree proposals equate common substructure, cache reuse and fewer recomputations in several examples. Some examples explicitly bind a value once; others speak about arbitrary common expression structure.

**Present assessment / proposed reconstruction.** Preserve immutable structural sharing and explicit let-bound reuse. Two occurrences of an effectful/failing computation can have distinct evaluation order, arguments, scope and invocation instances. Common code or syntax does not automatically justify one dynamic result, closure environment or SSA value. Distinguish code cache, semantic query cache and executable value availability.

**Next discriminating work.** Use one explicit shared binding as the positive and two same-shaped observing calls as the negative. Ensure any CSE or memoization claim supplies the applicable observation and placement/dominance argument.

**Prior lineage:** RC-080, RC-134, RC-295, RC-301, RC-341.  
**New reference probes:** No execution claimed for this record.

### RC-383 — Static visitation, dataflow convergence and runtime execution have different traversal contracts

**Source:** `1G.md` L215; literal anchor: `visited: HashSet`; `1G.md` L254; literal anchor: `Execution IS Navigation Too`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH TRAVERSAL-CONTRACT CLARITY; not a release gate.

**Source account.** The Walker promises to visit each node exactly once while preserving evaluation order; the surrounding design includes cycles, recursive definitions, semantic analyses and eventual execution by navigation.

**Present assessment / proposed reconstruction.** Once-per-node traversal is appropriate for some structural passes, not a universal evaluator or fixed-point analysis. Some semantic analyses revisit facts until a declared condition; loops revisit computation dynamically; shared DAG nodes can have many uses. Preserve deterministic scheduling and phase-specific visitation rather than infer all three from one visited set.

**Next discriminating work.** Document each traversal’s subject and stopping rule. Use cyclic components, two incoming uses and a path-conditioned evaluation as separate reference cases.

**Prior lineage:** RC-143, RC-201, RC-235, RC-236, RC-288.  
**New reference probes:** No execution claimed for this record.

### RC-384 — Walker/Navigator unification is reusable infrastructure, not a requirement to collapse authority

**Source:** `1G.md` L240–L248; `1G.md` L254; literal anchor: `UnifiedNavigator`; `1G.md` L286–L289. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH ARCHITECTURAL SIMPLIFICATION OPPORTUNITY; not a release gate.

**Source account.** The conversation oscillates from one universal Navigator to a Walker/Navigator split, back to one filtered engine, and finally to assertions that the split is the only sound architecture. The source contains mutually exclusive endorsements rather than a demonstrated comparative result.

**Present assessment / proposed reconstruction.** The useful responsibilities are ordered program traversal, semantic query, focused edit, and possibly evaluation. They can share access/index machinery while retaining different inputs, permissions, semantics and result guarantees. Neither a physical merger nor a split proves correctness. Restricting edge kinds alone does not enforce all query authority or execution sequencing.

**Next discriminating work.** Preserve both implementation alternatives until a concrete interface establishes useful shared code. Do not replace current graph/phase contracts to satisfy historical unification rhetoric.

**Prior lineage:** RC-144, RC-166, RC-201, RC-285.  
**New reference probes:** No execution claimed for this record.

### RC-385 — Bidirectional feedback can inform a new compilation without leaking physical authority backward

**Source:** `1G.md` L40; literal anchor: `Backward Pass`; `1G.md` L174–L182; `1G.md` L254; literal anchor: `Retroactive Compilation`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH FEEDBACK/PHASE BOUNDARY; not a release gate.

**Source account.** The roadmap proposes semantic-to-parser hints and target/runtime feedback to optimization. One refinement deliberately limits early feedback to diagnostics; later prose escalates to nonlocal edits and time-travel through compiler phases.

**Present assessment / proposed reconstruction.** Retain useful diagnostics, demand-driven queries, profiling and candidate regeneration. Feedback may initiate another checked elaboration or optimization under exact dependencies; it does not rewrite the mathematical meaning of an already published predecessor. Target layout or performance feedback can select realizations within a fixed semantic contract, not define that contract retroactively.

**Next discriminating work.** Begin with phase-specific diagnostic feedback and a reproducible recompile request. Select a larger feedback loop only with explicit invalidation, bounded work, inputs and output typestates.

**Prior lineage:** RC-049, RC-179, RC-199, RC-246, RC-256.  
**New reference probes:** No execution claimed for this record.

### RC-386 — Subtree content addressing is useful only together with the dependencies of the cached result

**Source:** `1G.md` L40; literal anchor: `cryptographic hash`; `1G.md` L215; literal anchor: `Incremental Change`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH INCREMENTAL DESIGN; not a release gate.

**Source account.** A review proposes hashing a subtree when moving upward and skipping all processing on a later compile whenever that subtree’s hash is unchanged. The proposal does not include lexical environment, imports, policies or negative lookup dependencies in the cache account.

**Present assessment / proposed reconstruction.** The same syntax x+1 evaluates differently when its bound x changes. A hash is exact evidence of the hashed bytes, not of omitted interpretation inputs. Reuse syntax parsing by syntax identity where appropriate; reuse semantic products only under their actual dependency relation. Content-addressed storage and dependency-addressed query results can cooperate.

**Next discriminating work.** Retain the immutable source hash and a separate sufficient dependency key or validated support set. Test a changed enclosing binding with unchanged inner syntax and an unchanged inner syntax whose unrelated environment changes.

**Prior lineage:** RC-095, RC-193, RC-196, RC-247, RC-294.  
**New reference probes:** P06.

### RC-387 — A law, executable checker, transformation and accepted application must remain independently meaningful

**Source:** `1G.md` L40; literal anchor: `Law as Function`; `1G.md` L184–L195; `1G.md` L215; literal anchor: `Rewrite Rule Definitions`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH AUTHORITY SEPARATION; not a release gate.

**Source account.** The early discussion unifies laws with zipper functions returning Bool or another zipper, then later restores a declarative law versus rewrite distinction. It repeatedly treats has_law(name,operation) as sufficient to apply a replacement.

**Present assessment / proposed reconstruction.** A common representation can retain each object without making them equivalent. A proposition does not compute its truth by being represented as a function; a checker needs a soundness/coverage contract; a transformer constructs a candidate; an application needs the exact instantiated relation and operational conditions. Unifying their syntax or storage must not let a producer certify itself.

**Next discriminating work.** Expose user-extensible candidate generation and reusable proofs through different capabilities. A true irrelevant law and a deliberately wrong replacement with unchanged tags should not publish an accepted candidate.

**Prior lineage:** RC-012, RC-014, RC-028, RC-085, RC-087, RC-177, RC-211.  
**New reference probes:** No execution claimed for this record.

### RC-388 — An optimization trace does not by itself bind the generated binary to the verified subject

**Source:** `1G.md` L40; literal anchor: `Proof-Carrying Code`; `1G.md` L144; literal anchor: `verify\_compilation`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH EXECUTABLE EVIDENCE BOUNDARY; not a release gate.

**Source account.** The pasted CompiledArtifact contains machine code plus an ASG trace; verify_compilation loops through transformation edges and checks before/after against a law. The code sketch does not inspect the machine-code field or establish code generation and linkage correspondence.

**Present assessment / proposed reconstruction.** Recover the useful auditable compilation history, not its advertised whole-binary guarantee. Even valid optimization steps leave parsing/elaboration, lowering, code generation, runtime/ABI and dependency links to establish. An empty or unchanged trace cannot certify unrelated machine code. Replay needs exact immutable endpoints, operation/model bindings and the intended observation relation.

**Next discriminating work.** Name the claim proved by each certificate and which component checks the emitted artifact binding. The new history-only miniature accepts changed code intentionally, demonstrating the gap rather than executing historical Rust.

**Prior lineage:** RC-086, RC-118, RC-183, RC-264, RC-270.  
**New reference probes:** P10.

### RC-389 — User compiler extensions need candidate capabilities and publication checks, not unrestricted mutation

**Source:** `1G.md` L40; literal anchor: `Metaprogramming Safety`; `1G.md` L40; literal anchor: `MetaCodegen`; `1G.md` L215; literal anchor: `CompilerExtension`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH FUTURE EXTENSION INTERFACE; not a release gate.

**Source account.** The roadmap exposes custom optimizers, code-generation templates, runtime inspection and structure/rewrite registration. The reply claims navigation-only access improves safety even though replace, transform, generate_code and arbitrary callbacks are shown.

**Present assessment / proposed reconstruction.** Preserve the extensibility goal. Read access, candidate construction, validation and publication need distinct authority. A restricted traversal API is not sufficient to prove semantic preservation or bound callback work. A custom code generator is also a new realization provider, not automatically certified by the proof of an earlier rewrite.

**Next discriminating work.** Start with one bounded plugin interface that can propose but not mint a successor. Validate interruption, invalid references, changed semantics and deterministic replay under the selected policy.

**Prior lineage:** RC-079, RC-180, RC-183, RC-232, RC-256, RC-263.  
**New reference probes:** No execution claimed for this record.

### RC-390 — Confluence, commutation, determinism and bounded termination answer different optimizer questions

**Source:** `1G.md` L52–L57; `1G.md` L102; literal anchor: `Diamond Laws`; `1G.md` L110; literal anchor: `Confluence`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH OPTIMIZER POLICY CLARITY; not a release gate.

**Source account.** The reply treats dependence on rewrite order as nonconfluence and therefore unpredictability. A forwarded solution introduces pairwise diamond/commutation claims and a dependency graph, and the next response declares the issue solved.

**Present assessment / proposed reconstruction.** A fixed ordered strategy can be deterministic on a nonconfluent rewrite system; alternative normal forms can still have the same program meaning. A local commutation theorem supports a specific reorder when its applicability survives. Neither a dependency graph nor pairwise commutation alone proves global termination, coverage or optimal cost. Convergence needs a selected relation and work policy.

**Next discriminating work.** Keep deterministic bounded exploration and useful partial-order reductions. Test two same-meaning normal forms plus a semantics-preserving self-loop. Do not require every future optimizer catalogue to be confluent before useful compilation.

**Prior lineage:** RC-034, RC-078, RC-143, RC-248, RC-251, RC-256.  
**New reference probes:** P09.

### RC-391 — Cost-benefit selection must not charge promised benefit as compilation work

**Source:** `1G.md` L59–L64; `1G.md` L102; literal anchor: `Complexity`; `1G.md` L40; literal anchor: `total\_benefit`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH COST/ACCOUNTING INTERFACE; not a release gate.

**Source account.** The roadmap’s selection loop adds a law’s benefit to total_benefit and compares it with Cost::from_millis(100), labeling that a budget. Other passages identify fork cost with max of its branches and promise proof-derived optimization benefit.

**Present assessment / proposed reconstruction.** Compilation work, predicted runtime savings, abstract work/span, allocation and empirical time are different quantities. A large benefit is not a large verification expense. For f after g, f’s work can depend on g’s output size, so an unparameterized compositional size bound can be misleading. Fork’s ideal span requires the relevant schedule; its total work is not generally the maximum.

**Next discriminating work.** Give each cost field a named quantity, units, subject, assumptions and measurement/evidence source. Budget actual or conservatively reserved work independently of ranking estimated gains. Retain symbolic bounds and measured models as complementary.

**Prior lineage:** RC-076, RC-081, RC-149, RC-213, RC-230, RC-234, RC-256.  
**New reference probes:** No execution claimed for this record.

### RC-392 — Fork’s mathematical pairing does not automatically authorize parallel execution

**Source:** `1G.md` L40; literal anchor: `Structural Concurrency`; `1G.md` L102; literal anchor: `fork`; `1G.md` L215; literal anchor: `Concurrency`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH REALIZATION BOUNDARY; PARALLEL IMPLEMENTATION LATER; not a release gate.

**Source account.** Fork is introduced as applying two functions to one input and later promoted to thread/core parallelism based on purity or disjointness. A Concurrent structure specifies parallel and race while the prose says race conditions are inexpressible.

**Present assessment / proposed reconstruction.** Retain pairing as a semantic operation and parallel realization as a separately justified option. Data access, duplication/borrowing, effects, failure/divergence ordering, completion, cancellation and scheduling observations can matter. A race returning whichever result finishes first requires a specified result relation, not a claim of automatic determinism. Parallelism is not needed to make structural combinators useful.

**Next discriminating work.** Provide sequential and permitted parallel realizations of one explicit contract. Do not infer concurrency permission from a Fork node, or equate absence of data races with preservation of every observable outcome.

**Prior lineage:** RC-049, RC-134, RC-139, RC-177, RC-235.  
**New reference probes:** No execution claimed for this record.

### RC-393 — Constant folding cannot declare itself universally valid independently of the arithmetic model

**Source:** `1G.md` L215; literal anchor: `verify: always`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH NUMERIC REALIZATION; not a release gate.

**Source account.** The user-defined ConstantFold example replaces literal addition and uses verify: always on the ground that it is pure computation. The surrounding specification variously gives arbitrary-precision integers and machine-level data atoms.

**Present assessment / proposed reconstruction.** A fold is valid when the host/checker calculation realizes the exact selected source operation and its outcomes. Checked bounded addition can fail where unbounded integer addition returns a value; rational normalization, division domains, resource and diagnostic contracts can add further conditions. Historical arbitrary-precision intent does not change present checked-i64 semantics.

**Next discriminating work.** Use an admitted primitive evaluator and a failing boundary input, not a blanket flag. This is another lineage of the accepted-candidate correspondence rule, not a current compiler defect.

**Prior lineage:** RC-042, RC-177, RC-265, RC-305.  
**New reference probes:** P09.

### RC-394 — Recursion-scheme fusion is a typed homomorphism theorem, not a name-based composition template

**Source:** `1G.md` L40; literal anchor: `CATA\_FUSION`; `1G.md` L215; literal anchor: `List Implementation`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH LIBRARY LAW; LATER EXECUTION; not a release gate.

**Source account.** The optimization inventory states cata(f,cata(g,fix)) can become cata(compose(f,g),fix), without the algebras, source/codomain compatibility or commuting condition needed by an actual fold fusion result.

**Present assessment / proposed reconstruction.** Retain the valuable cata/ana/hylo library direction. For an initial F-algebra, if h is a homomorphism between the selected F-algebras alpha and beta, the valid relation is h after cata(alpha) equals cata(beta). The commuting equation and existence of the initial algebra carry the proof, not the displayed nesting alone. Executable fusion additionally needs the selected effect/failure/usage observations.

**Next discriminating work.** Prefer one source-located algebra-homomorphism example, such as a fold result mapped through an established homomorphism. Do not require broad recursion-scheme implementation merely to preserve the theorem shape.

**Prior lineage:** RC-126, RC-177, RC-206, RC-211, RC-259, RC-286.  
**New reference probes:** No execution claimed for this record.

### RC-395 — Storage is an implementation concern, but resource-use obligations need not be erased from meaning

**Source:** `1G.md` L215; literal anchor: `Memory Model`; `1G.md` L266; literal anchor: `Memory management`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH RESOURCE/REPRESENTATION CLARITY; not a release gate.

**Source account.** The plan says memory is not a semantic concern while simultaneously listing Immutable, Linear and Persistent as memory semantics. Reviews alternate among garbage collection, ARC and whole-program zero-overhead reclamation without a supplied implementation contract.

**Present assessment / proposed reconstruction.** Separate value meaning and target layout from observable resource obligations and admitted failures. Linear usage is not the same property as immutable storage or structural persistence. A chosen collector or reference-counting runtime does not establish cleanup authority, and a dataflow graph does not by itself prove optimal allocation.

**Next discriminating work.** Preserve the current semantic-before-physical direction. Treat historical runtime mechanisms as alternatives/source leads, not proof that one must replace the existing runtime or that safety is cost-free.

**Prior lineage:** RC-049, RC-139, RC-295.  
**New reference probes:** No execution claimed for this record.

### RC-396 — Exhaustive matching is not total correctness, but totality was an explicit aspiration rather than a mistake to forget

**Source:** `1G.md` L215; literal anchor: `Totality by Construction`; `1G.md` L266; literal anchor: `Error Handling and FFI`; `1G.md` L276; literal anchor: `Totality`; `1G.md` L298; literal anchor: `Exhaustiveness`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH USER GUARANTEE PRECISION; not a release gate.

**Source account.** The draft first claims no runtime error handling and total functions, then the critique proposes narrowing the initial guarantee to exhaustive matching. The quoted divide example explicitly checks zero but the overall system has recursion, FFI and resource questions.

**Present assessment / proposed reconstruction.** Preserve the stronger aspiration as a separately scoped capability while recording the narrower historical preview choice. Exhaustiveness does not prove termination, operation-domain safety or successful external calls. Conversely, a totality theorem does not need to be conflated with arbitrary dependent syntax. A complete execution/failure contract is more useful than the slogan “if it compiles it is mathematically correct.”

**Next discriminating work.** Explain which property each selected boundary proves. Keep runtime recovery, mathematical partiality, nontermination, implementation defect and environmental failure distinguishable; do not restore the historical universal no-failure claim.

**Prior lineage:** RC-013, RC-014, RC-139, RC-235.  
**New reference probes:** No execution claimed for this record.

### RC-397 — The owner’s strategy-versus-behavior question must survive the later execution-as-navigation enthusiasm

**Source:** `1G.md` L254; literal anchor: `These settings would only affect`; `1G.md` L254; literal anchor: `Execution Strategy COULD Vary`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** QUOTED_OWNER_QUESTION + CONFLICTING_ASSISTANT_ANSWERS.  
**Design-capture priority:** HIGH DIRECT_OWNER_SEMANTIC CONCERN; not a release gate.

**Source account.** The quoted exchange has the owner ask whether compiler settings change program behavior. The reply first promises identical behavior for quick/release strategies, then declares that execution itself may be eager, lazy, speculative or memoized and that the compiler/runtime distinction disappears.

**Present assessment / proposed reconstruction.** Preserve the owner’s original separation. A runtime or compiler policy can vary only within the selected language observation contract. Skipping an unused failing or divergent expression changes strict semantics; eager/lazy selection is not automatically a cost-only flag. Backend sharing can support several explicitly distinct profiles, not an unannounced semantic change.

**Next discriminating work.** Use the strict unused-overflow expression as a discriminator. Reintroduce any interpreter, adaptive runtime or alternative evaluation mode only with its exact relation to the selected source semantics.

**Prior lineage:** RC-134, RC-177, RC-233, RC-235, RC-270.  
**New reference probes:** P09.

### RC-398 — AOT, interpretation and JIT are complementary delivery paths with distinct external contracts

**Source:** `Old TSP.md` L37–L42; `2G.md` L7; literal anchor: `AOT Compiler`; `1G.md` L266; literal anchor: `Code Generation and FFI`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH DOWNSTREAM RECOVERY; not a release gate.

**Source account.** Old TSP requires C-compatible shared libraries; 2G’s architecture explicitly emits native code and offers a living JIT service; 1G briefly erases machine code from the model, before another critique restores binary artifacts, FFI and ABI requirements.

**Present assessment / proposed reconstruction.** The contradictory narrative is historical lineage, not evidence that native output was intentionally abandoned forever. Preserve independent source-to-binary, exported-library, interpreter and JIT contracts where selected. A common semantic graph can support them without requiring all deployments to ship a compiler or query MG at runtime.

**Next discriminating work.** Keep AOT/runtime files on the source-recovery list and bind later completion claims to the exact backend and executable consumer. No AOT gate is advanced by this source history.

**Prior lineage:** RC-112, RC-118, RC-135, RC-187, RC-276.  
**New reference probes:** No execution claimed for this record.

### RC-399 — Modules can expose mathematical interfaces without making namespace algebra identical to theory algebra

**Source:** `1G.md` L215; literal anchor: `Structures ARE Modules`; `1G.md` L266; literal anchor: `Name Collisions`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH MODULE/SELECTION CONTRACT; not a release gate.

**Source account.** The specification unifies files, folders, structures, modules and first-class values, proposes semantic imports such as any Monoid, and uses addition/subtraction as module operations as well as theory/carrier operations.

**Present assessment / proposed reconstruction.** Preserve semantic imports and composable interfaces as capabilities to design. Namespace membership, a theory presentation, a concrete model and a runtime module value have different formation and selection obligations. Multiple eligible models require the selected resolution policy, not arbitrary first-match behavior. Removing exports does not remove private dependencies needed to justify retained exports.

**Next discriminating work.** Develop a small explicit module projection and model selection before broad module algebra. Distinguish package topology from mathematical inheritance, and pin names/versions/dependencies for imported claims.

**Prior lineage:** RC-084, RC-116, RC-125, RC-144, RC-194, RC-196.  
**New reference probes:** No execution claimed for this record.

### RC-400 — Proof-carrying data is a distinct application with a small, input-bound admission surface

**Source:** `1G.md` L77–L82; `1G.md` L102; literal anchor: `Proof-Carrying Data`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH DISTINCT APPLICATION; IMPLEMENTATION LATER; not a release gate.

**Source account.** The review proposes a RedBlackTree shipped with evidence of balance and ordering, checked by the receiver before use. It is explicitly an application to data from an untrusted source rather than only proof-carrying compilation.

**Present assessment / proposed reconstruction.** Preserve this as a useful later application. The claim binds the exact decoded data, comparator/order, representation and checker assumptions. Mathematical well-formedness does not establish sender authenticity, wire integrity, or safe parsing by itself. Checking must not execute untrusted proof code or rely on the producer’s label. A compact proof may help, but a direct efficient validator can also be the best admitted interface.

**Next discriminating work.** Use one finite immutable collection, a positive validated payload, changed data with old evidence, and an incompatible comparator. Keep proof format and wire format independently selected; no runtime proof object is required for ordinary code that never requests this service.

**Prior lineage:** RC-128, RC-183, RC-217.  
**New reference probes:** No execution claimed for this record.

### RC-401 — Semantic delta modules are a distribution experiment, not automatic compression or binary correctness

**Source:** `1G.md` L84–L89; `1G.md` L102; literal anchor: `Semantic Compression`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** LATER APPLICATION; CAPTURE BASE/REPLAY IDENTITY; not a release gate.

**Source account.** The proposal distributes a base AST plus verified traversals and lets a loader replay/JIT the result, including updates as new traversals rather than a whole binary.

**Present assessment / proposed reconstruction.** Recover a versioned semantic-delta/package capability. A smaller delta is relative to a particular retained base and dependency set; replay costs, codegen availability, evidence size and final executable checks matter. A trace can be larger than its result, and a loader needs the exact selected semantics. This format can disclose substantial implementation information, unlike a binary-only preview.

**Next discriminating work.** Compare full artifact and base-plus-delta delivery on a fixed example, measuring all bytes and replay work and rejecting a wrong base. Keep this optional research/distribution mechanism inside the private disclosure boundary unless explicitly selected.

**Prior lineage:** RC-179, RC-180, RC-183, RC-199, RC-264, RC-270.  
**New reference probes:** No execution claimed for this record.

### RC-402 — Compilation history navigation and runtime time travel are different tools

**Source:** `1G.md` L215; literal anchor: `Decompilation Modes`; `1G.md` L215; literal anchor: `Time-Travel Debugging`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH TOOLING APPLICATION; not a release gate.

**Source account.** The source proposes original/current/stepwise decompilation, source maps and explanations of law applications, calling optimization-stage navigation time-travel debugging.

**Present assessment / proposed reconstruction.** Preserve the useful structural debugger and rationale view. Reconstructing original source needs retained original information or an admitted source mapping; noninjective optimizations cannot be inverted from final code alone. Showing intermediate compilation states is not rollback of executed I/O, resource consumption or arbitrary runtime state. Many-to-many source/graph correspondence may be necessary.

**Next discriminating work.** Start with exact retained snapshots and source-origin relationships plus a truthful explanation of one accepted change. Keep runtime replay as a separately selected product.

**Prior lineage:** RC-089, RC-091, RC-179, RC-183, RC-270, RC-338.  
**New reference probes:** No execution claimed for this record.

### RC-403 — Declarative primitive descriptions can drive documentation and diagnostics without making registration proof

**Source:** `1G.md` L40; literal anchor: `PrimitiveDef`; `1G.md` L40; literal anchor: `registered\_traversals`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** NORMAL TOOLING/MAINTENANCE OPPORTUNITY; not a release gate.

**Source account.** The review proposes each primitive registering a structural pattern, semantic rules, documentation and optimization traversals. This is intended to avoid one unmaintainable classifier and generate better hints and documentation.

**Present assessment / proposed reconstruction.** Preserve a single authoritative description of supported surface forms and their diagnostic expectations. Registration must still handle overlap, ambiguity, binding and priority deterministically. A linked transformation is a candidate whose semantic/operational proof is independent of the fact that the primitive registered it.

**Next discriminating work.** Generate one reader-facing reference and one parser/diagnostic test from a pinned description. Test ambiguous registered patterns and an unsupported expansion before extending the registry.

**Prior lineage:** RC-084, RC-188, RC-190, RC-211, RC-304.  
**New reference probes:** No execution claimed for this record.

### RC-404 — Bootstrap the library and compiler in explicit stages without letting recognition certify itself

**Source:** `1G.md` L66–L71; `1G.md` L235–L238; `1G.md` L254; literal anchor: `bootstrap\_mastergraph`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH BOOTSTRAP/IMPORT ACCOUNT; not a release gate.

**Source account.** The discussion repeatedly proposes a small Rust stage, compilation of foundational library definitions, a richer Navigator, and eventual self-hosting. Category, Semigroup and Fix are the hardcoded seed in one sketch.

**Present assessment / proposed reconstruction.** Recover the staged dependency graph, not the assertion that a few names settle bootstrap consistency. Formation/checker primitives, library declarations, library realization and compiled compiler products have distinct trust roles. Compiling a definition using a declared seed is not independent proof of all its laws. A completed stage should identify the exact output used by the next stage.

**Next discriminating work.** Preserve practical bootstrap milestones and later source evidence. Do not require self-hosting, a global corpus, or the full research engine before an independently usable native preview.

**Prior lineage:** RC-050, RC-187, RC-203, RC-264, RC-275, RC-350.  
**New reference probes:** No execution claimed for this record.

### RC-405 — Small code targets and repeated final-blueprint endorsements are not evidence of reduced semantic complexity

**Source:** `1G.md` L40; literal anchor: `Core Compiler`; `1G.md` L197–L201; `1G.md` L276; literal anchor: `The Verdict`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** PROCESS/ARCHITECTURAL SCOPE; not a release gate.

**Source account.** The plan advertises a sub-300-line parser, roughly 3000-line compiler and a twelve-week complete rewrite; several reviewers call successive incompatible versions definitive before later identifying core contradictions.

**Present assessment / proposed reconstruction.** Retain minimal mechanisms and readable specifications as goals. Moving parsing work to classification, semantic interpretation, a database or a runtime does not make it disappear. Smaller trusted and untrusted components are different measures. A phase timeline or repeated praise is not implementation evidence, and rejecting one merged draft does not prove every alternative design unsound.

**Next discriminating work.** Track exact capability, responsibility and integrated consumer instead of headline line counts. Preserve revisions and the actual owner choices; avoid another whole-architecture rewrite justified only by unification rhetoric.

**Prior lineage:** RC-027, RC-050, RC-082, RC-090, RC-175, RC-187, RC-272.  
**New reference probes:** No execution claimed for this record.


# 42. Constructive reconstructions and recovered application directions

Everything in this section marked **present reconstruction** is a newly stated argument or experiment based on an identified source question. It is not silently attributed to the historical dialogue and is not claimed as a novel mathematical discovery. Historical descriptions and future implementation proposals remain separate from the exact finite experiments.

## 42.1 Preserve the exact-first flagship plan and its useful controller surface

**Historical basis:** Old TSP L114–152; RC-353–356. The owner’s plan is to establish an exact solver and improve its controller/toolkit, then build the richer anytime meta-algorithm. Finsler distances, speeds and angles are proposed sources of useful information, with exactness and actual performance retained. The response adds unsupported claims of inevitable superiority and a supposed lack of geometric capability in Concorde.

**External check:** Concorde’s own site describes a symmetric-TSP code and a substantial callable library. Its official companion material describes geometric bounds, cutting planes, a heuristic incumbent and branch-and-bound. Thus geometry is not, by itself, a capability absent from the baseline. A meaningful advance must identify a genuinely different analysis, cut, representation, ordering or controller and demonstrate what it changes. The asymmetric/Finsler extension also needs an exact input/solver relationship; it cannot be assumed from Concorde’s name. See EARLY-EXT-01–03.

**Proposed useful first experiment:** expose a real exact reference solver’s states and a small menu of actions: branch choice, cut proposal, incumbent improvement, structural analysis or stopping a costly optional analysis. Keep the underlying feasible problem and valid bound calculations fixed. Compare the new controller with the same engine’s baseline policy under a declared workload and total cost. A small solver or a callable existing solver can supply a reference before a complete Loom port; this is a present sequencing alternative, not a reinterpretation of the historical “implement Concorde” instruction.

A solver can already publish completed feasible incumbents and justified bounds during an unfinished exact search. That is compatible with the later broad anytime product being a larger orchestration goal, not proof that the owner’s two stages were meaningless. Keep best known solution progress separate from progress in certifying it. No current Foundation or W2 deliverable is made dependent on this project.

## 42.2 A geometric cut proposal needs a claim about tours, not merely a picture

**Historical basis:** Old TSP L129–140; RC-355.

For a globally valid tour inequality, the required statement is that every original feasible tour satisfies the inequality. A branch-local cut can instead be conditional on that branch. A restriction that retains some optimum is a third statement; a heuristic proposal is a fourth.

**Present finite control.** At the four corners of a 3-by-4 Euclidean rectangle, both diagonals can occur in a legal Hamiltonian tour. The tours using both diagonals cost either 16 or 18; the perimeter optimum is 14. Therefore the inequality

\[
x_{02}+x_{13}\le 1
\]

is not valid for every legal tour, even though it preserves the optima of this exact four-point instance. The new P01 checks all oriented tours rooted at one vertex. This does not establish a general theorem for arbitrary embeddings or for rounded distances.

On the same labelled vertices, assign cost 1 to the edges of the crossing cycle `0–2–1–3–0` and cost 9 to the other two edges. Its optimum is 4 and every optimum uses both diagonals. Reusing the picture-based exclusion would now remove the original optimum.

The positive direction remains substantial: geometry can propose a valid cut, expose an exchange/dominance argument, construct a feasible incumbent, or provide a lower-bound surrogate. The consumer checks the appropriate relationship. A candidate-generation mechanism need not itself be trusted as a theorem prover.

P01 also checks a genuine subtour inequality against all 120 oriented six-vertex tours. Two disjoint triangles satisfy the degree-two equations but violate the cut requiring at least two edges across the chosen three-vertex boundary. Removing that relaxation point does not change any coefficient of the original distance table. No LP solver was executed in this probe.

## 42.3 Reweighting can change a structural classification while preserving every fixed-length tour’s ordering

**Historical motivation:** Old TSP L156–237 asks how search refinements can expose more useful geometry. The following is a **present reconstruction**, not a claim that the source already contained this transformation.

Take a complete undirected instance on \(n\ge3\) distinct vertices, with exact finite positive symmetric edge costs \(c_{ij}\), zero diagonal, and ordinary Hamiltonian cycles. Choose

\[
K\ge\max\left(0,\max_{i,j,k\ \mathrm{distinct}}(c_{ik}-c_{ij}-c_{jk})\right).
\]

Set

\[
c'_{ii}=0,\qquad c'_{ij}=c_{ij}+K\quad(i\ne j).
\]

For distinct vertices,

\[
c'_{ik}\le c'_{ij}+c'_{jk}
\]

is exactly the condition \(c_{ik}-c_{ij}-c_{jk}\le K\). Positivity and symmetry are retained, so this is a metric instance under these assumptions. If a broader input permits zero costs between distinct vertices, choose an additional positive offset when strict separation is required. Missing edges or infinite costs are outside this construction as stated.

Every Hamiltonian cycle uses exactly \(n\) edges, hence

\[
C_{c'}(T)=C_c(T)+nK.
\]

All tour orderings and the set of optimum tours are preserved. An optimal value is recovered by subtracting \(nK\). This is not an isometric embedding of the original edge costs, and the original table remains nonmetric if it was nonmetric before.

There is a useful generalization. Reweight undirected edges by

\[
c'_{ij}=c_{ij}+u_i+u_j.
\]

Each tour uses degree two at each vertex, so its objective shifts by \(2\sum_i u_i\). The cost change lies in a direction fixed by the tour’s degree equalities. This is a relationship to retain in a future representation-search catalogue, not a claim that arbitrary reweightings preserve the problem.

### Exact optimization and approximation ratios separate

For the crossing-cycle cost table above, \(K=7\). The original optimum 4 becomes 32. Another tour of cost 20 becomes 48. Its shifted ratio is \(48/32=3/2\), while its original ratio is \(20/4=5\). This is a witness about the guarantee a translated tour can satisfy, not a run of a 3/2-approximation algorithm.

In general, \(C'\le\alpha\operatorname{OPT}'\) implies

\[
C\le\alpha\operatorname{OPT}+(\alpha-1)nK,
\]

not necessarily \(C\le\alpha\operatorname{OPT}\).

Moreover, any degree-two fractional solution satisfies \(\sum_e x_e=n\), so its LP objective shifts by the same \(nK\). Under the same feasible LP region, the minimizers and absolute primal/relaxation gap are unchanged. A new Metric label is therefore not proof of stronger branch-and-cut bounds or a speedup. Structural applicability and performance still need separate assessment.

P02 checks 4,096 positive symmetric four-vertex tables (2,066 initially nonmetric), 24,576 tour-objective translations, and 4,096 rational degree-two fractional controls. These finite checks accompany the general equalities; they do not replace them or establish large-instance performance.

## 42.4 Useful geometry can be exact, approximate or one-sided

**Historical basis:** Old TSP’s hierarchy and higher-dimensional discussion, RC-357–358.

For a finite metric \(d\) on vertices \(v_1,\ldots,v_n\), define the distance-coordinate map

\[
\Phi(v)=(d(v,v_1),\ldots,d(v,v_n)).
\]

Triangle inequality gives

\[
|d(x,v_i)-d(y,v_i)|\le d(x,y).
\]

At the coordinate for \(v_i=y\), equality holds. Consequently

\[
\|\Phi(x)-\Phi(y)\|_\infty=d(x,y).
\]

This is an exact maximum-norm representation. It is not automatically Euclidean or a smooth/strongly convex Finsler realization, and storing \(n\) coordinates may have substantial cost. A smaller landmark subset gives a lower distance bound, not necessarily equality. Its value depends on the consumer’s requested guarantee.

The four-cycle shortest-path metric has an exact representation this way but cannot be embedded isometrically into Euclidean space in any dimension. Two opposite vertices are distance 2 apart, and both of the other vertices would have to be their unique Euclidean midpoint; those two vertices are themselves distance 2 apart. P03 also supplies the equivalent negative Gram quadratic form of -4 using exact rational arithmetic.

**One-sided positive.** Original costs `c01=1`, `c12=1`, `c02=9` violate triangle inequality. Place the three vertices at positions 0, 1 and 2 on a line. The line distances \(g\) satisfy \(g_{ij}\le c_{ij}\). Therefore every tour’s geometric cost is no larger, and \(\operatorname{OPT}_g\le\operatorname{OPT}_c\). P03 obtains 4 and 11 respectively. Geometry supplies a justified lower-bound problem even though the original is nonmetric.

For conventional nonreversible Finsler geometry, the length-derived forward distance can be asymmetric, while concatenating paths still supplies its directed triangle relationship. Local tangent norms, chosen-path travel costs, shortest-path distances and arbitrary finite cost tables must be named separately. The external primary sources in EARLY-EXT-04 support that terminology; they do not provide an already imported Loom representation.

The consequence is a **portfolio of checked relationships**, not a replacement of direct structure recognition or of the owner’s Finsler research interest.

## 42.5 The farthest-anchor idea has an exact path-table reference

**Historical basis:** Old TSP L257–285; RC-359–360.

Fix distinct anchors \(a,z\), and write \(R=V\setminus\{a,z\}\). Let \(H_{a,z}(S)\) be the minimum cost of an a-to-z path whose internal vertices are exactly \(S\), each visited once. An unavailable path has an explicit no-path result; no finite cost is invented for it. Then

\[
\operatorname{OPT}=\min_{S\subseteq R}\left(H_{a,z}(S)+H_{z,a}(R\setminus S)\right).
\]

Every Hamiltonian cycle splits at the two anchors, and every pair of such complementary paths concatenates to a Hamiltonian cycle. The direction of the second path matters for asymmetric costs. Empty internal sets are permitted as direct anchor edges when present.

The reference is exact because it retains **all** relevant partitions and path states, not because its chosen anchor is farthest or its partition is balanced. In the six-cycle metric, with anchors 0 and 3, the balanced sets `{1,2}` and `{4,5}` yield total 6. The equally balanced sets `{1,4}` and `{2,5}` yield 10. P04 checks exact optimum recovery for all 30 ordered anchor pairs of that instance and all 20 pairs of a separate directed five-vertex instance.

A fixed geometrically selected partition can still build a useful incumbent. A recursive method may later justify a smaller sufficient boundary or pruning criterion. None requires claiming that one fixed bisection captures every optimum. The size and maintenance of the retained state interface are part of the computation cost.

**Rerooting:** rotating a fixed static closed directed tour preserves its edge sequence cyclically; reversing it may change the edges and cost. P05 gives rotation costs 3,3,3 and reverse cost 15. A deterministic nearest-neighbor illustration on one symmetric instance gives costs 4,5,5,4 for different starts. This is not a measurement of the owner’s farthest-point algorithm. It illustrates the distinction between an invariant optimization problem and a start-sensitive search procedure.

A useful anchor score can eventually consider balance, boundary-state size, compatibility, available structure and actual bound quality, rather than only a 50/50 count. Those are proposals to compare, not recovered performance findings.

## 42.6 Other early application candidates are concrete enough to preserve

The supplied sources support a broader application portfolio, although Old TSP itself chiefly concerns TSP and testing. Do not attribute the following entire list to its missing Canvas summary.

| Candidate | Actual source | First bounded demonstration proposed here | What is not implied |
|---|---|---|---|
| Exact TSP controller/toolkit | Old TSP L114–152 | A real exact baseline plus one useful checked contribution | Guaranteed superiority, arbitrary Finsler fit, or current preview requirement |
| Representation-independent data-processing recipes | 2G L7, L30–37 | One pure recipe over two collection/process realizations, then an early-stop discriminator | Unqualified eager/lazy/parallel equivalence |
| Mathematical navigation and structural edit tools | 1G L40, L215 | Explain one exact dependency and publish one separately checked edit | One universal engine or automatic preservation of every proof |
| Proof-carrying data | 1G L77–82 | Validate one exact immutable collection and reject mismatched data/comparator | Authentication, safe parsing or all program correctness from a proof tag |
| Semantic delta modules | 1G L84–89 | Apply an exact delta to a pinned base, check result and measure complete distribution cost | Automatic compression or suitability for a private binary release |
| Living Compiler service | 2G L7, L39–45 | Generate, check, compile and invoke one callable with explicit lifetime | Mandatory runtime compiler, implicit global model mutation or loss of AOT |

A promising ordinary-library demonstration need not wait for a full TSP engine. That is a current recommendation about incremental demonstration, not a change to the original flagship order or an instruction to change the release plan.

### Algorithmic recipes and process contracts

The source explicitly invokes transducers. A recipe describes reusable processing; its realization still has a process contract. The official Clojure reference makes initialization, stepping, completion, early termination and per-process state explicit (EARLY-EXT-05). Loom need not copy that exact interface, but it should not erase those responsibilities.

P07 fixes one interpretation of the displayed mathematical pipeline: square, increment, then retain even outputs. Eager and elementwise executions produce `[2,2,10]` on inputs `[-2,-1,0,1,2,3]`. This is a stipulated reference order, not proof that historical Loom’s quoted composition syntax implemented it.

A second, new recipe stops after one checked increment. On bounded inputs `[0,3]` in `[-4,3]`, the demand-limited process returns 1 without examining 3; eagerly materializing both increments overflows. The purpose is not to introduce lazy language semantics. It shows that an explicitly demand-limited library consumer cannot be replaced by a different evaluation contract merely because the recipe’s mathematical element function is the same.

### Stable libraries as amortized reasoning

The 2G correction is a useful product criterion: everyday use of an established library should not require users to restate the same proof. Exact operations, models, assumptions and reusable realization contracts can carry that work. The caller still supplies its actual-use conditions and the compiler still performs its mandatory checks. New reasoning should have a clear consumer: an otherwise unavailable method, a necessary correctness obligation or an explicitly requested explanation/discovery task.

This is compatible with incomplete recognizers, runtime facts and optional exploratory search. It is not a claim that arbitrary applications of correct libraries satisfy unstated user intentions or that failure to prove a required premise authorizes its use.

## 42.7 Preserve the shared navigation insight without repeating the unification cycle

**Historical basis:** 1G L40, L122–140, L215–254, L276–305; RC-379–389, RC-397–399.

The source goes through three different proposals: a tree zipper and semantic graph; an everything-ASG and universal Navigator; then a separate program graph, knowledge graphs and context bridge. A later unification briefly declares the Navigator to be the runtime and eliminates machine code from the explanation. All receive strong endorsements before another review rejects the merged narrative.

The constructive invariant is not the number of graphs or helper types. It is the distinction between **what is being traversed, what the traversal may change, what question it answers, and what the output authorizes**.

Common storage and query infrastructure can coexist with distinct phase products. Semantic feedback can initiate a newly checked candidate without leaking layout or performance policy backward into mathematical meaning. Navigation can identify a focus; a change can produce a candidate; checking can establish the required relation; publication can supply an accepted result to the actual consumer. A user edit need not promise the same postcondition as an optimizer.

Two concrete source sketches demonstrate why representation details matter. The content-addressed subtree proposal omits interpretation dependencies; P06 evaluates identical `x+1` syntax to 3 and 10 under different bindings. The unindexed producer-edge sketch loses argument roles: the same producer set yields `a-b=2` or `b-a=-2`. The historical implementations might contain additional fields; this is a boundary requirement exposed by their displayed sketches, not a live-code finding.

The same caution applies to proof traces. P10 models the displayed history-only validator and shows unchanged valid history alongside a changed emitted result. To certify the executable, the absent bridge must be established; nothing about the usefulness of a history viewer is denied.

## 42.8 A smaller foundation should remove duplication, not necessary distinctions

**Historical basis:** 1G’s primitive lists, Sort/Fix proposals and structural algebra; RC-371–378, RC-387, RC-394.

Three early conflations deserve explicit lineage in the current design account:

* A theory Sort names a mathematical role; a universe level controls formation in a logic; a dependent family varies with an index. None is merely a different spelling of the others.
* An initial-algebra fixed point, a computation’s recursive fixed point and a productive infinite observation structure are not interchangeable under one `Fix` label.
* A law’s statement, its proof, a checker implementing an admitted method and a transformer using it can share representations without sharing authority.

For theory conjunction over the same exact signature, model satisfaction of both theories means satisfying both collections of required clauses. P08’s unary example demonstrates the cost of intersecting distinct law lists: it admits all 27 functions instead of the one model satisfying both idempotence and involution. General mixed-signature composition still needs explicit identifications; this miniature does not select a complete construction calculus.

There is also a positive fold-fusion shape. Given an initial F-algebra and algebras alpha and beta, a map h satisfying

\[
h\circ\alpha=\beta\circ F(h)
\]

is an algebra homomorphism. Then both \(h\circ\operatorname{cata}(\alpha)\) and \(\operatorname{cata}(\beta)\) are homomorphisms from the initial algebra to beta, hence agree by uniqueness. This is the relevant theorem, not an untyped `cata(f,cata(g,x))` textual replacement. EARLY-EXT-07 provides a primary implementation-description comparison; its broader code and open proofs were not validated here. Executable use still needs its observation and usage correspondence.

The current primitive-tier and mandatory-phase work already offers homes for these distinctions. Their historical origin does not justify rebuilding the foundation again.

# 43. Cross-source lineage and present priority

| Early source mechanism | Later recovered connection | Recommended disposition now |
|---|---|---|
| Exact baseline plus an improved TSP controller | GB incumbents/bounds; Bertram in-process transfer rather than quality multipliers | Keep as a concrete research application; test one real contribution before a universal controller |
| Finsler/geometry analysis guided by metrics | SRE applicability, multiple interpretations and checked reformulations | Preserve direct fit, useful restrictions, bounds and exact reductions side by side |
| Move anchor, split outward/return paths | Hermit complete boundary tables | Add the exact path decomposition and balanced-partition control to research lineage |
| Stable libraries with low user proof burden | Modular evidence, algorithm-bearing libraries, scoped witnesses | Give the user-origin correction prominent explanatory status |
| Transformation recipes independent of containers | Lawful views and staged specialization | Develop one ordinary library example rather than making TSP the only demonstration |
| Zipper/Navigator, phases and source breadcrumbs | Proof-aware editing, accepted change, dependency-sensitive refresh | Share responsibility vocabulary; do not mandate one IR, store or traversal implementation |
| Laws as functions and traces as proofs | Distinct statement/checker/realization/correspondence products | Preserve the useful interfaces, reject self-certification |
| Hash-addressed subtrees | Dependency-sensitive caching and absence dependencies | Require sufficient interpretation inputs for each reused result |
| Mathematical and strategic primitive split | Existing primitive-restoration tiers | Record coverage before proposing new primitive commitments |
| Proof-carrying data and semantic delta modules | Runtime witness and checked-edit/publication concepts | Preserve as separately selectable applications and disclosure choices |
| Living Compiler and restored ABI concern | JIT, AOT, library outputs and callable lifetimes | Keep delivery modes distinct and source-bound |

**Highest-value additions to the design account:** the original proof-burden correction; the exact TSP controller scope; the cut-versus-optimality-preservation distinction; the anchor/path boundary result; explicit library recipes/process contracts; and the distinct Sort/Fix meanings. Many underlying obligations are already represented in the current target. Record historical lineage and new discriminators rather than duplicating normative rules or opening an ADR for every entry.

The research ideas should not be converted into new W1/W2 gates merely because they motivate a future API. A near-term blocker needs a concrete demonstration that an impending identity/representation choice would lose required information, plus an explicit owning decision. This recovery pass did not inspect a current checkout or authorize such a decision.

# 44. Source-recovery leads and unresolved evidence

1. **Old TSP Canvas material.** “Loom: Design Details, Rationale & Future Directions,” the early requested TSP meta-algorithm summary, and the final requested TSP vision document. Their bodies are not in this export.
2. **The missing 1G Canvas postimages.** The responses at L205–211 and L266–272 claim updates but do not include the updated artifacts. The later pasted documents remain their own available subjects.
3. **LAGIF and the original property/instance importer.** 2G reports mathematical libraries, dependent sorts and complete Finsler/geodesic support. Find exact definitions, generators, implementation bodies and admitted checking before assigning implementation status.
4. **Early interpreter/ASG field definitions.** The displayed graph lacks enough port and phase detail to validate execution. Seek actual source rather than infer its absence from a schematic enum.
5. **User-defined optimizer and emitted-artifact bridge.** Determine which concrete checker was meant by `law.verify` and whether the machine-code field was ever bound to its source derivation.
6. **The original transducer-style library APIs.** Recover construction state, reducing functions, early termination, completion and realized input/output contexts if code exists.

The exported material does not establish “first ever” invention dates, a completed Concorde port, a compiled universe checker, executable Finsler manifolds, a finished self-hosted compiler, or a sound universal optimizer. None is declared impossible or absent from all later code. These are exact-source questions left open.

# 45. Narrow external checks

External sources were used only to check specific technical comparisons. They do not overwrite the historical record or become current Loom authority. No external proof assistant, solver, package or compiler was executed.

| ID | Primary source | Used for | Limit |
|---|---|---|---|
| EARLY-EXT-01 | Concorde official home: `https://math.uwaterloo.ca/tsp/concorde/` | Symmetric-TSP scope, callable library and stated source-use conditions | No Concorde benchmark or implementation audit |
| EARLY-EXT-02 | Concorde official README: `https://math.uwaterloo.ca/tsp/concorde/DOC/README.html` | Distinct exact solver, Linkern, edge generation and LP dependency | Historical release documentation, not a current-platform deployment test |
| EARLY-EXT-03 | William Cook’s official TSP app explanation: `https://www.math.uwaterloo.ca/tsp/app/encounter.html`; `https://www.math.uwaterloo.ca/tsp/iphone/about.html` | Existing geometric bounds, valid cuts, heuristic incumbent and branch-and-bound | Does not establish the performance or novelty of a proposed Loom improvement |
| EARLY-EXT-04 | Javaloyes, Lichtenfelz and Piccione, *Almost isometries of non-reversible metrics with applications to stationary spacetimes*: `https://arxiv.org/abs/1205.4539`; Daniilidis, Jaramillo and Venegas, *Smooth semi-Lipschitz functions and almost isometries between Finsler manifolds*: `https://doi.org/10.1016/J.JFA.2020.108662` | Nonreversible Finsler/quasi-metric distinction and exact distance relationships | No universal finite-data Finsler fitting method; no implementation imported |
| EARLY-EXT-05 | Clojure official transducer reference: `https://clojure.org/reference/transducers` | Context-independent recipes with explicit process, completion, early termination and state contracts | Loom syntax/order and runtime capabilities remain separately selected |
| EARLY-EXT-06 | Lean official universe reference: `https://lean-lang.org/doc/reference/latest/The-Type-System/Universes/` | A universe requires formation/instantiation rules; `Sort` there is not a Loom theory role | No transplant of Lean’s logic or claim that historical Loom implements it |
| EARLY-EXT-07 | Author-maintained RecursionSchemes documentation: `https://alipson.me/projects/recursion-scheme-zoo/index` | Explicit algebra-homomorphism cata-fusion signature and distinction between initial/terminal constructions | The page explicitly reports some deferred proofs elsewhere; no whole-library certification or Lean run |

The isolated word **orthoduction** appears in 1G’s confluence discussion. The source does not define an independent calculus for it, and a targeted search did not supply an authoritative definition for the claimed use. It is retained as historical vocabulary, not silently substituted for confluence, orthogonality or commutation.

# 46. Ten new reference probes

These are **new exact finite mathematical/contract illustrations**, not recovered Loom implementations, not compiler conformance and not performance benchmarks. Python integers and `fractions.Fraction` avoid floating-point comparison. Each final run executes the same supplied script, and both final result files match byte-for-byte.

| Probe | Claim exercised |
|---|---|
| P01 | A globally valid cut differs from an optimum-preserving restriction; one genuine subtour control |
| P02 | Uniform/degree-potential objective translation; metricization; loss of approximation-ratio transport |
| P03 | Exact maximum-norm metric representation, non-Euclidean control, and geometric lower envelope |
| P04 | Exact two-path decomposition with all subsets; fixed balanced partition loses optimality |
| P05 | Closed-tour rotation versus reversal; one start-sensitive heuristic |
| P06 | Syntax-only cache and unindexed operand encoding lose interpretation information |
| P07 | Pure recipe agreement and an early-stop versus eager-overflow distinction |
| P08 | Same-signature theory conjunction and nonzero-carrier closure |
| P09 | Determinism, nonconfluence, termination and strictness are different properties |
| P10 | History-only certification, incomplete metamorphic testing, and state-only idempotence |

**Probe development correction:** an initial assertion incorrectly required every rectangle tour using both diagonals to cost 18. Enumeration found the other crossing orientation with cost 16. The final script records `{16,18}`, retains a named cost-18 tour, and compares both with perimeter optimum 14. That failure was in this reviewer’s new fixture, not historical code or Loom. Two final successful runs followed the correction. It is retained here rather than presented as an uninterrupted first-pass success.

## 46.1 Complete final source

```python
#!/usr/bin/env python3
"""NEW finite reviewer reconstructions. Not historical code, Loom tests, or timing benchmarks.
Python standard library only. Exact integers/Fractions; input records are not modified.
Run without -O. Scope and measured comparison counts are printed as deterministic JSON.
"""
from __future__ import annotations
from fractions import Fraction as Q
from itertools import combinations, permutations, product
from pathlib import Path
import hashlib
import json

if not __debug__:
    raise SystemExit('Run without -O: this experiment requires its assertions.')

def cycles(n: int, start: int = 0):
    for tail in permutations(i for i in range(n) if i != start):
        yield (start,) + tail

def cycle_cost(c, t):
    return sum(c[t[i]][t[(i + 1) % len(t)]] for i in range(len(t)))

def edge_set(t):
    return {tuple(sorted((t[i], t[(i + 1) % len(t)]))) for i in range(len(t))}

def matrix(n, weights):
    c = [[0] * n for _ in range(n)]
    for (i, j), w in zip(combinations(range(n), 2), weights):
        c[i][j] = c[j][i] = w
    return c

def triangle_witnesses(c):
    n = len(c)
    return [(i, j, k) for i in range(n) for j in range(n) for k in range(n)
            if c[i][k] > c[i][j] + c[j][k]]

def path_min(c, a, z, internal):
    best = None
    for p in permutations(internal):
        t = (a,) + p + (z,)
        value = sum(c[t[i]][t[i+1]] for i in range(len(t)-1))
        if best is None or value < best:
            best = value
    return best

def split_opt(c, a, z):
    rest = tuple(i for i in range(len(c)) if i not in (a,z))
    rows = []
    for mask in range(1 << len(rest)):
        left = tuple(rest[i] for i in range(len(rest)) if mask & (1 << i))
        right = tuple(x for x in rest if x not in left)
        rows.append((left, path_min(c,a,z,left) + path_min(c,z,a,right)))
    return min(v for _,v in rows), rows

def test_cut_claims():
    # Exact Euclidean distances of a 3x4 rectangle (no rounded arithmetic).
    c = matrix(4, [3,5,4,4,5,3])
    ts = tuple(cycles(4))
    crossing = tuple(t for t in ts if {(0,2),(1,3)} <= edge_set(t))
    assert crossing and {cycle_cost(c,t) for t in crossing} == {16,18}
    assert cycle_cost(c,(0,2,1,3)) == 18
    opt = min(cycle_cost(c,t) for t in ts)
    assert opt == 14
    assert all(not ({(0,2),(1,3)} <= edge_set(t)) for t in ts if cycle_cost(c,t)==opt)
    # The proposed crossing inequality fails on legal tours, so is not a valid
    # inequality of the all-tour polytope, even though this instance's optima survive it.
    cheap_cross = matrix(4,[9,1,1,1,1,9])
    assert min(cycle_cost(cheap_cross,t) for t in ts) == 4
    assert all({(0,2),(1,3)} <= edge_set(t) for t in ts if cycle_cost(cheap_cross,t)==4)
    # Six-vertex disconnected cycle cover satisfies degree equations but fails
    # a genuine subtour cut. Adding the cut changes feasible x, not the input costs.
    n=6
    cover={(0,1),(1,2),(0,2),(3,4),(4,5),(3,5)}
    assert all(sum(v in e for e in cover)==2 for v in range(n))
    subset={0,1,2}
    assert sum((u in subset)!=(v in subset) for u,v in cover)==0
    checked=0
    for t in cycles(n):
        assert sum((u in subset)!=(v in subset) for u,v in edge_set(t))>=2
        checked+=1
    return {'status':'PASS','rectangle_optimum':opt,'named_crossing_tour_cost':18,'all_crossing_costs':[16,18],
            'crossing_tours_in_oriented_enumeration':len(crossing),
            'arbitrary_cost_crossing_optimum':4,'genuine_subtour_cut_tour_checks':checked,
            'scope':'valid tour inequality versus optimum-preserving restriction; no LP solver executed'}

def test_uniform_metricization():
    ts = tuple(cycles(4)); cases=nonmetric=checks=0
    example=matrix(4,[9,1,1,1,1,9])
    for weights in product(range(1,5),repeat=6):
        c=matrix(4,weights)
        k=max([0]+[c[i][j]-c[i][v]-c[v][j]
                     for i,j,v in permutations(range(4),3)])
        cp=[[0 if i==j else c[i][j]+k for j in range(4)] for i in range(4)]
        assert not triangle_witnesses(cp)
        a=[cycle_cost(c,t) for t in ts]; b=[cycle_cost(cp,t) for t in ts]
        for x,y in zip(a,b):
            assert y==x+4*k; checks+=1
        assert {i for i,x in enumerate(a) if x==min(a)}=={i for i,x in enumerate(b) if x==min(b)}
        nonmetric+=bool(k); cases+=1
        # A rational convex combination of two tours still has degree 2.
        e0,e1=edge_set(ts[0]),edge_set(ts[2])
        x={e:Q(1,3)*(e in e0)+Q(2,3)*(e in e1) for e in combinations(range(4),2)}
        assert all(sum(w for e,w in x.items() if v in e)==2 for v in range(4))
        assert sum(x[e]*cp[e[0]][e[1]] for e in x)-sum(x[e]*c[e[0]][e[1]] for e in x)==4*k
    k=7; cp=[[0 if i==j else example[i][j]+k for j in range(4)] for i in range(4)]
    assert not triangle_witnesses(cp)
    assert min(cycle_cost(cp,t) for t in ts)==32
    bad=(0,1,2,3)
    assert cycle_cost(example,bad)==20 and cycle_cost(cp,bad)==48
    assert Q(48,32)==Q(3,2) and Q(20,4)==5
    # General vertex-potential shift preserves degree-two objectives as well.
    u=(2,-1,3,0)
    cq=[[0 if i==j else example[i][j]+u[i]+u[j] for j in range(4)] for i in range(4)]
    assert all(cycle_cost(cq,t)-cycle_cost(example,t)==2*sum(u) for t in ts)
    return {'status':'PASS','symmetric_positive_4_vertex_tables':cases,'initially_nonmetric_tables':nonmetric,
            'tour_cost_translation_checks':checks,'degree_two_fractional_checks':cases,
            'ratio_control':{'offset':7,'original_optimum':4,'shifted_optimum':32,
                             'other_tour_original_cost':20,'other_tour_shifted_cost':48,
                             'original_ratio':'5','shifted_ratio':'3/2'},
            'scope':'exact optimum transport; neither a faster solver nor approximation-ratio preservation'}

def test_geometric_interfaces():
    d=[[min(abs(i-j),4-abs(i-j)) for j in range(4)] for i in range(4)]
    assert not triangle_witnesses(d)
    points=[tuple(row) for row in d]
    checks=0
    for i,j in product(range(4),repeat=2):
        assert max(abs(a-b) for a,b in zip(points[i],points[j]))==d[i][j];checks+=1
    # Squared-distance Gram matrix relative to point 0. A negative quadratic form
    # excludes an isometric Euclidean embedding in any dimension for this instance.
    gram=[[Q(d[0][i]**2+d[0][j]**2-d[i][j]**2,2) for j in (1,2,3)] for i in (1,2,3)]
    witness=(1,-1,1)
    quadratic=sum(witness[i]*gram[i][j]*witness[j] for i in range(3) for j in range(3))
    assert quadratic<0
    # A nonmetric original can still admit a useful geometric lower envelope.
    c=[[0,1,9],[1,0,1],[9,1,0]]
    g=[[abs(i-j) for j in range(3)] for i in range(3)]
    assert triangle_witnesses(c)
    assert all(g[i][j]<=c[i][j] for i,j in product(range(3),repeat=2))
    assert all(cycle_cost(g,t)<=cycle_cost(c,t) for t in cycles(3))
    assert min(cycle_cost(g,t) for t in cycles(3))==4
    assert min(cycle_cost(c,t) for t in cycles(3))==11
    return {'status':'PASS','max_norm_embedding_pair_checks':checks,
            'four_cycle_gram_negative_value':str(quadratic),'geometric_lower_envelope':{'original_optimum':11,'lower_optimum':4},
            'scope':'exact finite metric embedding and one-sided geometric contribution; no smooth manifold fit'}

def test_two_paths():
    c=[[min(abs(i-j),6-abs(i-j)) for j in range(6)] for i in range(6)]
    assert not triangle_witnesses(c)
    optimum=min(cycle_cost(c,t) for t in cycles(6))
    assert optimum==6
    count=0
    for a,z in permutations(range(6),2):
        found,_=split_opt(c,a,z); assert found==optimum;count+=1
    _,rows=split_opt(c,0,3)
    bad=dict(rows)[(1,4)];good=dict(rows)[(1,2)]
    assert bad==10 and good==6
    directed=[[0 if i==j else 1+(7*i+3*j+i*j)%11 for j in range(5)] for i in range(5)]
    dopt=min(cycle_cost(directed,t) for t in cycles(5));dc=0
    for a,z in permutations(range(5),2):
        value,_=split_opt(directed,a,z);assert value==dopt;dc+=1
    return {'status':'PASS','symmetric_anchor_pairs':count,'directed_anchor_pairs':dc,
            'cycle_metric_optimum':6,'balanced_good_partition_cost':good,'balanced_bad_partition_cost':bad,
            'scope':'complete subset-conditioned path decomposition; no scalable complexity claim'}

def test_root_choice():
    c=[[0,1,5],[5,0,1],[1,5,0]];t=(0,1,2)
    rotation_costs=[cycle_cost(c,t[i:]+t[:i]) for i in range(3)]
    assert rotation_costs==[3,3,3] and cycle_cost(c,(0,2,1))==15
    def nn(c,start):
        tour=[start];left=set(range(len(c)))-{start}
        while left:
            v=min(left,key=lambda v:(c[tour[-1]][v],v));tour.append(v);left.remove(v)
        return tuple(tour)
    found=None
    for weights in product(range(1,5),repeat=6):
        m=matrix(4,weights);costs=[cycle_cost(m,nn(m,s)) for s in range(4)]
        if len(set(costs))>1:
            found={'weights_01_02_03_12_13_23':list(weights),'nearest_neighbor_costs_by_start':costs};break
    assert found is not None
    return {'status':'PASS','directed_rotation_costs':rotation_costs,'reversed_cost':15,
            'start_sensitive_heuristic':found,
            'scope':'cyclic rotation versus reversal and heuristic sensitivity; not the proposed farthest-point implementation'}

def test_context_and_ports():
    syntax=('add',('ref','x'),('int',1))
    digest=hashlib.sha256(repr(syntax).encode()).hexdigest()
    def evaluate(env):return env['x']+1
    assert evaluate({'x':2})==3 and evaluate({'x':9})==10
    # Unlabelled incoming producer sets erase operand roles and multiplicity.
    refs={'a':3,'b':1}
    assert refs['a']-refs['b']==2 and refs['b']-refs['a']==-2
    assert frozenset(('a','b'))==frozenset(('b','a'))
    assert frozenset(('a','a'))==frozenset(('a',))
    return {'status':'PASS','identical_syntax_sha256':digest,'environment_results':[3,10],
            'same_producer_set_subtraction_results':[2,-2],
            'scope':'content-only cache and unordered/unindexed operand representation controls'}

def test_recipe_realization():
    data=tuple(range(-2,4))
    eager=[x*x+1 for x in data if (x*x+1)%2==0]
    def lazy(xs):
        for x in xs:
            y=x*x+1
            if y%2==0:yield y
    assert list(lazy(data))==eager==[2,2,10]
    # New illustration: the selected process asks for only one transformed item.
    def checked_add_one(x):
        if not -4<=x+1<=3:raise OverflowError
        return x+1
    trace=[]
    def demand(xs):
        for x in xs:
            trace.append(x);yield checked_add_one(x)
    g=demand((0,3));first=next(g)
    assert first==1 and trace==[0]
    eager_failed=False
    try:[checked_add_one(x) for x in (0,3)]
    except OverflowError:eager_failed=True
    assert eager_failed
    return {'status':'PASS','pure_recipe_results':eager,'demand_one_result':first,
            'demand_one_examined_inputs':trace,'eager_materialization_overflows':eager_failed,
            'scope':'same recipe requires an execution/observation contract; no implicit lazy-language adoption'}

def test_theory_composition():
    carrier=range(3);fs=list(product(carrier,repeat=3))
    idem=[f for f in fs if all(f[f[x]]==f[x] for x in carrier)]
    invol=[f for f in fs if all(f[f[x]]==x for x in carrier)]
    both=[f for f in fs if f in idem and f in invol]
    assert both==[(0,1,2)]
    assert (1,2,0) not in idem and (1,2,0) not in invol
    assert len(fs)==27
    # Deleting zero from rationals does not preserve a total addition operation.
    assert Q(1)+Q(-1)==0 and Q(1)!=0 and Q(-1)!=0
    return {'status':'PASS','unary_functions':27,'idempotent':len(idem),'involutive':len(invol),
            'satisfying_both':len(both),'law_list_intersection_with_no_common_clause_admits':27,
            'scope':'same-signature model conjunction; no general theory-composition calculus selected'}

def test_strategy_semantics():
    # Structural nonconfluence can coexist with a fixed deterministic strategy and
    # equal meaning. Neither strategy determinism nor semantic preservation proves termination.
    rewrites={'s':('a','b'),'a':(),'b':()}
    meaning={'s':5,'a':5,'b':5}
    deterministic=lambda x:rewrites[x][0] if rewrites[x] else x
    assert all(deterministic('s')=='a' for _ in range(20))
    assert rewrites['a']==rewrites['b']==() and 'a'!='b' and meaning['a']==meaning['b']
    # A self-loop rewrite can be deterministic and semantics-preserving indefinitely.
    state='q'
    for _ in range(20):state={'q':'q'}[state]
    assert state=='q'
    # Strictness is an observable language condition, not automatically a performance flag.
    def strict_program():
        value=3+1
        if not -4<=value<=3:
            return 'overflow'
        return 0
    strict=strict_program()
    lazy=0
    assert strict!=lazy
    return {'status':'PASS','deterministic_nonconfluent_normal_form':'a','alternative_normal_form':'b',
            'bounded_self_loop_steps':20,'strict_unused_expression_outcome':strict,'lazy_outcome':lazy,
            'scope':'finite models and a known syntactic self-loop, not proof from timeout'}

def test_evidence_and_tests():
    # This models only the displayed historical verifier's omission: it checks trace
    # edges and never reads the emitted code being advertised.
    def history_only(artifact):
        return all(before==after for before,after in artifact['trace'])
    good={'trace':[(0,0)],'code_result':0};wrong={'trace':[(0,0)],'code_result':1}
    assert history_only(good) and history_only(wrong)
    # A metamorphic sorting predicate without content preservation admits a constant output.
    def fake_sort(xs):return []
    xs=(3,1,2)
    assert all(fake_sort(xs)==fake_sort(p) for p in permutations(xs))
    assert sorted(fake_sort(xs))!=sorted(xs)
    # Algebraic state idempotence alone says nothing about duplicate observations.
    state=False;log=[]
    for _ in range(2):state=True;log.append('write')
    assert state and log==['write','write']
    return {'status':'PASS','history_only_accepts_changed_code':True,
            'permutation_metamorphic_test_accepts_always_empty':True,'idempotent_state_duplicate_trace':log,
            'scope':'new contract-insufficiency models; no historical executable was run'}

def main():
    tests=[('P01',test_cut_claims),('P02',test_uniform_metricization),('P03',test_geometric_interfaces),
           ('P04',test_two_paths),('P05',test_root_choice),('P06',test_context_and_ports),
           ('P07',test_recipe_realization),('P08',test_theory_composition),('P09',test_strategy_semantics),
           ('P10',test_evidence_and_tests)]
    results={name:fn() for name,fn in tests}
    print(json.dumps({'schema':'loom.early-recovery.reference-probes.v1','status':'PASS',
        'scope':'NEW FINITE REVIEWER RECONSTRUCTIONS; NOT RECOVERED IMPLEMENTATIONS OR LOOM CONFORMANCE',
        'source_sha256':hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
        'probe_count':len(results),'results':results},indent=2,sort_keys=True))

if __name__=='__main__':main()
```

## 46.2 Observed final results

```json
{
  "probe_count": 10,
  "results": {
    "P01": {
      "all_crossing_costs": [
        16,
        18
      ],
      "arbitrary_cost_crossing_optimum": 4,
      "crossing_tours_in_oriented_enumeration": 4,
      "genuine_subtour_cut_tour_checks": 120,
      "named_crossing_tour_cost": 18,
      "rectangle_optimum": 14,
      "scope": "valid tour inequality versus optimum-preserving restriction; no LP solver executed",
      "status": "PASS"
    },
    "P02": {
      "degree_two_fractional_checks": 4096,
      "initially_nonmetric_tables": 2066,
      "ratio_control": {
        "offset": 7,
        "original_optimum": 4,
        "original_ratio": "5",
        "other_tour_original_cost": 20,
        "other_tour_shifted_cost": 48,
        "shifted_optimum": 32,
        "shifted_ratio": "3/2"
      },
      "scope": "exact optimum transport; neither a faster solver nor approximation-ratio preservation",
      "status": "PASS",
      "symmetric_positive_4_vertex_tables": 4096,
      "tour_cost_translation_checks": 24576
    },
    "P03": {
      "four_cycle_gram_negative_value": "-4",
      "geometric_lower_envelope": {
        "lower_optimum": 4,
        "original_optimum": 11
      },
      "max_norm_embedding_pair_checks": 16,
      "scope": "exact finite metric embedding and one-sided geometric contribution; no smooth manifold fit",
      "status": "PASS"
    },
    "P04": {
      "balanced_bad_partition_cost": 10,
      "balanced_good_partition_cost": 6,
      "cycle_metric_optimum": 6,
      "directed_anchor_pairs": 20,
      "scope": "complete subset-conditioned path decomposition; no scalable complexity claim",
      "status": "PASS",
      "symmetric_anchor_pairs": 30
    },
    "P05": {
      "directed_rotation_costs": [
        3,
        3,
        3
      ],
      "reversed_cost": 15,
      "scope": "cyclic rotation versus reversal and heuristic sensitivity; not the proposed farthest-point implementation",
      "start_sensitive_heuristic": {
        "nearest_neighbor_costs_by_start": [
          4,
          5,
          5,
          4
        ],
        "weights_01_02_03_12_13_23": [
          1,
          1,
          1,
          1,
          2,
          1
        ]
      },
      "status": "PASS"
    },
    "P06": {
      "environment_results": [
        3,
        10
      ],
      "identical_syntax_sha256": "f50316532a93538641f1384e041ec0f537f1f239d76673baa24bb8667218100e",
      "same_producer_set_subtraction_results": [
        2,
        -2
      ],
      "scope": "content-only cache and unordered/unindexed operand representation controls",
      "status": "PASS"
    },
    "P07": {
      "demand_one_examined_inputs": [
        0
      ],
      "demand_one_result": 1,
      "eager_materialization_overflows": true,
      "pure_recipe_results": [
        2,
        2,
        10
      ],
      "scope": "same recipe requires an execution/observation contract; no implicit lazy-language adoption",
      "status": "PASS"
    },
    "P08": {
      "idempotent": 10,
      "involutive": 4,
      "law_list_intersection_with_no_common_clause_admits": 27,
      "satisfying_both": 1,
      "scope": "same-signature model conjunction; no general theory-composition calculus selected",
      "status": "PASS",
      "unary_functions": 27
    },
    "P09": {
      "alternative_normal_form": "b",
      "bounded_self_loop_steps": 20,
      "deterministic_nonconfluent_normal_form": "a",
      "lazy_outcome": 0,
      "scope": "finite models and a known syntactic self-loop, not proof from timeout",
      "status": "PASS",
      "strict_unused_expression_outcome": "overflow"
    },
    "P10": {
      "history_only_accepts_changed_code": true,
      "idempotent_state_duplicate_trace": [
        "write",
        "write"
      ],
      "permutation_metamorphic_test_accepts_always_empty": true,
      "scope": "new contract-insufficiency models; no historical executable was run",
      "status": "PASS"
    }
  },
  "schema": "loom.early-recovery.reference-probes.v1",
  "scope": "NEW FINITE REVIEWER RECONSTRUCTIONS; NOT RECOVERED IMPLEMENTATIONS OR LOOM CONFORMANCE",
  "source_sha256": "31b58dda38dc2dbc486516483cc8632860f737206dc8babf1582d623bfaa8160",
  "status": "PASS"
}
```

# 47. Source identities, preservation and delivery checks

| Input | Bytes | SHA-256 |
|---|---:|---|
| `Old TSP.md` | 31,761 | `45c50b00918dc137770582374ce78bd1167db2e999d254caf8a896d2c764f505` |
| `1G.md` | 205,810 | `e2f78cc0c6c93a8e0d438d9447ced1628e70584f0611c105f863dd408ace756c` |
| `2G.md` | 31,891 | `a3bcf80a6e38e1924368474ffb81eadf23aaea83802388c3439354573a2c6772` |
| Prior cumulative ledger draft.6 | 645,547 | `6d32543ab39aacc018d02032db3de549061bd1f61454760c16db9b117d73f780` |

The preserved draft.6 body begins at `## 0. Authority boundary`, is **643,641 bytes**, and hashes to `a122d4e079bd884203d83b9498fdb59779d271a2243e7d498960f9de66e0096f`. Only the opening revision/navigation metadata changes; §§40–47 are appended after those exact predecessor bytes. All RC-001–RC-351 interpretations remain as recorded.

The new record headings are exactly **RC-352–RC-405**, in order. Each source line and literal anchor resolves to the bundled original file. Prior references resolve to existing RC identifiers. There are 54 new records, 22 top-level exported prompts, and 10 new finite probes—not 54 distinct inventions, 22 independent corroborations, or 10 compiler tests.

Final probe-source SHA-256: `31b58dda38dc2dbc486516483cc8632860f737206dc8babf1582d623bfaa8160`. Final result SHA-256: `675d7218b2ec072b75b8327a5de0a12e92572b8bb216af47a324f6b1f914dda9`. The two retained final run receipts are byte-identical. `VALIDATION.json` records completed documentary checks; `MANIFEST.json` binds archive components. `verify_package.py` repeats the structural and preservation checks without rerunning the mathematical probes.


The archive contains the exact three new input Markdown files, cumulative ledger, standalone increment, machine-readable records, checked source/turn locators, overlap diagnostic, script and two final result receipts. It contains no reconstructed “original” Rust files and no newly asserted Canvas postimages. Source locators identify physical Markdown lines and UTF-8 byte spans, avoiding the need to claim original code line numbers from flattened pastes.

The checker verifies record continuity, related-ID existence, input hashes and byte anchors, prior-body preservation, embedded probe source/results and archive member hashes. These mechanical checks do not establish every proposed theorem, code correctness, source chronology or governing adoption. The specific proofs and finite results have the scopes described above.

**Next integration:** add this exact recovery increment to the existing private recovery inputs. Let Codex map the positive capabilities and discriminators to current coverage after its ongoing writing task, without replacing governing target bytes, broadening finite-model selection, or turning every research opportunity into a current blocker. The first large application remains an independently selected research programme, not the definition of whether the compiler works.
