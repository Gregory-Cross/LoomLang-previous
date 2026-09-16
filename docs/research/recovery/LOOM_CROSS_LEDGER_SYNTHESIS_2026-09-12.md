# Loom cross-ledger synthesis — Draft10 increment

**Date:** 2026-09-12  
**Scope:** Focused successor to Draft9; four new synthesis records and dated refinements of prior records. This file contains exactly the new §§64–73 from the complete ledger, preceded by this reading header. It is not a second independently maintained authority.

## 64. Draft10: from recovered mechanisms to checked, consumer-specific constructions

### 64.1 Scope, method and preservation

This increment develops the attached synthesis, `Pasted markdown(20260912-175427).md` (CS-S1), against the complete Draft9 ledger (CS-S0). It cross-references the Lean/MM and Regina increments, selectively revisits their historical sources, and checks the principal external mathematical connections. It is **not a new full mining pass over every original conversation**, a compiler audit, or a specification adoption.

All 502 predecessor RC identities and their historical text remain intact. Four new synthesis records, **RC-503–RC-506**, are added; existing ideas receive explicitly dated refinements and backlinks rather than replacement identities. The resulting inventory is **506 distinct RC identities**, including the predecessor's retained aliases. A “record” is a recovery/design unit, not necessarily a novel algorithm.

The working synthesis is that Loom can preserve a mathematical subject while constructing a more useful representation, evidence object, summary, decomposition or realization. That is a productive design idiom, but not one universal equivalence theorem. The direction and strength of the relationship still matter. Computing a lower bound, reconstructing a witness, preserving every observable behavior, and preserving a single proof's conclusion are different achievements.

This distinction improves the ambitious proposal rather than narrowing everything to ordinary compiler bookkeeping. Exact quotients, datatype calculus, filtered reductions and useful local-to-global constructions remain live mathematical methods. Their hypotheses tell us where they work and which missing interfaces to build.

**Reading order.** §65 develops the correspondence discipline and corrects an overly weak simulation reading. §66 contains the four new records. §67 develops the Lean bridge. §68 joins datatype calculus, summaries and the Navigator. §69 develops landscape certificates and filtered topology. §70 connects lattice abstractions to exact gluing. §71 records further reassessments, memory-plane distinctions, and verified documentary convergence. §72 prioritizes discriminating experiments. §73 records sources, executed reference controls and delivery limits.

### 64.2 Source roles

CS-S0 is the exact Draft9 predecessor. CS-S1 is the new proposed synthesis. CS-S2–CS-S8 are the earlier Lean/MM and Regina conversations/research report retained as historical sources. CS-D1 is the separately retrieved `LOOM_LANGUAGE_COMPILER_TARGET_SPEC_v0.5.0-review.2.md`, used only to identify documentary convergence. Its presence here does not resolve its present adoption status or establish current implementation.

External references CS-E01–CS-E10 are mathematical or system precedents, not Loom evidence. Equations explicitly derived below are this increment's reasoning. The accompanying Python models preserve finite constructions and counterexamples; they do not establish a general compiler soundness theorem. Exact files, hashes, source locators and selected-record relationships are recorded in the recovery package.

### 64.3 Reassessment index

| Existing thread | Draft10 refinement | Owning discussion |
|---|---|---|
| RC-134, RC-484–RC-496; §60.2 | Successful-step existence is not exclusion of bad executions; state the behavioral/progress contract | §65 |
| RC-018, RC-087, RC-096, RC-219, RC-242, RC-472/473 | Compose the correct relationship in the correct direction; do not silently rebase its subject | §65, §67 |
| RC-415/416 | Fixed-claim evidence optimization, with a checked transform or fresh-check route | RC-503 |
| RC-091/092, RC-438/483, RC-498 | Derive contexts, then lift them to consumer-specific summary updates | RC-504, §68 |
| RC-009/010, RC-170/171, RC-334/421/423 | Some finite observed groupings can become exact operation-stable quotients | RC-505 |
| RC-089, RC-140, RC-416, RC-431, RC-468/477/480 | Retain alternative evidence supports, costs and availability without a mutable truth database | RC-506 |
| RC-457–RC-469 | Syntax-directed correspondence with a substitution lemma and a separately justified interpretation | §67 |
| RC-466/467/478 | Preserve discovery indexes and readable exports without making them semantic identities | §67.5 |
| RC-420 | Labeled merge-height queries, spanning-forest computation and path/cut certificates | §69.1–§69.3 |
| RC-223, RC-355/357, RC-420 | Constant objective shifts preserve fixed-neighborhood excess barriers | §69.4 |
| RC-414 | Terminal homology equivalence and filtered/persistent equivalence remain different | §69.5 |
| RC-418/419; Galois source leads | Exact projection/preimage adjunctions and join-tree gluing provide a constructive bounded route | §70 |
| RC-129/145/156/431 | Acquire a relation or separator message instead of reconstructing every uncertain value | §70.3 |
| RC-429/430/431 | Separate stationary exploration, mixing, action selection and contribution checking | §71.1 |
| RC-112/140/479/480/484 | Archive, reasoning workspace and runtime memory have different lifetime and observation contracts | §71.2 |
| RC-141/149/156/246 | A source-specific resource inequality can justify which boundary tests are reachable | §71.3 |
| RC-013/016/170/477 | Preserve a proved obstruction to a particular request; a lost obstruction is not success | §71.4 |
| RC-461/500/501 | Record matching target-design answers and historical shared-lowering lineage without new authority | §71.5 |

The entries remain research proposals or strengthened constructions. No row adds a compiler gate, selects a production implementation, or demands another universal representation.

## 65. A family of correspondence contracts—not one universal equivalence

### 65.1 Ask what a consumer is entitled to conclude

The attached synthesis proposes an explicit relationship between the original mathematical subject and a useful representation [CS-S1, lines 5–7, 338–388]. Preserve that direction, but avoid reducing every relationship to “equivalent.”

For a minimization problem, projection coverage plus a one-sided objective inequality can justify a lower bound even when local solutions cannot be reconstructed. Conversely, a reconstruction function may return a valid candidate without proving that every original solution was represented. A semantics-preserving compiler transformation needs the selected observations of executions; preserving the existence of some optimal result is far weaker. An archive serializer needs fidelity of the decoded subject, while its display view may intentionally omit material.

There is no useful universal ordering in which all these contracts are simply weak or strong. A feasible incumbent and a certified lower bound answer different questions. Compose only the properties a receiving operation actually requires.

For each proposed bridge, the research description should identify the exact source and target subjects, admissible inputs, required observations, directions of transport, residual obligations, and executable availability. This is a checklist, not a mandated `RepresentationBridge` struct or a new IR.

### 65.2 The successful-step skeleton needs a stronger reading before it becomes a safety theorem

Draft9 §60.2 explicitly calls its formula a **successful-step skeleton**:

\[
\rho(S,H)\land S\xrightarrow{o}S'
\Longrightarrow\exists H'.\ H\xrightarrow{\operatorname{impl}(o)}H'\land\rho(S',H').
\]

That is useful for constructing matching successful steps. It is insufficient as a complete correctness claim for a possibly nondeterministic implementation. Let the source permit only `Return(0)`, while the implementation can either return 0 or corrupt an object. A good matching path exists; the bad path remains possible. An implementation could also have a matching terminating path and an unbounded silent loop.

**Refinement of RC-484–RC-496:** where correctness means that the implementation introduces no forbidden behavior, quantify over the implementation behaviors that can actually occur. A typical contract has the form

\[
\operatorname{Obs}(\operatorname{Beh}_{impl}(H))
\subseteq
\operatorname{AllowedBeh}_{spec}(S),
\]

under the exact environment, input and resource assumptions and an observation map that preserves the required distinctions. This displayed inclusion is a design schema, not Loom's adopted operational semantics. Return, recoverable failure, external interruption, cleanup observations and divergence need the owning contract's definitions.

Progress remains separate. An infinite sequence of supposedly unobservable implementation steps must not implement a required terminating source operation unless the selected contract permits that behavior. A finite-step simulation may need a decreasing measure to rule out endless stuttering; a concurrent setting additionally needs its stated fairness assumptions. One cannot select those assumptions merely to make a proof succeed.

CompCert's formal behavior results are a useful precedent for reasoning from all target behaviors to allowed source behaviors and for separating safe source programs from undefined-behavior cases [CS-E01]. Loom should not inherit C's undefined-behavior permissions from that precedent.

**What is and is not corrected.** The predecessor already warns that failures and observations are missing from the skeleton. This increment supplies the quantifier counterexample and the next proof obligation; it does not discover a defect in an implemented Loom memory manager.

### 65.3 Compose bridges through an exact middle subject

For relations \(R\subseteq A\times B\) and \(T\subseteq B\times C\), relational composition is

\[
(T\circ R)(a,c)\iff\exists b.\ R(a,b)\land T(b,c).
\]

This elementary construction is useful only when the two uses of \(B\) agree. Two representations with the same printed carrier name but different selected models, interpretation contexts, failure conventions or versions are not automatically the same middle subject.

A representation chain can be compositional without physically materializing every intermediate object. A symbolic bridge may carry the required witness or derivation directly. But it still owes the intermediate relationship: deforestation of a proof or computation must not become deletion of a premise.

A further limit concerns observations. A result-only first bridge cannot support a later consumer asking for execution-trace equality unless the missing trace relationship is separately established. A code-size-saving conversion cannot erase a distinction that the final consumer needs and then recover it by declaring the last stage exact.

### 65.4 Refinement of a domain is not automatic refinement of every conclusion

The old branch-relative reasoning supplies a general warning. If \(F'\subseteq F\), a statement \(\forall x\in F.\ P(x)\) restricts to \(F'\), and a lower bound on a minimization problem remains a lower bound. A particular feasible witness may disappear, however. “No optimum of \(F\) uses edge e” does not imply “no optimum of \(F'\) uses e.” An originally suboptimal surviving solution can become the branch optimum.

The same mistake is possible in proof libraries and caches: preserving the bytes of a proposition does not preserve a silently changed interpretation of `best`, `current`, `normal form`, `canonical witness` or `minimum`. Store immutable claims about named subjects. Apply a claim-specific transport theorem when the subject changes. Do not mutate a universal set of facts from true to false merely because a new query is active.

## 66. Four new synthesis records

### RC-503 — Claim-preserving evidence transformation under a fixed checking contract

**Lineage:** RC-014/015/028, RC-089/109/140, RC-415/416, RC-468/469/480/500. **Primary prompt:** CS-S1, lines 9–59. **Disposition:** RECOVER-CONSTRUCTION; RECOVER-EXPERIMENT. **Scope:** independent research/library capability, not permission to alter frozen compiler reconstruction.

**Useful mechanism.** For an exact subject \(S\), evidence policy \(P\) and checker interpretation \(V\), replace evidence \(e\) by a representation \(e'\) that establishes the same claim under the admitted contract. The new object may improve retrieval, storage, checking or reuse without changing the mathematical statement.

Two experimental routes should remain available. An untrusted producer can propose \(e'\), followed by an independent check against \(S\). Alternatively, an admitted evidence-transformation rule can justify \(e'\) compositionally when its preconditions and subject bindings are checked. The latter is not permission to bypass a contract that explicitly requires fresh reconstruction. It avoids turning “always rerun the largest verifier” into a universal mathematical principle.

**Concrete algebraic instance.** Work over \(\mathbb Q[x]\), with constraint vector \(f=(x,1-x)\). The coefficient vector \(b=(1,1)\) satisfies \(b\cdot f=1\). The syzygy \(z=(1-x,-x)\) satisfies \(z\cdot f=0\). Thus \(b+qz\) proves the same identity for every polynomial \(q\). For \(q=1+x^2\), the enlarged certificate has seven nonzero scalar monomials across its two coefficients; subtracting the known \(qz\) returns the two-term certificate. This is an explicit simplification, not a general optimization theorem.

A Gröbner basis of the syzygy module can supply normal forms for a fixed module term order [CS-E02]. The normal representative is not automatically smallest in serialized bytes, fastest to verify, or cheapest to retrieve. A compressed circuit may be short but expensive to expand. Measure construction, decoding, checking, and retained support separately. Keep the original checked evidence available until its replacement is usable under the selected policy.

**Boundary.** A reduced chain complex with answer-transport maps is related but not literally another proof object for the same raw claim: its intermediate mathematical subject changes. Relate such reductions through §65 rather than relabeling them all as syzygies. A different proof may also use different assumptions; approval of its conclusion alone does not waive the trust envelope.

**Reference controls:** 125 exact polynomial perturbations, the selected support reduction, and a wrong-certificate rejection. No general Gröbner algorithm is implemented here.

### RC-504 — Datatype-derived contexts can carry incremental fold summaries

**Lineage:** RC-091/092/096/132/133/134, RC-438/483/498; source-note lines 117–145. **Disposition:** RECOVER-CONSTRUCTION; RECOVER-INTERFACE.

**Useful mechanism.** A supported datatype description can generate structural maps, one-hole contexts, and a fold skeleton. For an admitted fold algebra, those contexts can also act on the fold's summary values. This connects the old Navigator to incremental computation without making edits proof-preserving by fiat.

For binary trees, \(T(A)=A+T(A)^2\). Regard its one-layer shape as \(F_A(X)=A+X^2\). Differentiating with respect to the recursive position \(X\) yields \(2X\): a frame records a left hole with a right sibling or a right hole with a left sibling. A finite stack of such frames reconstructs an arbitrary subtree focus.

If \(h\) is a fold with binary algebra \(a:B\times B\to B\), a left-hole frame with sibling \(r\) acts on a summary by \(b\mapsto a(b,h(r))\). A right-hole frame acts by \(b\mapsto a(h(r),b)\). Compose these functions in the order of the actual context stack. Then

\[
h(\operatorname{plug}(k,t))=\operatorname{act}_h(k,h(t)).
\]

This is proved by induction on the frames. Cached sibling summaries can make an edit's summary update depend on the changed subtree and ancestor path rather than a fresh fold over all siblings. No associativity or commutativity of \(a\) is needed; the context already retains order and parenthesization.

**Important distinctions.** The derivative of the *whole datatype with respect to A* describes holes at A-labeled positions. It is not the same as differentiating the one-layer shape with respect to its recursive variable to obtain subtree frames. A datatype derivative is also not the derivative of a function with respect to an input change; incremental lambda calculi provide a different but connectable theory [CS-E03, CS-E04].

**Ownership and graphs.** An owned zipper can split a tree into one focused value and one owning context without duplicating either; a borrowed cursor has a different lifetime contract. On a shared DAG, replacing one occurrence and replacing the underlying shared node are different operations. On binding syntax, crossing a binder changes the context; an unindexed tree zipper does not solve capture avoidance.

**Reference controls:** 102 tiny trees, 654 focuses, 1,962 fold/context comparisons using a deliberately noncommutative algebra, and a shared-occurrence discriminator. No implemented Loom Navigator or speed measurement is claimed.

### RC-505 — Finite operation-stable quotients provide an exact endpoint for some Schism refinements

**Lineage:** RC-009/010/016, RC-170/171, RC-302/334/421/423. **Disposition:** RECOVER-CONSTRUCTION; RECOVER-EXPERIMENT.

**Reassessment.** Equal sampled behavior must not become universal program equality. That remains correct. But the Schism need not remain permanently empirical in every domain. For a closed finite transition system, it can refine a partition until the exact operation-compatibility obligations are checkable over the entire subject.

Let \(X\) and action alphabet \(A\) be finite, with deterministic total transitions \(\delta:X\times A\to X\) and observation \(o:X\to O\). Start with the observation partition. Split classes by the signatures

\[
\left(o(x),([\delta(x,a)]_\Pi)_{a\in A}\right)
\]

until stable, retaining prior class distinctions. The partition can only refine finitely often. An independent checker verifies that equivalent states have equal observations and equivalent successors for every action. Induction on action words then gives equal observations after every finite action sequence. An output-only grouping which predicts equality today but not after a future action fails this check.

This is closely related to stable partition refinement and abstract-interpretation characterizations of strong preservation [CS-E05]. The proposed Loom consumer may be a finite protocol, bounded experiment machine, explicit symbolic automaton or finite model—not arbitrary compiled programs.

**What becomes exact.** Class-level transitions are well-defined. A declared sequence or repair can operate on the quotient where its applicability and observations are included in the model. A quotient-class number is still local to this exact machine/partition, not a permanent semantic hash for unrelated programs. For termination, failure or resource observations, include those distinctions explicitly; do not infer them from equal result values.

**Boundary.** A sampled approximation of an unbounded system lacks complete transition coverage. A finite bound must be an explicit semantic restriction or justified abstraction, not merely an exploration timeout. This construction rehabilitates bounded exact family compression without rehabilitating “derived Morita equivalence hashes all algorithms.”

**Reference controls:** a five-state, two-action machine reduces to four classes; an independent stability check rejects both the initial output-only grouping and a later transition mutation. Exhaustive finite words through length eight supply 3,577 related-state comparisons in addition to—not instead of—the structural argument.

### RC-506 — Evidence portfolios retain alternative supports and availability-aware costs

**Lineage:** RC-013/089/109/140, RC-149/156/431, RC-415/416, RC-468/475/477/480/500. **Disposition:** RECOVER-INTERFACE; RECOVER-EXPERIMENT.

**Useful mechanism.** One exact claim can have several accepted justifications with different assumptions, retrieval dependencies and costs. Retain a small portfolio when the alternatives matter to future consumers. This supports proof replacement, offline operation and bounded rechecking without treating one chosen proof as the permanent identity of the theorem.

For example, \(e_1\) may use support \(\{a\}\) and be cheap when a is resident; \(e_2\) may use \(\{b,c\}\) and remain available when a cannot be retrieved. Losing access to a does not falsify the old theorem. A consumer requiring fresh verification may use \(e_2\) only if its own exact claim, method, assumptions and policy are admitted. A policy that excludes c cannot be silently widened because \(e_2\) is convenient.

There is no universal scalar “best proof.” Retained bytes, retrieval latency, check work, robustness to unavailable sources and comprehensibility are different objectives. Compare a declared weighted objective or retain a nondominated set for selected dimensions. Shared preparation and common support mean costs are not always additive per evidence item.

**A useful simplification.** Evidence and its support remain immutable. The session records which resources and policies are currently usable, and which consumer is asking. This need not create another persistent MasterGraph or a global mutable database of truth.

For ordinary finite derivation DAGs, circular references without a grounded premise supply no proof: `p because q; q because p` cannot create authority. A checked cyclic proof system with a separate progress/trace condition is a different method, not ruled out by this finite-DAG rule. Likewise, an erased proof body need not be reloaded when the existing admission contract permits consuming its retained checked conclusion; a consumer requesting fresh checking may require different material.

**Reference controls:** alternate support survives one availability loss, a policy exclusion blocks it, wrong-model evidence is ineligible, and a finite support cycle is ungrounded until an explicit seed is supplied. This is a planning/admission miniature, not an implementation of a theorem prover.

## 67. Develop the Lean bridge as a small correspondence-producing compiler

### 67.1 What the bridge proves, and what it does not

RC-469 recovered `loom-diff` as semantic correspondence rather than printed-text comparison. The next constructive step is to give that correspondence a selected rule system whose derivations can be checked separately from the importer [CS-S1, lines 222–266]. This is closer to a small translation validator than a universal diff algorithm.

Conceptually, write

\[
\Gamma\ ;\ \Delta\ ;\ J\ \vdash e\rightsquigarrow t\ \triangleright d.
\]

Here \(\Gamma\) is the source context, \(\Delta\) the target context, \(J\) the selected interpretation and environment relationship, and \(d\) the derivation of correspondence. The judgment's meaning must be stated for the actual admitted fragment. It is not enough to have a checker accept the syntactic shape of \(d\).

There are three separate results: the exact Lean declaration/proof is valid under its Lean assumptions; the selected interpretation preserves the statement's required meaning; and a particular Loom consumer is authorized to rely on the interpreted claim. Lean's own validation guidance distinguishes a proof's validity from whether the theorem expresses the intended assertion [CS-E06]. Cross-language translation introduces the additional middle obligation.

This arrangement keeps the offline import lane useful. `loomc` need not embed a live Lean frontend merely to consume a previously admitted interpretation. But external source validity cannot be inherited from a declaration name, a successful export parse, or an unverified proof-comment string.

### 67.2 A practical first fragment

A useful first experiment can be smaller than general dependent type translation: explicit Boolean carriers, two named Boolean models, their selected operations and units, equality, finite universal quantification, and admitted simply typed function/projection forms. Preserve all imported syntax outside that fragment for later work, but do not fabricate a correspondence derivation for it.

The logical rule inventory can start with constants, variables, application, abstraction, the chosen product/model projections, and the selected proposition forms. A general Lean `Pi` constructor remains representable in the archive; its appearance does not automatically admit arbitrary dependent function translation. Extending the bridge to an indexed family requires the corresponding context and substitution theorem, not another pretty-printer case.

The independent checker should establish at least these precise relationships:

| Case | Relationship required by this fragment |
|---|---|
| Constant | Exact source declaration, complete universe application and its admitted target interpretation |
| Variable | The corresponding binder in the paired contexts, not just an equal printed name |
| Application | Corresponding function and argument, with the actual instantiated input/output relationship |
| Abstraction | Paired context extension and body correspondence under that extension |
| Projection | Exact selected receiver, field origin and the result relationship after its substitutions |
| Logical constructor | The chosen equality/quantifier/connective interpretation, without adding temporal meaning |

`J` cannot be an unchecked table in which the importer simply declares `AND corresponds to OR`. Its entries need their own justified interpretation. Independent checking of a derivation whose axioms were chosen arbitrarily by the producer is only independent checking of the producer's assertions.

### 67.3 The substitution lemma is the central reusable result

A useful general obligation for a supported translation is the commuting relationship

\[
\llbracket e[\sigma]\rrbracket_J
\simeq
\llbracket e\rrbracket_J[\llbracket\sigma\rrbracket_J],
\]

for well-formed substitutions admitted by the selected source and target contexts. The equality symbol here denotes the bridge's chosen semantic correspondence, not automatically byte identity or general Lean definitional equality.

This is where several Draft9 repairs meet. Universes must remain attached to constant occurrences. A bound variable's context must survive movement under a lambda. Projected fields must retain the actual model receiver. Substituting a concrete carrier cannot erase which sort in a many-sorted model was selected. Exact-domain premises cannot disappear just because a proof is erased from executable terms.

The positive payoff is substantial: once a bridge rule is sound under substitution, many concrete instances can reuse that reasoning. Without it, each translated theorem risks being a disconnected special case. The first proof can be a hand-reviewed structural induction for the tiny fragment, with source-derived and separately interpreted finite controls. A mechanized proof is a valuable later strengthening; finite testing is not a substitute for the general argument.

For the de Bruijn miniature in the package, inserting a free variable under a lambda shifts its index so it does not become captured. The check rejects a changed binder, changed universe argument, changed model receiver and a loose bound variable. It translates between two small expression encodings and compares source Boolean operations with separate target truth tables. The sixteen substitution squares and four model-specialized law evaluations are contract controls, **not validation of a real Lean importer**.

### 67.4 One law, two models, two very different kinds of reuse

Let \(M_\land\) be the Boolean conjunction monoid and \(M_\lor\) the disjunction monoid. Their units are true and false respectively. The generic left-identity law is valid for each exact model:

\[
\operatorname{op}_M(\operatorname{unit}_M,x)=x.
\]

Specializing at \(M_\land\) yields `true AND x = x`; specializing at \(M_\lor\) yields `false OR x = x`. This is legitimate theorem reuse under two substitutions. Mixing the first unit with the second operation yields `true OR x = x`, which is false at false.

The attractive synthesis is not just “catch an AND/OR typo.” The model witness packages correlated selections. Projection, specialization and proof interpretation must preserve that correlation. Erasing the receiver and independently resolving two same-named fields destroys it.

Now add an executable implementation. The mathematical law still does not say that a callback can be duplicated, an allocation cannot fail, or effects may be reordered. Those are additional observations of the concrete realization. A target model built from checked machine arithmetic similarly cannot inherit a total unbounded arithmetic law without the appropriate domain and failure correspondence. Preserve the law's useful mathematical role without treating it as all-purpose optimizer authority.

### 67.5 Recover discovery, names and readable views with narrower authority

The old `operations_index["add"] -> candidates` design remains useful for discovery. Its error was treating the short name as the selected operation's meaning. RC-466/467 should retain this two-step interface: inexpensive retrieval first; exact declaration/model/substitution binding before reliance. A new candidate can broaden search without changing an already elaborated term's selected witness.

The staged `.loom` workflow also retains a valid role. A faithful structured import package can be the restartable mathematical source, while a readable `.loom` projection explains it. A complete admitted `.loom` translation can enter ordinary compilation. An incomplete display projection must not become an independently editable second authority.

Expression DAG sharing offers another simplification. Decode immutable open syntax once where the decoder is context-independent. Scope-sensitive typing, substitution or normalization must use the relevant context/support projection. Do **not** respond by requiring the entire session state in every cache key: a closed term may need no local binder context. Prove or validate the smaller dependency set where possible. RC-479's warning is about omitted relevant context, not a prohibition on useful selective caching.

A successful correspondence derivation can itself form a DAG. Share identical checked subderivations only under their exact judgments; the same syntax node in two contexts need not denote the same judgment. Budget decoding, structural checking, normalization and retrieval independently. Compact storage does not make an enormous proof obligation cheap.

### 67.6 What should be preserved from the older ambitions

The goal of broad mathematical import remains meaningful even while only a bounded fragment is executable. The archive can preserve a theorem or dependent declaration that a future bridge will understand. A quarantined record is more useful than a silently flattened universe or fabricated field invariant.

Conversely, local mathematics and ordinary compiler progress need not wait for the complete Mathlib corpus. The recovered architecture becomes stronger by separating preservation, interpretation and executable realization—not by converting every unsupported case into a global prerequisite.

## 68. The Navigator can become a context-and-summary interface

### 68.1 A concrete example beyond ordinary zipper reconstruction

RC-504's fold-context equation gives the Navigator a second purpose. Suppose a tree represents a nested expression, and a fold computes a selected summary. The context around a focused subtree determines how a replacement subtree's summary affects the whole result.

For a noncommutative demonstration, let a leaf labeled n summarize to n and a node combine summaries as \(a(x,y)=2x+3y\). A left-hole frame with sibling summary 4 becomes \(b\mapsto2b+12\). An enclosing right-hole frame with left sibling summary 5 becomes \(b\mapsto10+3b\). Their correctly ordered composition is \(b\mapsto6b+46\). Reversing them gives \(b\mapsto6b+32\), which is different.

The zipper therefore retains information that a bag of ancestor summaries loses. Its context is an executable mathematical transformer of the consumer's summary, not merely a navigation breadcrumb.

For appropriate algebras these context transformers may themselves admit a compact representation. In the affine example, a pair \((m,k)\) represents \(b\mapsto mb+k\), and composition is

\[
(m_2,k_2)\circ(m_1,k_1)=(m_2m_1,m_2k_1+k_2).
\]

This connects the older affine/recursive-summary work to datatype contexts. It does not imply that every fold admits a constant-size transformer: the generic function \(B\to B\) may be as expensive to store or execute as the context it summarizes.

### 68.2 Derive once, realize in more than one representation

A library could establish the context law for a semantic tree description, then separately realize it over linked trees, arena-backed trees or an immutable archive DAG. A source author using the interface need not re-prove the generic structural equation each time. The representation must still supply the focus/plug relation and the fold's actual observations.

This is a stronger version of RC-133's abstract elimination interface. It unifies operations by a mathematical observation contract rather than adding a universal runtime constructor that makes every buffer literally a List or every graph literally a tree.

A homomorphism between two selected fold algebras supplies another lawful transfer. If \(g:B\to C\) respects the leaf interpretations and satisfies

\[
g(a_B(x,y))=a_C(g(x),g(y)),
\]

then structural induction yields \(g\circ h_B=h_C\). This is the concrete form of a fusion opportunity: an admitted algebraic relationship can transform a consumer computation. It is not inferred from a `Functor` or `fold` name, and operational fusion still owes effect, failure, demand and resource preservation.

### 68.3 One occurrence versus one shared node

For \(T=\operatorname{Node}(s,s)\), one shared storage node s appears in two semantic occurrences. A cursor selecting the left occurrence may produce \(\operatorname{Node}(s',s)\). A global node edit produces \(\operatorname{Node}(s',s')\). Those are different edits even when a single physical pointer represented s.

This cross-links RC-024/080/091/372/440/479: storage sharing must not collapse occurrence-sensitive actions. A cached pure fold may reuse the same summary for both occurrences while still applying that summary twice in the parent algebra. Deduplicating the number of semantic uses changes the computation.

The corresponding MM question is precise. An owned focus and context must account for every owned sibling and any shared handles. Reconstructing the parent must transfer or retain those resources under the selected protocol. A persistent edit can allocate a replacement path while retaining unchanged subtrees; a unique edit can sometimes reuse storage. Their mathematical results may coincide, but permission to mutate, failure behavior and cleanup are additional contracts.

### 68.4 Editing proofs remains a separate operation

A structural zipper may focus inside a proof term or theorem statement. Replugging a term of the right syntactic category establishes well-formed construction, not proof validity. Proof-preserving editing requires a typed context, substitution constraints and a checked transformation of the exact judgment.

The connection to the Lean bridge is useful here: a correspondence derivation may record which target subterm came from the focused source occurrence. That can guide a small recheck or a new proof obligation after an edit. It is a dependency-sensitive explanation facility, not a claim that every edit can be repaired automatically.

## 69. Landscape topology becomes a queryable, certificate-producing object

### 69.1 Exact merge heights

Fix a finite undirected graph \(G=(V,E)\) of permitted moves and finite state costs \(C:V\to\mathbb R\). For connected states define

\[
H_G(u,v)=\min_{p:u\leadsto v}\max_{x\in p}C(x).
\]

Use \(+\infty\) when no path exists. The zero-edge path gives \(H_G(u,u)=C(u)\). This is a merge-height relationship, not an ordinary metric: the diagonal is not generally zero. It obeys

\[
H_G(u,w)\le\max(H_G(u,v),H_G(v,w))
\]

by concatenating paths and removing unnecessary loops.

A path has maximum vertex cost at most t exactly when it lies in the induced sublevel graph on \(\{x:C(x)\le t\}\). Therefore \(H_G(u,v)\) is the first threshold at which the two states are in the same sublevel component. A merge tree or forest can organize these relationships. Primary merge-tree work distinguishes the component-merger structure from the birth/death pairs alone [CS-E07].

For this research application, keep state labels and the map from states into the merge structure. A persistence barcode alone does not say which named solver states are connected through which basin. Ties may require a deterministic serialization order, but arbitrary ordering within an equal-cost plateau must not invent a positive barrier between simultaneous mergers.

### 69.2 A spanning forest computes the bottleneck values

Assign each graph edge \(uv\) weight \(w(uv)=\max(C(u),C(v))\). For distinct vertices, a path's maximum edge weight equals its maximum vertex cost. Let M be a minimum spanning forest of this weighted graph. On a component, the maximum edge along M's u–v path equals \(H_G(u,v)\).

Here is a direct proof. The tree path supplies an upper bound. Remove a largest-weight edge e on that path, forming a cut. If an original graph edge crossing that cut had weight less than \(w(e)\), exchanging it for e would reduce the spanning tree's total weight. Hence every crossing edge has weight at least \(w(e)\). Every u–v path crosses the cut, supplying the matching lower bound. Ties are harmless.

This avoids enumerating all paths, but it does not make an exponentially large implicit search graph cheap to construct. A minimum spanning tree over a TSP *move graph of tours* is not the ordinary MST over cities. Confusing those graphs would destroy the claimed simplification.

### 69.3 Return two witnesses: a path and a separating cut

The MST argument suggests a portable result. To certify \(H_G(u,v)=h\), provide a valid u–v path whose maximum state cost is at most h, and a u–v cut such that every crossing edge has weight at least h. The first establishes an escape route; the second excludes cheaper routes. The lower certificate must cover the declared graph's entire crossing-edge universe or use an independently justified complete alternative.

A partial explored graph usually supplies only the upper direction: discovering a path proves that route exists, while an undiscovered edge may bypass the alleged barrier. A compact adjacency oracle is not automatically a complete cut checker.

If costs are enclosed by \(\ell\le C\le r\) on the same graph, monotonicity gives

\[
H_{\ell}(u,v)\le H_C(u,v)\le H_r(u,v).
\]

For connected u,v and \(\|C-D\|_\infty\le\varepsilon\), every path maximum changes by at most \(\varepsilon\), hence \(|H_C-H_D|\le\varepsilon\). These elementary bounds offer decision-directed refinement: acquire the values or comparisons needed to settle a particular barrier threshold, not necessarily every exact state cost.

They also give query-specific invalidation. Adding permitted edges can lower a barrier; removing them can raise it or disconnect the states. A retained path survives changes outside that path as a candidate upper certificate, while a cut certificate needs its crossing-edge coverage to remain applicable.

### 69.4 Objective gauges give a new no-effect control

Connect RC-420 with the earlier potential/gauge and branch-relative geometry work. If \(C'(x)=C(x)+K\) for every state in the same fixed move graph, then directly from the path definition

\[
H_{C'}(u,v)=H_C(u,v)+K,
\qquad
H_{C'}(u,v)-C'(u)=H_C(u,v)-C(u).
\]

Thus an exactly objective-equivalent constant shift cannot lower the *excess escape barrier* in that fixed neighborhood. For feasible TSP tours, the familiar degree-equation potential shifts provide such constant objective offsets. A new geometric presentation may still improve indexing, candidate generation, valid bounds, initialization or a relaxation, but it does not change this invariant by itself.

Branch restriction changes the subject: the feasible states and permitted move graph may shrink, while a new presentation becomes valid on that branch. Restriction can remove escape paths as well as simplify a residual. Do not infer that “the geometry became simpler” means the branch's exact move-landscape became easier.

This is a constructive reevaluation, not a rejection of geometry. The invariant tells an experiment where a real benefit must arise and prevents a transformed cost scale from manufacturing one.

### 69.5 Algebraic Morse reduction must preserve the requested filtration

RC-414 already retains explicit chain maps and a homotopy, and already warns about persistence. The connection to RC-420 makes that warning operational.

Take vertices a and b born at levels 0 and 1. If their connecting edge appears at level 3, the sublevel graph has two components between levels 1 and 3. Contracting b and the edge leaves the terminal graph's homology unchanged but destroys that interval of disconnectedness. A consumer asking about barriers or persistence loses relevant information.

If b and its connecting edge instead appear at the same level 1, that elementary graph collapse does not create the lost interval. More general filtered Morse methods need compatible filtration conditions; the literature explicitly distinguishes such reductions from arbitrary Morse cancellation [CS-E08]. A proposed algebraic contraction must preserve the required filtered maps, not merely terminal Betti numbers.

Even filtered homology equivalence is not automatically a transport of named vertices, exact escape paths, optimal tours or resource traces. Retain extra maps when those are the consumer's question. The grounded opportunity is to reduce a mathematical model for a selected invariant, not to claim one topological reduction preserves every solver behavior.

## 70. Local-to-global reasoning: where the sheaf idea becomes concretely useful

### 70.1 Exact restrictions already supply a Galois connection

For a function \(f:X\to Y\), direct image and inverse image satisfy

\[
f_*(A)\subseteq B\iff A\subseteq f^{-1}(B).
\]

This is an exact adjunction between powerset orders. Coordinate projection gives the same useful pattern: a local set of assignments projects to allowed boundary assignments, while inverse image lifts a boundary restriction back to the local domain. This offers a precise reconstruction of some older `gamma_enumerate`/Galois and sheaf-blackboard intuitions without turning every component into a numeric linear operator.

The Tarski-Laplacian work studies sheaves in lattices/Galois connections and gives fixed-point results under its hypotheses [CS-E09]. An arbitrary collection of abstract domains and callbacks is not automatically such a sheaf. Formation, map coherence, monotonicity/adjunctions and any finite-convergence hypotheses still need to be checked. A generic fixed-point theorem does not imply that an implementation stabilizes in a small number of iterations.

The useful consumer distinctions remain exact compatible assignment, sound enclosure, and established inconsistency. A nonempty abstract fixed point may contain no realizable global assignment.

### 70.2 A join tree supplies a positive exact-gluing theorem

There is a restricted setting where the original local-to-global ambition works completely. Let local relations \(R_i\) constrain assignments on bags of variables \(B_i\), covering every variable required by the original witness. Suppose the bags form a tree and have the **running-intersection property**: bags containing any given variable form a connected subtree. Let each original constraint belong to a selected bag, with the local relations enforcing it.

Then mutually agreeing local assignments reconstruct a global assignment: for any shared variable, agreement along the connected bag path gives one consistent value. Every constraint holds in its owning bag, so the global assignment satisfies all of them. Conversely, every global solution restricts to compatible locals. This proves both directions of the relation, rather than relying on a small overlap's homology.

For optimization, use finite exact local costs and allocate each objective factor exactly once. A message from child i to parent j, indexed by separator assignment s, can be

\[
m_{i\to j}(s)=
\min_{x_i|_{B_i\cap B_j}=s}
\left(c_i(x_i)+\sum_{k\text{ child of }i}m_{k\to i}(x_i|_{B_k\cap B_i})\right).
\]

Disallow local assignments outside \(R_i\); an infeasible separator entry has value \(+\infty\). Under finite local domains, retain an attaining assignment/backpointer for finite entries. Induction over the tree proves that messages give the exact conditional subtree optimum. Root minimization and backtracking then produce a global optimum and witness.

The local tables can be expensive. Complexity depends on separator/domain sizes and on how the relations are represented, not only on the number of bags. Acyclic join/aggregate algorithms provide an established related research setting [CS-E10]; this direct argument is the basis for the narrow proposed construction, not a promise of an efficient universal CSP solver.

### 70.3 The right refinement may be a relation, not a narrower marginal

The Boolean constraints \(x\ne y\), \(y\ne z\), \(z\ne x\) are a decisive control. Every individual variable's possible-value domain remains \(\{0,1\}\). Pairwise checks that retain only those singleton domains do not discover the contradiction.

Compose the first two relations while retaining the separator pair \((x,z)\). They imply \(x=z\). Intersect with the last constraint \(x\ne z\), and the result is empty. The missing information was correlation, not additional precision on the three individual value sets.

This joins RC-419 with RC-129/156/431: useful information acquisition may establish an exact relationship among uncertain values rather than compute the values themselves. The right abstract vocabulary can close a decision without a general solver or a numeric energy. For a cyclic constraint graph, expanding bags or using an exact tree decomposition may recover the join-tree argument, but the increased width must be paid for; it is not free global consistency.

### 70.4 A concrete experiment selection

Start with one finite network and compare ordinary relation propagation, a compact abstract domain, and exact separator messages against a common exhaustive reference. Test both value/bound results and reconstruction. Introduce a changed constraint that preserves every singleton marginal but changes the global solution set.

Only call an implementation a lattice-sheaf construction once its actual maps meet that theory's formation conditions. If ordinary relational messages suffice, use them. A category-theoretic description is valuable when it supplies a reusable compositional law or a better abstraction boundary—not merely because it supplies a more elaborate name.

## 71. Further reevaluations and architectural convergence

### 71.1 The harmonic sampler and the controller should remain different mathematical objects

RC-429's explicit stationary distribution is a useful recovery. It supplies a controlled exploration baseline, not an optimal policy for deciding which computation to buy.

For a finite Markov kernel P and distribution q, detailed balance \(q_iP_{ij}=q_jP_{ji}\) implies stationarity by summing over i. It does not by itself imply convergence from every initial state. The identity kernel preserves every distribution and never moves. Irreducibility, periodicity and actual mixing behavior must be treated according to the selected setting. A changing candidate graph or policy is a new subject, not a stationary process merely because each instantaneous kernel has some stationary law.

For action selection, a different construction is available. On a fixed finite action set, positive prior q, utility U and \(\beta>0\), maximizing

\[
\sum_a p_aU_a-\beta^{-1}\operatorname{KL}(p\|q)
\]

has solution \(p_a^*=q_a e^{\beta U_a}/Z\). Indeed the objective equals \(\beta^{-1}(\log Z-\operatorname{KL}(p\|p^*))\), which is maximized at \(p^*\). This is direct mathematical reasoning for the selected finite model, not a derivation of the utility function or a Loom numeric implementation. A zero prior excludes an action; a policy should not then claim it explores every option. Numeric realization of exponentials remains subject to Loom's chosen numeric contracts.

This gives three deliberately separate consumers: a sampler explores; a controller selects computations using declared utilities and costs; a checker validates any mathematical consequence those computations produce. One can improve without improving the others. The optional controller must also preserve required progress and resource isolation rather than take correctness-essential work out of the schedule.

**Updated assessment:** keep RC-429 and RC-430 as distinct, connectable constructions. Do not merge them into a “harmonic meta-controller” whose useful behavior is assumed from stationarity.

### 71.2 Three memory planes clarify the importer/MM relationship

The archive, the reasoning workspace, and the executable runtime solve different memory problems [CS-S1, lines 301–336]. These are conceptual roles, not a compulsory physical memory hierarchy.

**Mathematical archive.** Immutable declarations, expressions, proofs, model witnesses and their exact content relationships can use shared DAG storage and cold retrieval. Re-encoding or moving a payload does not automatically change its mathematical meaning, but fidelity and collision-safe identity handling must be maintained. Missing content may block a consumer that needs to recheck it.

**Reasoning workspace.** Decoded structures, indexes, candidate matches, proof search and query plans can often be discarded or recomputed. Their result identities, support and availability need not all have the same lifetime. An expensive but disposable query index is not a new adopted mathematical fact. A pinned SSG remains the Session Structure Graph—the selected environment—not the mutable cache itself.

**Executable runtime.** Values obey admitted move/borrow/duplicate/discard and failure/cleanup contracts. Physical sharing of immutable proof syntax in the compiler does not grant a Loom program permission to duplicate an owned handle. Conversely, implementing ordinary archive sharing does not require resolving all runtime RC/arena design choices first.

MG, SSG and PSG name mathematical/environment/program roles rather than three allocator technologies. A useful implementation can share existing immutable storage across them while keeping authority and lifetime boundaries distinct. Preserve the earlier rule that physical layout does not select semantic usage.

The positive extension is an **evidence working-set policy**: a program can retain a checked conclusion and exact provenance while allowing large proof bodies to go cold under an admitted policy. A later request for an inspectable derivation can trigger retrieval or select another supported proof from RC-506. This is more flexible than either retaining every proof tree in every session or treating eviction as loss of mathematical truth.

### 71.3 Resource-bound certificates can reduce unnecessary verification work

One current compiler review supplies a useful bridge back to the research ledger without changing its authority. Under the particular copy-left set-union account, let M count materialized memberships and U count union attempts. A join of finite sets A and B charges

\[
\Delta M=|A|+|B\setminus A|=|A\cup B|,
\qquad\Delta U=|B|.
\]

Consequently \(\Delta U\le\Delta M\), including successfully processed prefixes when B has no duplicate visits. Under cumulative no-refund lifetimes and immediate failure propagation, the corresponding whole-build relationship explains why a larger U ceiling cannot be the first rejecting limit while the smaller M ceiling remains satisfied. The supplied September 12 review makes this source-specific argument and retains injected-limit guard tests [CS-S9, section 2].

**New synthesis, not a new compiler mandate:** a source-bound inequality can be a reusable answer to a testing/planning question: “Can this default boundary be reached first?” It can justify replacing a fruitless search for an impossible fixture with a proof of masking plus an appropriate direct test. This connects RC-141/149/156/246 to certificate-producing analysis.

The relationship depends on implementation choices. Reusing a mutable left set instead of charging its copy allows repeated duplicate-only unions to perform attempts without corresponding new memberships. The earlier theorem then loses applicability, even if every individual union remains mathematically correct. A cost certificate belongs to the exact algorithm/policy assumptions, not just the input's set-theoretic meaning.

Do not merge all budgets into one scalar or reinterpret logical charges as bytes of physical memory. Similarly, reducing proof storage need not reduce checker work, and reusing a mathematical result need not satisfy an independently mandated reconstruction. This record supplies a method for obtaining more informative evidence, not permission to waive existing checks.

### 71.4 A failed request can produce a reusable obstruction

RC-013/016/170/477 should distinguish four outcomes: invalid input, unsupported method, insufficient evidence/resources, and a proved obstruction to a specified construction. Only the last supplies negative mathematical evidence about that construction.

For example, an exact edge-length-preserving metric completion cannot retain an edge of length 10 together with an alternate path of length 2 between its endpoints. Those fixed relationships are an obstruction to that completion request. They do not prove that the original optimization problem is invalid or that another geometric representation is impossible. Removing one of the supporting fixed edges invalidates this particular obstruction; it does not prove that all other obstructions disappeared.

The Lean analogue is equally important. Encountering an unsupported dependent constructor supplies a reason that the selected bridge has no derivation for this request. It does not prove that no sound interpretation exists. A genuinely ill-scoped source term is a different result, and running out of normalization budget is different again.

Preserving these distinctions makes the old proof-aware editor and acquisition planner more ambitious in a controlled way: they can identify which premise or representation feature would make a blocked route worth reconsidering. They need not repeatedly rerun unchanged failed work, invent a universal solver, or discard the original source.

### 71.5 Convergence appendix: recover an idea without redesigning what is already addressed

The separately retrieved target candidate CS-D1 provides exact documentary matches for several recovered mechanisms. This is **navigation and comparison**, not a new authority assessment. It does not convert historical code into current implementation or decide which later adoption records govern the candidate.

| Recovery mechanism | Matching selected document passage | What the comparison establishes |
|---|---|---|
| RC-500: specialization needs complete selected meaning | TARGET-GEN-004 | The candidate separates semantic specialization, authorization, build recipe and actual artifact; a changed proof need not rename the semantic specialization |
| RC-461/500: recursive groups publish atomically | TARGET-GEN-003 | The candidate reserves exact group/member identities, distinguishes same-key recursion and unsupported polymorphic recursion, and forbids incomplete cache publication |
| RC-457/465/469: substitutions retain sorts/models/domains | TARGET-PIPE-004/005 and TARGET-GEN-003 | The candidate already names exact model-sort projections, domain obligations and the no-erasable-obligation boundary |
| RC-484/485: realization cannot choose earlier semantics | TARGET-PIPE sequence and TARGET-GEN-007 | Semantic admissibility precedes physical sharing/representation, which requires its own correspondence |
| RC-501: shared lowering, distinct deployment | AOT milestone and backend-legal LIR route | Shared validated native contracts are a compatible destination; current completion is not inferred |

The historical Code Review source contains AOT and JIT backends holding `CraneliftCodegenState` and delegating node translation to that shared state [CS-S3, exact text locators in metadata]. That strengthens RC-501's implementation lineage. It is not a reason to restore direct legacy PCG lowering, host-only linker selection, or name-based binding fallbacks. Recover the shared-lowering insight under the current architecture's applicable contracts.

**Decision for this ledger:** mark these as documentary convergence or historical implementation leads, not extra new RCs. Future work can follow the existing answer and inspect the real remaining gap rather than repeatedly rediscover the same design.

### 71.6 What does not need reevaluation as a universal promise

The positive constructions above do not restore universal greedy compiler scheduling, unrestricted proof-preserving zippers, equality of arbitrary algorithms from spectral/derived invariants, or a universal optimal allocation method. Those claims remain unsupported at that scope.

What changes is the constructive alternative. Restricted exact quotienting can earn an equality-like grouping. A derived context can earn an incremental summary law. An explicit filtered chain contraction can earn a selected persistence transport. A join tree can earn exact global reconstruction. A trusted proof transformation can earn a cheaper representation of the same claim. The rejected global slogan is not the most useful endpoint of the review; the applicable construction is.

## 72. Discriminating experiments and development consequences

### 72.1 The strongest first integration: a small Lean interpretation reused by two clients

Keep the genuine importer experiment from Draft9, but give it a sharper output: one authentic pinned Lean declaration closure, its retained elaborated syntax, a selected Boolean-model interpretation, and a correspondence derivation checked independently from the translation producer. Reuse one law through two ordinary selected model instances. The negative mutates a model receiver, operation, universe or binder while preserving names and parseable structure.

This experiment still requires actual Lean/export/checker execution that was **not performed here**. It should also name its source proof-validation policy and allowed assumptions. A schematic correspondence certificate is preparation for that experiment, not its completion.

### 72.2 The most economical new mathematical library experiment: contexts plus summaries

For one positive-polynomial tree description, derive map and one-hole frames. Establish the context/fold equation, then evaluate replacement summaries using cached siblings. Compare with full re-folding, and distinguish root rebuilding, path length, cached summary size and runtime allocation. Include a shared-subtree one-occurrence edit and an algebra for which order matters.

This can begin with a concrete datatype. General source-level constructor polymorphism or a universal Navigator is not a prerequisite. If a current semantic representation already expresses the description and its operations, use it rather than creating another independent recipe AST.

### 72.3 The most useful rehabilitation of equivalence grouping: a finite closed machine

Start with an explicit finite transition table. Produce the stable quotient and check its relation to the table independently. Then use it to compress repeated exploration while retaining exactly the observations selected for that experiment. Deliberately omit one action or change one transition and require the old quotient claim to fail.

Only after that succeeds should the experiment ask whether an abstracted program fragment has a proved relationship to the finite machine. A time-limited sample of an arbitrary program is not that proof.

### 72.4 Two solver experiments, neither a preview prerequisite

For a small explicit move graph, compare direct threshold connectivity with spanning-forest barrier queries, then return a path/cut pair. Charge graph construction and certificate coverage, not only the final query. Include the constant-shift no-effect control.

For a small constraint network, compare singleton propagation, relational separator messages and exhaustive global checking. Include the odd cycle and one exact join-tree instance with weighted witnesses. Select the method because it improves a concrete receiving question, not because a sheaf or topology label is intrinsically superior.

### 72.5 Evidence optimization should begin with one fixed fragment

The polynomial example is an inexpensive sanity control, not a performance result. The next separately selected experiment can use an actual syzygy-module implementation on a small pinned polynomial fragment, compare a term-order normal representative with an explicit cost-guided candidate, and independently check the fixed certificate identity. Report the transform's cost and the checker/retrieval savings, including cases where the new representation is worse.

None of these experiments belongs on the ordinary Foundation dependency path merely because the ledger records it. The architecture can preserve the interfaces and revisit them at the first actual consumer.

## 73. Sources, reference evidence and delivery boundary

### 73.1 Primary-source checks

The following references were inspected on 2026-09-12. The scope descriptions distinguish reading a definition/abstract from implementing or formally validating the research. No external paper is adopted as a Loom contract. Full third-party articles are not redistributed in the package.

**CS-E01 — CompCert, `Behaviors` and `Smallstep` formal development.**

<https://compcert.org/doc/html/compcert.common.Behaviors.html>

<https://compcert.org/doc/html/compcert.common.Smallstep.html>

Inspected the behavior/simulation statements, including the distinction between allowed source behaviors and target behaviors for safe source programs. Used as a formal-methods precedent for §65, not as Loom's operational semantics or a proof of this increment's implementation.

**CS-E02 — Archive of Formal Proofs, Gröbner Bases, `Syzygy` theory.**

<https://isa-afp.org/browser_info/current/AFP/Groebner_Bases/Syzygy.html>

Inspected the definitions of represented module elements and syzygies and their algebraic closure. Supports the established syzygy-module setting. The toy control only checks explicit polynomial identities; it does not implement the formalized basis algorithms or assert cost-minimal normal forms.

**CS-E03 — Abbott, Altenkirch, McBride and Ghani, “∂ for Data: Differentiating Data Structures,” 2005.**

<https://journals.sagepub.com/doi/abs/10.3233/FUN-2005-651-202>

Inspected the publisher's abstract and bibliographic information, not the paywalled full article. It identifies datatype derivatives with one-hole contexts in the container setting. The binary-tree and summary equations in this increment are explicitly derived special cases, not uninspected claims from the paper.

**CS-E04 — Cai, Giarrusso, Rendel and Ostermann, “A Theory of Changes for Higher-Order Languages: Incrementalizing λ-Calculi by Static Differentiation,” arXiv:1312.0658.**

<https://arxiv.org/abs/1312.0658>

<https://arxiv.org/pdf/1312.0658>

Inspected the abstract and selected paper discussion of change structures and incrementalization. Used to distinguish function-change derivatives from datatype-hole derivatives. No proof translation or runtime implementation from this work is claimed.

**CS-E05 — Ranzato and Tapparo, “Generalizing the Paige–Tarjan Algorithm by Abstract Interpretation,” arXiv:cs/0612120v2, 2006.**

<https://arxiv.org/abs/cs/0612120v2>

<https://arxiv.org/html/cs/0612120>

Inspected its introduction and stable-partition/strong-preservation account. Supports the established connection between abstract interpretation and exact state refinement. RC-505 specifies a smaller deterministic total finite machine with its own direct induction argument and independent table checker.

**CS-E06 — Lean reference manual, “Validating Proofs,” together with the functions/universes reference sections.**

<https://lean-lang.org/doc/reference/latest/ValidatingProofs/>

<https://lean-lang.org/doc/reference/latest/The-Type-System/Functions/>

<https://lean-lang.org/doc/reference/latest/The-Type-System/Universes/>

Inspected proof validation, assumptions, statement meaning and selected checking routes, plus the source constructs relevant to the bridge discussion. These moving documentation pages are dated research inputs, not a pinned executable Lean toolchain. No authentic export or external proof checker was run.

**CS-E07 — Smirnov and Morozov, “Triplet Merge Trees,” author-hosted chapter.**

<https://www.mrzv.org/publications/triplet-merge-trees/topo-book/>

Inspected the graph/sublevel construction, merge representation and persistence-pair distinction, including the relevant figure as a PDF screenshot. The spanning-forest bottleneck theorem and path/cut argument are supplied directly in §69. No efficiency claim about an implicit TSP move graph is inherited.

**CS-E08 — Dłotko and Wagner, “Computing Homology and Persistent Homology Using Iterated Morse Decomposition,” arXiv:1210.1429v2, 2012.**

<https://arxiv.org/abs/1210.1429v2>

<https://arxiv.org/html/1210.1429v2>

Inspected the filtration-compatible cancellation discussion and its distinction from ordinary homology reduction. The executed example only compares component profiles of a two-vertex graph; it is not a general filtered-chain contraction verifier.

**CS-E09 — Ghrist and Riess, “Cellular Sheaves of Lattices and the Tarski Laplacian,” arXiv:2007.04099v2; HHA 24(1), 2022.**

<https://arxiv.org/abs/2007.04099v2>

<https://arxiv.org/html/2007.04099>

Inspected the lattice/Galois setting, sections, fixed-point formulation and finite-stabilization hypotheses. The package checks a powerset adjunction and finite relations, not a complete implementation of this sheaf theory. Nonempty abstract data is not automatically a concrete solution to the original constraint problem.

**CS-E10 — Xiao Hu, “Output-Optimal Algorithms for Join-Aggregate Queries,” arXiv:2406.05536v5, 2025.**

<https://arxiv.org/abs/2406.05536v5>

<https://arxiv.org/html/2406.05536>

Inspected the acyclic join/aggregate setting and the distinction between query structure, input and output costs. Used as related primary context for the exact separator construction, not as a general linear-time claim or an implemented Loom algorithm.

### 73.2 Executed miniature evidence

Fourteen Python reference groups ran under ordinary Python, `-O`, and `-OO`. The three final JSON outputs are byte-identical. Every acceptance condition uses explicit failure checks, not Python assertions. The source, commands, interpreter identity and output hashes are included in `controls/execution-receipt.json`.

| Group | Executed scope | Important limit |
|---|---|---|
| Fixed polynomial certificates | 125 explicit perturbations; one 7-to-2 support reduction; wrong-certificate negative | No general Gröbner computation or cost optimum |
| Simulation directions | Good-path existence versus bad target behavior, divergence and middle-subject mismatch | Counterexamples to insufficient schemas, not a compiler proof |
| Zipper summaries | 102 trees, 654 focuses, 1,962 fold/context checks | Tiny immutable trees; no Loom runtime or allocation measurement |
| Lean-bridge skeleton | 16 substitution squares, four model-specialized evaluations; receiver, level, binder and context negatives | Two toy encodings and explicit finite model tables; not Lean parsing or proof checking |
| Exact finite quotient | Five-state/two-action quotient; independent stability check; 3,577 bounded-word comparisons | Complete finite table only; no unbounded program equality |
| Barrier constructions | 5,184 graph/cost cases; 82,944 pair values and 331,776 triangle-style comparisons | Four vertices, exact small integer costs |
| Barrier certificates | Path/cut, scope change, sampled-graph upper bound, 256 enclosure checks and 16 constant-shift controls | No large implicit graph or numerical performance result |
| Filtered cancellation | Equal- versus unequal-grade component profiles | H₀ miniature, not a general chain-map checker |
| Separator joins | 256 relation-pair weighted optima with reconstructed witnesses; odd-cycle control | Finite two-bag relation model |
| Galois connection | 32 direct-image/inverse-image adjunction cases | No general Tarski-Laplacian implementation |
| Evidence portfolios | Alternate support, policy/model separation, grounded and ungrounded cycles | Toy availability/admission model |
| Sampler versus policy | Exact rational stationary kernels; nonmixing identity control; distinct action reweighting | No controller learning or mixing-time theorem |
| Masked resource guard | 1,024 unions, 2,560 successful right-set prefixes; changed-construction counterexample | Conditional mathematical cost model, no compiler execution |
| Required observations | Result equality versus trace inequality; optimum subject rebasing counterexample | Illustrative finite outcomes |

Finite tests preserve discriminators and cross-check implementations of the miniature models. The general mathematical claims rely on their stated arguments and hypotheses, not on extending those finite counts into universal evidence. In particular, the schematic Lean translation is intentionally not independent evidence for a real exporter or compiler.

### 73.3 What remains unestablished

No Lean kernel, authentic Lean exporter, Rust compiler, Loom program, native MM implementation, general syzygy solver or solver controller was executed for this increment. No performance, physical-memory, or production-conformance result is claimed. The literal mathematical examples use exact integers/rationals; they do not introduce a floating-point language foundation.

The cited target candidate was read for documentary convergence only. No current route, gate completion, version adoption or implementation permission was changed. The source-specific accounting theorem is retained as a conditional analytical example, not a new acceptance of a checkout.

### 73.4 Preservation and delivery

Draft10 replaces only the predecessor's entry frontmatter and appends §§64–73. Every byte from Draft9's `## 0. Authority boundary` heading through the end of that predecessor is preserved, including historical assessments, sources, caveats and prior evidence descriptions. RC-503–RC-506 are the only new record identities.

The package contains the complete successor, this focused increment, the exact Draft9 predecessor, the focal synthesis, selectively consulted historical sources, the target comparison input, an additive documentary patch, source/record locators, explicit reassessment relationships, and the reference source/results/receipt. Documentary checks confirm preservation, the record inventory and the patch roundtrip. They do not validate every inherited historical claim or turn earlier external citations into current evidence.

**Resulting design direction:** maintain exact subjects, then earn useful transformations through the particular correspondence a consumer needs. The strongest newly executable mathematical candidates are context-driven summary updates and stable finite quotients. The Lean bridge supplies a route to reusing imported mathematics; evidence portfolios and explicit memory roles supply a route to keeping that reuse practical. The topology and gluing constructions remain valuable specialized tools—not compulsory metaphors for the whole compiler.
