# Loom recovery: Rosalind second pass, Joanna, and the early ESF

**Draft 11 additions only.** Ten new construction records and 28 reassessment groups; the original ledger and source transcripts remain separate.

# 74. Four-conversation recovery and a second reading of Rosalind

**Revision date:** 2026-09-12. **Lane:** historical research recovery and proposed reconstruction. This increment does not modify Loom's compiler, select source syntax, adopt an optimizer, change a resource limit, establish a gate, or authorize publication. Its positive constructions are present reconstructions, not claims that the historical code already implemented them.

## 74.1 The requested source basis

| Key | Exact source | Coverage and character |
|---|---|---|
| LSR | `Loom Language Specification Received.md` | Ten exchanges, 685 raw lines. Binary decomposition, motion summaries, benchmark reports, EquivalentStructureFinder, mathematical import, cost models, and effect handlers. |
| CSP | `Loom Compiler Specification and Progress(1).md` | Ten exchanges, 851 raw lines. Matroid/greedoid interfaces, substantial historical Rust concatenations, rewrite feasibility, cost claims, and reverse-engineering/publication assertions. |
| JO | `Joanna(1).md` | Four exchanges, 221 raw lines. Large embedded specifications and conversations about the compiler, SRE, LoomLab, sheaves, attention, controller switching, and compression. |
| RO | `Rosalind(1).md` | Ten exchanges, 558 raw lines. Parser/recovery coordination, Hermit factorization, proof-carrying transitions, Warp, compact communication, witness programming, and redevelopment. |

The four originals total 1,783,038 bytes. Several raw lines contain entire specifications or code concatenations. The package indexes all 34 prompt/response exchanges and every raw line's exact byte interval. Response sequences and the subject-bearing embedded sections were read; embedded code was selectively inspected for mechanisms and counterexamples, not compiled or exhaustively audited. A historical file path is a recovery lead, not proof that the file exists in today's compiler. `metadata/historical_path_leads.json` preserves 363 source/line/path leads with that limitation.

The earlier Rosalind recovery used a PDF source and contributed to RC-123–RC-191. The newly supplied Markdown is a separate exact input. Prior skepticism is not used as a reason to skip it. Conversely, a more generous reconstruction does not convert a false old assertion into a historical result.

Throughout this increment:

- **Source account** describes what the conversations say.
- **Reconstruction** supplies a corrected mathematical object, algorithm, interface, or experiment.
- **Reference evidence** concerns the accompanying finite Python models only.

These three layers should remain distinguishable when later copying an idea into a specification or implementation proposal.

## 74.2 Two different Draft 10s must not be silently merged by record number

The Library contains two distinct Draft 10 documents, both descended from Draft 9. This successor continues the later generated branch, named **D10-M** here, with SHA-256 `9f273eec5e57df794d9e0816a18620660b94851047587a943540fd4f694441fb`. Its full body from the actual authority heading onward is preserved byte-for-byte. The parallel branch, **D10-P**, SHA-256 `5c4140ef066142ca27cfd93a0765303ae3a83d380ec131a7c3d899718a1a9e4b`, is retained whole in the companion package.

Their first 502 records share the same lineage, but their final identifiers are not all interchangeable:

| Identifier | D10-M, the continued branch | D10-P, the preserved parallel branch |
|---|---|---|
| RC-503 | Claim-preserving evidence transformation | Closely overlapping evidence-transformation synthesis |
| RC-504 | Datatype contexts and incremental fold summaries | Closely overlapping Navigator synthesis, with additional telescope discussion |
| RC-505 | Exact finite operation-stable quotients | Directional correspondence composition |
| RC-506 | Alternative evidence portfolios | Evidence materialization/residency planning |

Unqualified RC references below refer to D10-M. References such as **D10-P:RC-506** deliberately preserve the parallel meaning. No old record is renumbered or overwritten. Section 81 retains the distinct useful contributions of the parallel branch in a crosswalk. Ten new primary records, **RC-507–RC-516**, are added below; the 28 dated reassessment groups are amendments and cross-references, not another 28 record identities.

## 74.3 What the second pass changes

The most useful historical intuitions survive after replacing their overclaims:

**Repeated computation** becomes a summary algebra with an explicit observation contract, not an automatic license to replace a walk with one transform power.

**Factor the problem** becomes interface-conditioned dynamic programming and contextual equivalence, not arithmetic factorization of the city count.

**A sheaf measures consistency** becomes an exact affine linear problem, with a witness or a dual obstruction when that linear interpretation is justified.

**Structural attention** becomes a menu of specified kernels, polynomial parameterizations, and symmetry-respecting choices, rather than identifying softmax, diffusion, optimal transport, and functoriality.

**Witness programming** becomes reusable evidence about exact outputs and consumers, not a new spelling that delegates the missing proof to SRE.

**Semantic patches** become partial, guarded transformations with explicit merge obligations, not a promise that every commuting pair is a valid combined change.

These recoveries are worth pursuing as concrete mathematical/library experiments. None requires adding the entire research apparatus to the Foundation execution route.

# 75. Ten new construction records

## RC-507 — Prefix-aware block summaries can preserve checked arithmetic, not merely final values

**Source:** LSR T1–T2, raw L7–128; repeated transformation and binary decomposition. **Lineage:** RC-134, RC-208–RC-210, RC-266, RC-437, RC-504. **Disposition:** RECOVER-CONSTRUCTION; RECOVER-EXPERIMENT.

**Source account.** The proposed recursive power divides the exponent, computes `half`, and returns either `half` or `compose(half, base)`. The displayed program omits the squaring step. Separately, the conversation treats equality of final movement states as sufficient for the optimization and calls all overhead temporary FFI debt.

**Reconstruction.** Correct exponentiation by squaring is useful, but the summary must preserve the observations that the consumer actually requires. For a sequence of integer increments, final displacement alone cannot establish whether an ordered checked execution overflows. A block can instead carry

\[
\sigma(w)=(s,\ell,h),
\]

where \(s\) is its total increment and \(\ell,h\) are its least and greatest prefix sums, including the empty prefix. Concatenation has the exact operation

\[
(s_1,\ell_1,h_1)\odot(s_2,\ell_2,h_2)
=(s_1+s_2,\min(\ell_1,s_1+\ell_2),\max(h_1,s_1+h_2)).
\]

The identity is \((0,0,0)\). The formula follows by splitting the concatenated prefixes into prefixes of the first block and the first total plus prefixes of the second. It therefore establishes both homomorphism from words and associativity, rather than merely naming the triple a monoid.

For a starting value \(x\) already in the carrier interval \([L,U]\), every checked addition succeeds exactly when

\[
L\le x+\ell\quad\text{and}\quad x+h\le U.
\]

If that condition holds, the final result is \(x+s\). A block with increments `(1,-1)` has net zero but is not safe from \(x=U\). A summary retaining only its total misses this distinction.

**Positive use.** Repeated copies of a fixed block can be summarized by binary powering in logarithmically many summary compositions. A summary tree can also locate the first failing leaf: skip a left block only after its whole guard succeeds, update the running value, and descend into the first block whose guard fails. This retains failure position for this deterministic increment model without executing every successful addition.

This does not preserve arbitrary per-step I/O, allocation events, or quotas merely because the final arithmetic agrees. Such observations must either be unobservable under the selected contract or be represented by additional suitable summaries. Prefix sums may require wider or arbitrary-precision arithmetic during checking; the mathematical construction does not promise that a bounded Loom `Int` or `Rational` can hold every summary. Bit complexity and the chosen summary implementation belong in its realization cost.

**Discriminators.** Exhaustive small words compare the summary guard with sequential checked execution; the zero-net-overflow mutant rejects. Also avoid an unused final square in a machine-bounded power implementation: `100^1` fits a signed 8-bit toy carrier although the unnecessary square `100*100` does not. This is a control on the algorithm, not a proposal for an 8-bit Loom default.

## RC-508 — Grammar-lifted transducer summaries recover the dragon experiment without assuming an autonomous repeated step

**Source:** LSR T1–T6, especially L7, L38 and L297–454. **Lineage:** RC-208–RC-210, RC-218, RC-504, RC-507. **Disposition:** RECOVER-CONSTRUCTION; RECOVER-EXPERIMENT; historical speed claims remain unverified.

**Source account.** Euler 220 is presented as repetition of one monoid transformation, with unrotated coordinate addition and XOR for direction. The reported runtimes are then used as evidence for a general discovery engine.

**Reconstruction.** A local planar motion with quarter turns has summary \((r,v)\), where \(r\in\mathbb Z/4\mathbb Z\) and \(v\in\mathbb Z^2\). Executing block 1 followed by block 2 composes as

\[
(r_1,v_1)\odot(r_2,v_2)
=(r_1+r_2\bmod4,\ v_1+\operatorname{Rot}(r_1)v_2).
\]

This is the semidirect-product rule for orientation acting on displacement. With clockwise quarter turns, \(\operatorname{Rot}(1)(0,1)=(1,0)\). XOR is not addition modulo four: two right turns produce a half-turn, not zero turns.

A *fixed* command block can be powered with this monoid. The dragon curve, however, comes from a substitution grammar, not a single constant transition applied at every forward step. The official problem gives `D0 = Fa`, `a → aRbFR`, and `b → LFaLb`; only `F` advances the cursor [B11-E01].

Lift the motion summary through the grammar. For each symbol and expansion depth, retain the expanded block's forward-step count and motion. The summary for a production is the ordered composition of its children's summaries. A prefix query walks only the blocks intersecting its requested cutoff, skipping a whole block when the remaining requested forward count is larger than that block's count. At equality, descend when the observation includes heading immediately after the last requested `F`: trailing rotations of the full block are not part of that stopped trace.

For this fixed grammar, construction uses a bounded number of summaries per depth; a prefix query follows a bounded number of production children per level. This is a source-specific logarithmic-depth mechanism, not a theorem that arbitrary recursive programs have logarithmic algorithms. Several queries can share the depth table. A streaming variant can trade retained tables for recomputation where that is useful.

**Reference evidence.** The implementation checks all 2,058 prefixes for depths 0–10 against explicitly expanded words, including heading. It reproduces the official depth-10, 500-step coordinate `(18,16)`. It computes depth 50 at \(10^{12}\) forward steps as `(139776,963904)`, using 92 recursive query visits after table preparation. The latter is a new reference computation, not an independent published-answer comparison, a historical benchmark reproduction, or execution of Loom's old transformer.

**Why retain it.** This gives the historical experiment an actual transferable interface: a grammar homomorphism into a summary algebra. Adding RC-507-style prefix envelopes to the motion summary is a plausible next construction for selected checked coordinates. Producing every visited point still requires output proportional to the requested sequence; an endpoint query and a full drawing are different consumers.

## RC-509 — Boundary-cost functions define consumer-relative equivalence of subproblems

**Source:** RO T3 L98–145; JO's decomposition/blackboard material. **Lineage:** RC-159–RC-165, RC-224, RC-238, RC-419, RC-505; D10-P:RC-505. **Disposition:** RECOVER-CONSTRUCTION; RECOVER-EXPERIMENT.

**Source account.** The “Goldbach-TSP” idea calls some city counts prime and others composite, and suggests that solving small clusters plus bridges solves the whole instance. The valuable intent is factorization; the arithmetic analogy and unconditional composition claim do not establish it.

**Reconstruction.** A subproblem is useful to a larger context through an interface, not merely through its independently best closed solution. Let \(C_X(b)\) be the least internal cost of subproblem \(X\) under boundary state \(b\), with \(+\infty\) for impossible states. Let \(E(b)\) be the compatible exterior contribution. In a decomposition where this interface is sufficient,

\[
\operatorname{OPT}(X\bowtie E)=\min_b\bigl(C_X(b)+E(b)\bigr).
\]

Therefore equal boundary-cost functions are interchangeable for this value consumer. A common additive shift \(C_Y(b)=C_X(b)+k\) shifts every compatible optimum by \(k\) and preserves boundary minimizers. It can be normalized for reuse, provided the offset and finite/infinite pattern remain attached.

Conversely, when the context class can force each individual boundary state, equality of the value in *every* such context forces equality of the boundary tables. If contexts cannot distinguish every state, a coarser equivalence may suffice. This connects finite behavioral quotients to a solver-facing notion of contextual equivalence without inventing a universal algorithm hash.

**The Hermit construction.** Remove one vertex \(h\) from a Hamiltonian cycle. What remains is a Hamiltonian path through the other vertices, with endpoints \(u,v\). Consequently, for a complete symmetric cost matrix,

\[
\operatorname{OPT}(V\cup\{h\})=
\min_{u\ne v}\bigl(c(h,u)+H_V(u,v)+c(v,h)\bigr),
\]

where \(H_V(u,v)\) is the exact endpoint-conditioned Hamiltonian-path cost. No geometric remoteness assumption is needed for this identity. Remoteness might make a small subset of boundary states attractive; that is a separate pruning theorem or heuristic.

The reference checks the identity on 729 four-vertex matrices. Two triangles can have equal closed-tour optimum 6 yet yield exterior-context costs 4 and 5. Their closed optima are insufficient summaries. This is a precise reason not to splice independent cluster tours blindly.

**Scaling direction.** For several clusters or separators, the boundary must retain all required degree, connectivity, and compatibility information, including prevention of premature subtours. The number and structure of boundary states—not only the number of cities—determine usefulness. A retained witness map is additionally required when the consumer needs an actual tour, a particular tie policy, or an ownership-bearing executable result. The experiment does not claim a general polynomial-time TSP solver.

## RC-510 — Quantitative correspondence should compose as an ordered bound transformer

**Source:** LSR T2 exact/heuristic switch; CSP T10 exact-to-approximate substitution; JO SRE distortion and cost models. **Lineage:** RC-134, RC-146–RC-147, RC-214, RC-310, RC-377; D10-P:RC-505. **Disposition:** RECOVER-CONSTRUCTION; RECOVER-INTERFACE.

**Source account.** A transformation receives an `Exact` or `Heuristic` flag and an approximation number; the planner then treats it as another path. Elsewhere, program-size compression is used as “distortion.”

**Reconstruction.** A quantitative edge states its actual mathematical subject, premises, reconstruction direction, and error/bound relationship. For a nonnegative error quantity, a useful family is

\[
\epsilon_{\mathrm{out}}\le a\epsilon_{\mathrm{in}}+b,
\qquad a,b\ge0.
\]

Two such edges compose by substitution:

\[
(a_2,b_2)\circ(a_1,b_1)=(a_2a_1,\ a_2b_1+b_2).
\]

This small algebra permits compositional accounting of certified approximation or stability, when its hypotheses really apply. It is not a universal description of every approximation theorem. A contraction, relative error, additive objective bound, probabilistic confidence, and feasible-witness reconstruction are different contracts. A probabilistic chain additionally needs the applicable dependence/union-bound argument; multiplying displayed confidence values without one is not justified.

For minimization with a verified affine objective correspondence \(c=a g+b\), \(a>0\), objective ordering is preserved. Approximation ratios need not be. In a reference example, transformed optimum 1 and candidate 2 have ratio 2; translating both by \(-0.9\) leaves positive costs 0.1 and 1.1, whose ratio is 11. A constant-offset exact representation therefore does not automatically preserve a multiplicative approximation theorem.

**Positive planner design.** A path can carry a small composition of applicable bounds, an exact witness-reconstruction recipe, and a separate execution-cost estimate. The consumer selects an acceptable result contract before the planner ranks eligible paths. Approximation may be selected explicitly; it must not silently replace a request for an exact answer merely because the instance is classified as difficult.

**Cost connection.** Representation construction, proof checking, data movement, and residual execution enter the selected cost model. Shared setup across repeated queries should not be charged anew as though each path were independent, nor ignored as though a theorem made it free. Syntactic size, predictive runtime, and semantic error remain separate measurements.

## RC-511 — Affine sheaf compatibility admits exact witnesses and dual obstruction certificates

**Source:** JO T2–T4's linear blackboard and cohomological-consistency claims; RO factorization/gluing. **Lineage:** RC-018–RC-019, RC-320, RC-323, RC-419, RC-420. **Disposition:** RECOVER-CONSTRUCTION; RECOVER-EXPERIMENT.

**Source account.** The conversations equate zero Laplacian energy with truth and use cohomology as a generic detector of an unsolved problem. Some passages reverse the role of zero first cohomology. The linear consistency intuition is nevertheless mathematically useful.

**Reconstruction.** A homogeneous linear sheaf problem \(\delta x=0\) always has the zero solution. Its existence cannot certify an arbitrary combinatorial assignment. Add the actual observations or demands instead: \(\delta x=b\), or a boundary-conditioned system \(A x=c\). This is an affine compatibility problem.

For a finite graph cochain complex over \(\mathbb Q\), a specified edge demand \(b\) is satisfiable exactly when it lies in the image of the coboundary. Equivalently, every vector \(y\) in the left nullspace satisfies \(y^T b=0\). Thus either an exact \(x\) proves compatibility, or a vector satisfying

\[
y^T\delta=0,\qquad y^Tb\ne0
\]

is a directly checkable obstruction. For the three-edge oriented cycle, demands `(1,1,-2)` admit vertex potentials `(0,1,2)`; `(1,1,-1)` are refuted by the cycle vector `(1,1,1)`.

In this one-dimensional cochain setting, the obstruction class lies in \(H^1=C^1/\operatorname{im}\delta^0\). On higher-dimensional complexes, one must also respect the cocycle condition and the applicable coboundary maps; an arbitrary edge vector is not automatically a cohomology class. The standard relation between harmonic cochains and cohomology belongs to the selected linear setting [B11-E04].

**A useful approximate result.** For a compatible finite-dimensional system, residual size bounds distance to the solution set only with conditioning information. On the orthogonal complement of the kernel,

\[
\operatorname{dist}(x,\mathrm{Sol})\le
\|Ax-c\|/\sigma_{\min}^{+}(A).
\]

Without a positive lower bound on the nonzero singular values, a small residual can coexist with a large state error. If the actual problem includes integrality, nonlinear predicates, or distinct witness domains, a linear solution is at most a relaxation until those obligations are separately satisfied.

**Positive use.** This is a credible small blackboard component: return an exact compatible state, an exact dual conflict, or a condition-qualified numerical enclosure. It can produce useful data for another solver without claiming that a sheaf Laplacian solves TSP. The first implementation experiment can be exact rational graph potentials, not a universal cohomology engine.

## RC-512 — Rational resolvent kernels offer a concrete alternative to spectral-softmax metaphors

**Source:** JO T3–T4 harmonic controller, Fiedler scores, heat-kernel/attention claims. **Lineage:** RC-319, RC-429–RC-430, RC-453. **Disposition:** RECOVER-CONSTRUCTION; RECOVER-EXPERIMENT.

**Source account.** Several different operators are called attention or diffusion and expected to inherit normalization, stability, or selection properties from that name. The actual computation and its invariant need to be selected.

**Reconstruction.** For a finite undirected graph with nonnegative rational edge weights, let \(L\) be its combinatorial Laplacian. For rational \(\tau\ge0\), define

\[
K_\tau=(I+\tau L)^{-1}.
\]

This is an exact rational matrix. It is symmetric, entrywise nonnegative, and has both row and column sums one. The inverse-modified-Laplacian construction is established mathematical work, not a new theorem claimed for Loom [B11-E05]. A short direct argument clarifies its fit: \(I+\tau L\) is positive definite; it maps the all-ones vector to itself; and its inverse preserves nonnegativity by the discrete minimum principle. If a solution had a negative minimum component while its input was nonnegative, that row of \((I+\tau L)x\) would be negative, a contradiction.

It therefore provides an exactly specified smoothing/exploration baseline without computing exponential functions or choosing a sign for an eigenvector. Under vertex relabeling by a permutation matrix \(P\),

\[
K_\tau(PLP^T)=P K_\tau(L)P^T.
\]

The controls verify these properties for 300 small graph/parameter cases, including disconnected graphs and \(\tau=0\).

**What this buys.** A caller can ask for graph-respecting redistribution with an exact mass-conservation contract. The system can compare it with a learned or heuristic decision policy rather than conflating the two. A chosen nonuniform prior can be addressed by a separately specified reversible generator and resolvent; uniform mass is not mandatory, but the proof changes with the generator.

This kernel is not identical to the heat kernel or softmax. Choosing it changes the mathematical service. Exact inversion can be expensive, can produce large rational numerators/denominators, and is not automatically executable in Loom's bounded Rational profile. Sparse application, approximations with residual bounds, or selected graph families are later realization questions. The finite reference is a kernel contract, not evidence that it discovers better algorithms.

## RC-513 — Symmetry should constrain policy outputs, not force an arbitrary canonical winner

**Source:** JO spectral partitioning and attention; RO symmetry/irreducibility and deterministic galaxy coordinates. **Lineage:** RC-164, RC-170–RC-171, RC-319, RC-429, RC-453, RC-505. **Disposition:** RECOVER-CONSTRUCTION; RECOVER-NEGATIVE; RECOVER-EXPERIMENT.

**Reconstruction.** A structural decision procedure should state whether relabeling the same mathematical input is required to relabel its answer. An automorphism of a completely symmetric four-cycle moves every vertex. A deterministic single-vertex answer invariant under that automorphism cannot exist: equivariance would require the chosen vertex to be fixed by the rotation.

The useful choices are not “break the theorem” or “give up.” Return the whole admissible orbit, a symmetry-respecting probability distribution, or a winner selected by an explicit additional tie-breaking structure. A label order or source identity can legitimately break symmetry, but then it is part of the decision context, not an intrinsic geometric discovery.

This also repairs the Fiedler-vector idea. Sign changes and repeated eigenspaces can change a raw eigenvector without changing the underlying graph. When the consumer needs a spectral subspace, a projector onto the complete selected eigenspace or a kernel function of the Laplacian is more appropriate than treating one basis vector as canonical authority. A proposed hard split still needs a stated policy for zero entries, multiplicity, and ties.

**Connection to the ledger.** Exact finite quotient classes can be queried without inventing a unique representative where the task does not require one. The rational resolvent in RC-512 provides one naturally equivariant operator. Evidence and semantic identities should retain the context actually used by a representative-selection policy, while measurements should distinguish equivalent relabelings from genuinely different instances.

The miniature proves the four-cycle impossibility by finite inspection and preserves its uniform orbit distribution. It does not establish numerical stability of a spectral implementation or general graph canonization.

## RC-514 — Polynomial feature lifting regrounds part of categorical attention

**Source:** JO T4, especially the embedded `Para(Vect)`/query-key-value discussion and cited categorical-attention paper. **Lineage:** RC-319, RC-430, RC-437, RC-483. **Disposition:** RECOVER-CONSTRUCTION; RECOVER-HYPOTHESIS.

**Source account.** Attention is presented as a linear parametric endofunctor, with softmax and layer composition expected to inherit the categorical laws. The cited paper itself limits its main treatment to linear components and discusses extensions for nonlinearities [B11-E07]. Even omitting softmax does not make the whole query-key circuit linear in the original input.

**Reconstruction.** With fixed weights and scalar input, `Q(x)=K(x)=x` yields score \(x^2\), and including `V(x)=x` yields \(x^3\). These are polynomial, not linear, functions. The positive repair is to retain an explicit feature lift. A degree-\(d\) polynomial map on a finite-dimensional input has a linear readout on the selected monomial or symmetric-tensor features:

\[
x\longmapsto\phi_{\le d}(x)
\longmapsto A\phi_{\le d}(x).
\]

The first arrow is not silently linear. A quadratic score can use \(x\otimes x\); cubic score-times-value terms can use the required degree-three features. Parameter products can likewise be made explicit. Composition of polynomial maps remains polynomial, with a degree bound that generally multiplies; the feature size can grow rapidly.

**Useful experiment.** Represent a small attention-like score circuit as a factored polynomial expression with exact rational parameters. Independently check the correspondence with its tensor-feature readout, then compare storage and evaluation cost. Do not eagerly expand every monomial if the circuit representation is smaller. This provides a genuine algebraic candidate for selected symbolic inference workloads, not a proof that dense polynomial expansion is a good neural architecture.

Softmax remains outside an exact finite polynomial representation. It can be retained as its own nonlinear operation, approximated only under an explicit domain/error contract, or replaced by a differently specified kernel such as RC-512. Calling it a lax functor without specifying the relevant objects, arrows, and coherence laws does not discharge the missing correspondence.

This is a generous recovery of the parameter-sharing and composition intuition: choose a category/representation in which the operations actually live, rather than reject the whole idea because the original linear claim was too broad.

## RC-515 — Structural patch interchange needs applicability and invariant transport

**Source:** RO T5–T6 Warp and intent-history discussion; CSP T7–T8 read/write transformation footprints. **Lineage:** RC-179–RC-183, RC-189, RC-503–RC-504. **Disposition:** RECOVER-CONSTRUCTION; RECOVER-EXPERIMENT.

**Source account.** Structural patches are said to commute, so merges become automatic; noncommuting changes coexist as “ghost states” until a law chooses the winner. Termination is also treated as though it implied invertibility.

**Reconstruction.** A patch is a partial state transformation with a precondition, a claimed postcondition, an exact source context, and an explicit changed region. A merge square needs both compositions to be defined and the selected combined invariant to hold. Equality of endpoints alone is insufficient.

Let valid states satisfy \(x+y\le1\), starting at `(0,0)`. Patch \(f\) sets \(x=1\); patch \(g\) sets \(y=1\). Each is individually valid on the original state, and their raw updates commute, but their combined endpoint `(1,1)` violates the invariant. Disjoint written fields do not eliminate an invariant coupling those fields.

An economical checker can use proved footprint independence plus preservation of the relevant invariant projection. Otherwise, apply the proposed composition in an isolated candidate and recheck the affected obligations. A patch enabled by a preceding patch should be rematched or transported to the new subject; merely rejecting every read-after-write is safe as a conservative filter but loses legitimate optimization sequences.

**Positive Warp role.** Retain alternative patch branches as explicit candidates, their derivations and failures, and an accepted projection back to ordinary source. This is an evidence-bearing structural layer over version control, not a need to replace Git before any benefit is available. A partial inverse is legitimate when the preimage information and applicability conditions are retained. A delete operation or constant overwrite is not invertible merely because it terminates.

Typed patch labels, explanatory narratives, and successful signature verification are distinct from authorization to mutate a protected branch. The patch checker need not infer policy from an agent's self-declared role. The reference includes the commuting-but-invalid merge counterexample; it does not implement a repository merger.

## RC-516 — Search diversity and compression require an explicit measure over semantic alternatives

**Source:** JO entropy, free-energy, MDL and mode-density material; RO Schism/curriculum and compact logograms. **Lineage:** RC-081, RC-153–RC-157, RC-170–RC-171, RC-301, RC-344, RC-391, RC-505. **Disposition:** RECOVER-CONSTRUCTION; RECOVER-EXPERIMENT.

**Reconstruction.** If two syntactic candidates are established equivalent for the selected observation contract, counting them twice can inflate an apparent diversity or coverage score without adding a different behavior. Define the equivalence subject and reference measure before interpreting entropy or compression as discovery progress.

Let \(\pi:P\to C\) map program descriptions to admitted semantic classes. A description prior \(q\) induces class mass

\[
\bar q(c)=\sum_{p:\pi(p)=c}q(p).
\]

Adding a second spelling of an existing candidate need not alter the class prior: split that class's former mass between the aliases. Uniformly assigning weight to each new spelling, however, changes the induced measure. That is a legitimate *different prior* when selected deliberately, not evidence of new semantic information.

The exact miniature starts with masses \(1/2,1/2\). Splitting the first spelling into two aliases of mass \(1/4\) preserves the class distribution. Uniformly weighting the three spellings changes it to \(2/3,1/3\).

**MDL connection.** A learned macro changes a description language. Its benefit should include the dictionary/model cost plus residual program cost, measured under the declared encoding and reuse horizon. Adding one name for each observed program can shorten each local display while making the complete model larger. A computable syntactic cost is still a useful selection heuristic; it is not Kolmogorov complexity, semantic distortion, or a runtime theorem.

Exact quotienting is available for some finite machines as in RC-505. For arbitrary programs, sampled agreement remains an empirical grouping and must not erase distinctions in proof or correctness checking. Diversity can be measured over a clearly labeled empirical feature space without pretending its classes are semantic equivalence classes.

**Positive use.** A research controller can distinguish discovery of a new behavior, acquisition of a new proof, a cheaper realization of an existing behavior, and a shorter description. All four can be useful. Collapsing them into one “functor count” or entropy number makes it impossible to determine what improved.

# 76. Twenty-eight dated reassessment groups

The following groups identify what is strengthened, narrowed, or reopened. They do not rewrite their predecessor records. A grouped reference indicates related records, not a claim that every historical source behind each record received a complete new audit.

## A01 — RC-128, RC-352 and RC-469: recover the witness bridge as a reusable producer contract

**Source:** RO T7, especially L347–396. Rosalind's `verify{sort,...}` is not merely another failed slogan. It identifies a genuine ergonomic goal: attach proof work to the producer once, then let ordinary consumers use the established result relationship.

The grounded form is a checked theorem about an exact implementation and selected comparator, plus a rule instantiating that theorem for the actual input and output. The theorem should establish `Sorted(result)` **and** the required input/output relation, ordinarily permutation preservation for sorting. A function returning the empty list on every input satisfies a bare sortedness assertion; it does not sort its input. A consumer taking the first element also needs nonemptiness and the corresponding ordering convention.

The compiler need not dynamically call a function named `prove_sorted` after every sort. Evidence may be erased under an admitted static contract, retained as a compact checked conclusion, or produced at runtime by a separately selected checker. Those are different realizations of the bridge. SRE can propose a proof opportunity, but its confidence is not the proof.

**Revised priority:** strong library/verification idiom, not a new mandatory `verify` syntax or a reason to make LoomLab a compiler prerequisite. This is one of the most valuable positive recoveries from Rosalind.

## A02 — RC-177, RC-178 and RC-482: distinguish a declared theorem from an evaluated example

**Source:** CSP law-verification pipeline and JO/RO proof rhetoric. Evaluating a law formula against one environment can be an exact check of that finite claim. It is not automatically proof of the universally quantified algebraic law needed for all optimizer instances.

Retain several honest evidence routes: a complete finite-carrier check, an independently checked imported proof, a structural derivation for a supported schema, or a proposition established by the program's selected guard. Each has a consumer and scope. A failed search is unresolved, not a theorem's negation. This distinction makes the witness bridge usable without restricting every law to one proof assistant.

**Useful negative control:** one implementation meets the displayed sample but violates another admitted input; a universal-law consumer must not accept the sample-only evidence. Existing finite model work is a possible future consumer, not evidence that this historical RTL evaluator already supplied that bridge.

## A03 — RC-123, RC-195 and RC-254: optimize for the consumer's necessary result, not a stronger intermediate

**Source:** RO's `min(sort(xs))` debate; LSR's ESF objectives. A particularly useful reworking is to ask what `min` actually requires. If the final request is only a minimum value of a nonempty list, an argmin scan can avoid producing an entire sorted list. The proof relates the scan's result to the same comparator and input, not to the spelling of a sorting algorithm.

If the request also observes a stable first representative among ties, an index witness, full ordering, effect order, or failure behavior, preserve those additional observations. “Both return a minimum value” can be too weak for the stronger consumer.

This suggests a small ESF experiment: one source composition, two allowed result contracts, and different justified realizations. It can demonstrate the structural benefit without a universal equivalent-structure search. The operational observation contract, not the goal of obtaining an impressive speedup, selects the permissible simplification.

## A04 — RC-372 and RC-437: semantic decomposition is a positive design, not proof that types are a mistake

**Source:** RO T7 and JO embedded foundational specifications. Preserve the distinction among carriers, operations, model witnesses, laws, and physical realization. The distinction is useful even when an external reader reasonably describes some resulting static judgments as typing.

Do not claim that a dependent function's signature alone magically proves its implementation. Its body or admitted evidence must satisfy the specification, just as Loom's producer must satisfy its selected contract. Conversely, a separate proof layer does not inherently require repetitive caller work; A01 shows a reusable arrangement.

The revised public explanation should be about explicit model identity and lawful composition. It should not require a theory-versus-category dispute to succeed before programmers can understand the feature.

## A05 — RC-188 and RC-191: undo Rosalind's excessive dependency claim

**Source:** RO T1–T2. A broken generic delimiter blocks source paths relying on that syntax. It does not make already recovered algorithm code meaningless, invalidate an independent Rust oracle, or forbid documenting a proposed interface as a proposal.

The recovered rule is **dependency-qualified parallel work**. One writer can repair the parser while a read-only worker inventories the source and another separately selected executable tests a mathematical kernel that does not consume the broken parser. Documentation must state what is not implemented; it need not wait for implementation to be useful.

Keep the warning against pretending extracted code is already executable through Loom. Remove the stronger claim that extraction and theory work are themselves illegitimate until every frontend test passes. No new process framework is required.

## A06 — RC-085, RC-168 and RC-190: lexical context belongs to grammar, not metaphor

**Source:** RO T1–T2 and late restoration discussion. A delimiter/context stack can be a sound design for the selected grammar. A look-behind rule can also be deterministic; calling it nondeterministic does not establish a defect. The relevant question is whether the rule recognizes the intended language without ambiguity or accidental reclassification.

Retain exact tests for nested parameter syntax, comparison operators, mixed nesting, and diagnostics at the intended token. Do not let parsing infer semantic facts such as functoriality or law satisfaction from a delimiter. An incomplete historical spelling should remain a source-grammar recovery issue rather than pressure to revise today's syntax.

## A07 — RC-124, RC-448 and RC-500: the later inference complaint is a semantic-source recovery lead

**Source:** RO T9–T10. The conversation reports global values being assigned `Int` without their actual definition being consulted, then recommends deeper binding/graph reconstruction. The viable principle is to retain exact declaration, parameter, capture, and result relationships through the selected binding boundary.

The remedy is not a new heuristic “guess the shape from the use” after binding. Use a scoped inference variable while information remains unresolved; publish the selected semantic result only when the owning inference relation is established. Wrong declaration, unknown result, malformed graph and unsupported syntax should not share one fallback.

Typed identifiers can prevent mixing different ID kinds. They do not alone prevent substituting an ID from a different arena of the same kind. Context ownership or explicit source binding remains relevant. These are historical failure modes, not a new claim that today's compiler has them.

## A08 — RC-179, RC-180 and RC-189: keep Warp as a structural evidence layer

**Source:** RO T5–T6; CSP T8. Preserve exact source patches, their intended changes, and the relationships between old and new structure. RC-515 supplies the missing merge obligations. The source's actual addition of child nodes to `WarpNode::Entity` is a useful implementation lead: a flat entity representation could not preserve hierarchical structure.

A rendered source tree, a structural delta, and an intent event can coexist as views of one exact change. No isomorphism between human intention and executed code follows from joining their records. Each linkage needs its own identity and evidence. Preserve original source and failed attempts, not merely a retrospective narrative claiming they were destined to be replaced.

## A09 — RC-181: termination permits replay, not automatic reversal

**Source:** RO's restricted WarpScript argument. A terminating overwrite `x := 0` loses the previous value. Its finite execution does not supply an inverse. A reversible patch can retain a before-image, an inverse edit, or a restricted input domain where reversal is defined.

The constructive alternative is a pair of partial maps with checked round-trip laws on the selected domains. For a syntax projection that drops comments or source layout, those details can be retained in a separate complement if exact round-tripping is required. This is a useful partial-lens pattern, not a reason to force every representation into a total bijection or call every import/export pair an adjunction.

## A10 — RC-120, RC-183 and RC-400: proof-carrying transitions complement history selection

**Source:** RO T4 and Warp governance material. A checked transition proof can establish that one state update satisfies a declared invariant. Two different updates from the same predecessor can each be valid independently. That does not select which successor becomes authoritative.

The reference uses a single owned token: transfer to B and transfer to C each validate against the old owner A. A versioned compare-and-commit allows only one publication. Distributed history selection can require different protocols, but it is a separate problem from checking each transition's validity. No blanket consensus replacement or constant-time arbitrary proof checking is inferred.

The positive recovery is a narrow proof-carrying state machine with explicit authorization and publication. A model may verify an incentive or resource property under stated assumptions; it does not define social welfare, guarantee real-world alignment, or abolish the need to decide the rules.

## A11 — RC-185 and RC-451: compact vocabulary can improve communication without granting authority

**Source:** RO T6 NPHL and recursive logograms. Retain the idea of compact, expandable records: claim, source, subject, action, result class, assumptions, evidence reference, and proposed next act. A short token can refer to a large exact document by a versioned identity, with a human-readable expansion available.

Do not infer compression from word count: a bracketed string is not necessarily one tokenizer token. Do not infer authority from `[HON:HIGH]`, a role name, or an `APPROVED` field. Authentication, authorization, and evidence validity are distinct checks. The full source context and the distinction between proposed, executed, accepted, and rejected must survive compression.

This is a credible tooling experiment, not a claim that a Chinese/Korean-inspired notation has inherently superior semantics. The original cultural metaphors are historical framing; the useful construction is a typed, source-bound communication record.

## A12 — RC-149, RC-179 and RC-186: a galaxy view may be useful while its coordinates remain only a view

**Source:** RO T5–T6. The source describes radius chosen from event impact and angle from an artifact-ID hash. Those coordinates can give a stable overview. They do not measure intrinsic hyperbolic curvature, complexity, proof strength, or semantic distance.

A useful evaluation asks whether the display helps locate disconnected work, missing evidence links, or high-dependency components compared with a plain table or graph. Keep the underlying event and dependency data available independently of the embedding. A low-event file can be well-tested quiet infrastructure rather than “dark matter”; an active narrative stream can still describe little code.

## A13 — RC-159–RC-164: refine the Hermit and the curriculum by interface difficulty

**Source:** RO T3. RC-509 strengthens the earlier endpoint-conditioned recovery. Do not assign hardness to a city count by analogy with prime numbers. Two instances with equal counts can have very different separator behavior, metric properties, or candidate-set difficulty.

A discriminating curriculum varies boundary size, coupling strength, perturbation, and exact interface-table complexity while retaining a small independent oracle where feasible. A large instance with a small sufficient separator can be easier for one decomposition method than a smaller densely coupled instance. That is a testable structural claim, not a universal theorem about all instances of that size.

Retain the full family of difficult cases, including failures. Promoting a candidate to a larger regime should use the selected evidence and resource contract, not elapsed time or narrative momentum alone.

## A14 — RC-134 and RC-146–RC-147: transported cost coordinates need their transported operations

**Source:** RO's previous projective-cost lineage, LSR cost planning, and JO normalization. A monotone bounded transform such as \(\phi(c)=c/(1+c)\) can represent nonnegative finite costs in \([0,1)\), with 1 representing infinity if explicitly selected. It preserves order. It does not preserve ordinary addition.

The correct combination is \(u\oplus v=\phi(\phi^{-1}(u)+\phi^{-1}(v))\), not `u+v`. Comparison and additive dynamic programming can therefore coexist with a bounded display representation, but only by retaining the inverse/transport contract and handling the endpoint. RC-510 adds the separate warning that objective offsets preserve ranking but can change approximation ratios.

A coordinate transformation may improve numeric conditioning or visualization. It does not compress all the information needed for exact arithmetic into one fixed-width field, remove bit complexity, or lower the fixed-neighborhood cost barrier by itself.

## A15 — RC-153–RC-157: rehabilitate mode switching as a controlled decision problem

**Source:** JO-L103's `ModeSignals` and `ModeSwitchTrace`. Functor density, recent progress and consistency residual can be useful features. A ratio of discovery rate after a switch to rate before it does not isolate the switch's effect: the workload, search history and remaining opportunities may have changed.

A small experiment can checkpoint the same eligible search state, run two policies with independent declared random streams and matched resource budgets, and compare their resulting validated contributions. Where a full paired run is too expensive, label observational estimates accordingly. Count new behaviors, new proof supports, and cheaper realizations separately as in RC-516.

The controller may learn which measurement or solver action to buy. Its output remains a proposal; the result checker establishes any mathematical contribution. Do not discard calibration because it resembles machine learning, and do not promote a learned policy's confidence to proof.

## A16 — RC-175 and RC-176: stopping can be certified, budgeted, or heuristic—those are different outcomes

**Source:** JO mode duration, plateau and convergence claims; RO Elevator. A valid incumbent upper bound \(U\) and lower bound \(L\) can certify a selected absolute gap \(U-L\). A multiplicative gap requires its own positivity and scaling assumptions. A plateau in recent improvement is a heuristic stop criterion. A time or memory cutoff is an execution interruption.

All can be useful operational outcomes. Only the first carries the stated optimality-gap conclusion. Likewise, a counterexample can narrow a conjecture's domain and yield a useful conditional rule; silently deleting the failing case cannot.

Repeated adaptive testing also changes the interpretation of statistical acceptance. The research plan should separate exploratory tuning from the independent evaluation used for its stated claim, without forbidding useful exploratory measurements.

## A17 — RC-142 and RC-226: preserve mathematical algorithm reuse with its actual premises

**Source:** CSP T1–T8 and the specifically cited formalization. The 2025 primary paper formalizes matroid and greedoid results in Isabelle/HOL, and its general greedoid greedy characterization requires **strong exchange** for arbitrary modular weights and iteration orders. It derives executable graph algorithms; its displayed runtime analyses are explicitly not machine-verified in that work [B11-E02].

The positive lesson is exactly the one Loom hoped to exploit: prove an abstract algorithm once, then instantiate it where the concrete structure meets the hypotheses. The correction is not “greedoids are useless.” It is “the oracle, feasible family, objective and required exchange property are part of the instance.”

For disjoint partitions with quotas and a fixed modular benefit, greedy selection has a clear mathematical job. If the objective is any independent subset rather than a full basis, negative benefits and stopping conventions matter. Per-node partitions do not express arbitrary ancestor, shared-read or cross-node conflicts.

Do not label every prefix-feasible transformation language a greedoid, or every greedy result optimal. General weighted greedoid optimization has significant hardness results even with efficiently available oracles [B11-E03]. Those results motivate finding a tractable subclass; they do not settle the difficulty of each concrete Loom fixture.

## A18 — RC-143 and RC-227: dependency ideals give one valid antimatroid, but budgeted rewards add another problem

**Source:** CSP's `requires`/`conflicts_with` sequences. For a finite acyclic prerequisite order, sets containing all prerequisites of each member are ideals. They include the empty set, are union-closed, and any nonempty ideal has a maximal element removable while retaining the property. This gives a real accessible union-closed family.

Adding arbitrary conflicts or a cardinality budget can destroy the relevant closure/exchange properties. Even without conflicts, a two-step budget can make myopic choice poor: a zero-value prerequisite unlocks value 100, while an immediately available value-1 task tempts a local policy and leaves no budget for the unlock.

Keep prerequisite scheduling, conflict-free selection, retained-memory scheduling, and final reward optimization as separately specified questions. D10-P:RC-506's resident-state distinction is especially relevant: the set of completed tasks may be an ideal while the set of resident results is not.

## A19 — RC-076, RC-089 and RC-189: replace an overbroad conflict model with the smallest proved one

**Source:** CSP T7–T8. Read/write footprints are useful, but they need a relationship to the exact candidate application and its structural region. A cheap screen can reject known interference or rank candidates. It need not pretend to be a complete feasibility oracle.

A constructive alternative is exact dynamic programming when the *conflict graph* is a forest. For each node, compute the best weight with it selected and with it skipped; selected requires all children skipped, while skipped takes each child's better state. The reference agrees with exhaustive selection on 3,078 four-vertex forest/weight cases. On a path with weights `(4,6,4)`, greedy picks 6 while the endpoints yield 8.

This is an example of structural algorithm dispatch: partition case, forest case, or general explicitly bounded search. It does not make every conflict graph a forest. Dependencies and nonmodular benefits require corresponding extensions rather than reuse of the forest theorem by analogy.

Applying a candidate to an isolated copy or persistent version is not intrinsically forbidden or intractable. It may be the right bounded check when metadata cannot establish applicability. The objective is measured affordable validation, not banning all simulation by architecture decree.

## A20 — RC-170, RC-171, RC-301 and RC-344: distinguish a search grammar from its equivalence and its cost model

**Source:** CSP transformation catalog; JO e-graph/entropy reasoning. A finite catalog and executable grammar are useful even before there is a global mathematical theory of the search space. Preserve construction validity separately from equivalence saturation and extraction.

RC-516 supplies the reference-measure correction. Retaining multiple equivalent expressions can be useful because their costs differ or they expose different later transformations. Merging their semantic class must not erase their operational distinctions when those distinctions are observable. A minimum-node extraction is not a minimum-time theorem.

A candidate checker should reject an unsound rewrite even when the replacement is well typed or has fewer nodes. The missing relation is source-to-candidate preservation, not just validity of each side.

## A21 — RC-208–RC-210 and RC-266: binary decomposition is a family of algorithms, not one fixed code template

**Source:** LSR T1–T2. Retain both recursive and iterative squaring. The iterative form needs an accumulator and the current power; it does not inherently require an array. The recursive form must square its half-result and has a different stack/use profile.

RC-507 adds intermediate-prefix safety and RC-508 handles a nonstationary grammar. A fixed transformation's power, a grammar expansion's prefix, and a sequence of unrelated transformations are three different subjects. Shared summaries can support all three through different constructors, but recognition must establish the applicable relationship.

The reference distinguishes the omitted-square and unrotated-displacement errors. Those are recoverable algorithm mistakes, not evidence that the entire acceleration idea should be rejected. Actual per-step effects and output remain the decisive observation boundary.

## A22 — RC-202, RC-455, RC-457 and RC-468: prefer authentic import slices without making the whole corpus a prerequisite

**Source:** LSR T3–T7. The user explicitly pushed for a small authentic mathematical import and two useful end-to-end questions, while some later assistant replies reverted to a manual demonstration seed. Preserve the stronger experimental intent: a tiny genuine declaration closure is more informative about the importer than a large hand-authored imitation of its format.

Manual algorithm annotations still have a legitimate role. They can supply realizations, cost models, or correspondence candidates not present in a mathematical library. They should not masquerade as imported theorems, and guessed namespace/category labels should remain discovery metadata until checked.

Preserve universe arguments, binders, model receivers and exact declaration dependencies in the archive. Deferring their source-level exposure is different from erasing their mathematical meaning. A small supported interpretation can be executable while unsupported imported content remains accurately preserved and unadmitted.

## A23 — RC-140, RC-480 and RC-500: the two-library idea is stronger as two linked products

**Source:** LSR T3 and JO hot/cold MasterGraph. An executable source library and a mathematical archive serve different consumers. They should share exact provenance and interpretation links, not drift as two independently generated claims about “the same” theorem.

One declaration may have no selected executable realization; another may have several. One executable function may satisfy several mathematical interfaces. This is naturally a relation, not a mandatory one-file-to-one-node mapping.

The MasterGraph remains the versioned mathematical corpus; the Session Structure Graph binds the selected environment and policy; program-local facts remain in the Program Structure Graph. A new mutable discovery workspace need not replace any of them. Hot/cold storage and decoded caches belong to materialization and availability, not to truth. D10-P:RC-506's planning construction is retained in §81.

## A24 — RC-403 and RC-484: mathematical primitives may have several justified realizations

**Source:** LSR's instruction to remove every runtime extension, including bit operations and tuple helpers. The source's desire for a small runtime is sound. The claim that every operation must be synthesized from first principles to be authentically Loom is unnecessary.

A fixed-width bit operation can have a selected exact semantic contract, a reference implementation, and a target intrinsic realizing that contract. A tuple constructor can be expressed structurally at the language level and still lower to machine operations. Pure source implementation is useful for ordinary library algorithms; native realization is not inherently a semantic failure.

The recovery experiment should compare the selected observation and ABI contract, not the presence or absence of a Rust filename. This does not reopen the current primitive tiering or require restoring the old tuple-FFI representation.

## A25 — RC-373, RC-484 and RC-496: effect handlers are encodable, but encoding does not erase their operational obligations

**Source:** LSR T9–T10; JO's State-like controller. The historical “functions cannot express this” claim is too strong. Selected effectful computations can be reified as syntax and interpreted, or translated through continuation-passing methods. Established handler work provides concrete CPS and abstract-machine implementations [B11-E08, B11-E09].

This rehabilitates a library-first experiment without selecting direct-style handlers in Loom. A controller recipe can request `measure`, `propose`, or `check`; interpreters can record it, simulate a bounded model, or execute allowed operations. Interpretation and observations need to correspond. Reifying an operation does not authorize its effect or make it free.

One-shot continuations, discardable continuations, and multi-shot resumptions have different resource requirements. A continuation carrying a linear resource cannot simply be cloned to explore two branches. Restoring physical storage is not proof that semantic authority may be duplicated. Use an explicit small recipe first; treat a performant native handler implementation as a later, separately justified choice.

The finite reference's `get/put/get` interpreter demonstrates only an explicit state recipe. It does not implement delimited continuations, arbitrary algebraic effects, or their compiler translation.

## A26 — RC-018, RC-019, RC-320, RC-323 and RC-419: give each mathematical framework a specific job

**Source:** JO linear sheaf, free algebra and cohomology; RO local-to-global language. RC-511 gives a genuine affine obstruction problem. D10-P's predicate image/inverse-image adjunction supplies another genuine construction: for a fixed map, transporting predicates forward and pulling them back has a precise order-theoretic relationship. Neither is a generic engine for abduction or all program synthesis.

Set-valued or lattice-valued compatibility can retain discrete information that a linear relaxation forgets. Linear algebra can efficiently solve a selected continuous compatibility problem. Boundary-conditioned dynamic programming can solve an exact finite separator problem. These methods can cooperate by exposing what each result actually permits another consumer to conclude.

The right positive architecture is a catalog of small mathematical services and checked interpretations, not a single “cohomology equals difficulty” metric. A useful obstruction should identify the exact failed constraint relation and a possible discriminating refinement.

## A27 — RC-319, RC-429 and RC-430: retain the attention ideas as several different calculi

**Source:** JO T4's kernel, `Para(Vect)` and `ContextMonad`. The one-sided optimal-transport interpretation of scaled dot-product attention does not impose both marginals. Row-normalized weights need not have column sums one [B11-E06]. The reference's matrix with both rows `(3/4,1/4)` has column sums `(3/2,1/2)`.

RC-512–RC-514 give positive alternatives. There is also a simpler recovery in the actual proposed `T A = (Ctx → Weight) × A`: with pointwise multiplication and unit weight 1, this is a **Writer construction over a monoid of context-weight functions**. It can accumulate likelihood factors, costs in a chosen monoid, or contribution annotations. Its laws follow from that monoid. It does not, by itself, inspect the context to choose a different value, nor normalize a distribution, nor learn an attention policy.

Normalization loses total weight: `(2,3)` and `(4,6)` give the same normalized proportions but different evidence mass. Keep that normalizing constant when the next consumer needs it, and do not multiply correlated evidence as though independence had been established.

Finally, a fixed mixture or composition of kernels sharing a stationary prior preserves that prior under the corresponding conditions. A state-dependent choice among those kernels need not. D10-P already contains this important counterexample; retain it as a control when a sampler becomes an adaptive controller.

## A28 — RC-081, RC-187, RC-391 and RC-404: keep the experiment and publication ambition, replace unsupported inferences

**Source:** LSR timings and calibration debate; CSP T9–T10; JO bootstrap claims. The nearly flat 30-second naive timings are consistent with a cutoff, but the source alone does not establish their cause. They cannot be treated as completed runtimes for astronomical extrapolation without the actual run record and outcome. Separate compilation, startup, timed computation, verification and censoring.

Empirical calibration is not inherently illegitimate because it resembles machine learning. It can rank already-correct alternatives under a target/workload model. Retain uncertainty, amortization and held-out workload distinctions. A useful break-even model is `setup + queries × fast_cost < queries × baseline_cost`; evidence checking and representation conversion are part of the setup or per-query term where actually incurred.

A many-to-one compiler can conceal which equivalent source spelling originally produced a binary. That is not cryptographic obfuscation, not proof that the emitted algorithm cannot be understood, and not assurance that private implementation knowledge cannot be inferred from behavior. The historical business intuition—ship useful binaries without shipping every discovery mechanism—can remain a disclosure choice without a mathematical one-way-function claim.

Self-hosting and a bootstrap fixed point are valuable engineering observations. They do not eliminate the trusted toolchain or prove semantic correctness by themselves. Preserve actual sources, stages, observed outputs and independent expectations. The research result worth publishing first is an honest end-to-end transformation with its applicability and checking cost, not a count of tests called a universal proof.

# 77. Four economical experiments that could change the design

These are proposed research tasks, not additions to the current compiler's mandatory path. Each starts with an exact small subject and should end with a usable relationship or a specific counterexample. Existing applicable reference implementations are preferable to rebuilding an entire framework.

## 77.1 A witness-producing service used by two ordinary consumers

Start with a finite sequence/comparator model and one concrete producer. Establish sortedness and permutation under the exact comparator. Consumer one asks for the whole sorted sequence; consumer two asks only for a minimum of a nonempty input, with an explicit tie policy.

The experiment should show the same mathematical specification supporting different implementations where the observations permit it. The second consumer can use a direct scan rather than materialize a sorted list. Include a constant-empty “sort,” a reverse-order model accidentally substituted for the selected model, and an empty input. This connects Rosalind's missing witness bridge to the Lean interpretation and evidence-portfolio work.

An authentic Lean theorem closure is a suitable later source of one producer guarantee. The first reference need not wait for that import, and success in a finite model must not be reported as a general proof of an arbitrary sorting implementation. The important product is the checked relationship and exact consumer scope, not another keyword.

## 77.2 A grammar optimizer that preserves a selected failure trace

Combine RC-507 and RC-508 on one small command grammar. The mathematical source defines orientation, displacement, checked coordinate bounds, and the stopping observation. The summary constructor derives complete-block motion and sufficient prefix extrema for the selected coordinate interpretation; a query either skips an admitted block or descends to the first failure/request boundary.

Start with a finite explicit expansion oracle and check all prefixes at small depths. Then execute a large summarized query with its source grammar and observation scope recorded. Count summary construction, retained tables, query work, and result serialization separately. A wider or arbitrary-precision reference may establish the intended integer relationship; the selected Loom realization must still address its own carrier and failure rules.

This is a stronger recovery of the old benchmark than rerunning an unverified speedup table. It tests the actual reason the optimized representation is permitted and can later provide one credible optimizer demonstration. It does not require a universal ESF.

## 77.3 A small blackboard with incompatible and compatible interpretations

Use a three-cycle of exact rational difference constraints. The service returns a potential assignment when compatible or a dual cycle obstruction when not. A separate controller proposes which constraint, interpretation, or evidence acquisition to inspect next. This is already useful without translating a general combinatorial problem into linear algebra.

Then make the distinction between *consistency operator* and *probability operator* executable. For a general sheaf coboundary

\[
\delta=(1\quad1),\qquad
L=\delta^T\delta=\begin{pmatrix}1&1\\1&1\end{pmatrix},
\]

one obtains

\[
(I+L)^{-1}=\begin{pmatrix}2/3&-1/3\\-1/3&2/3\end{pmatrix}.
\]

It is a valid positive-definite resolvent but has negative entries and row sum \(1/3\). The stochastic result in RC-512 depended on the **nonnegative weighted graph Laplacian**, not just a matrix being positive semidefinite or carrying the name Laplacian.

The positive architecture is two related services with different admissibility conditions. A controller may use an exactly checked graph kernel while a consistency solver uses a general sheaf operator. No silent numeric coercion or shared name should transfer the former's mass-conservation theorem to the latter.

## 77.4 A bounded transformation planner with several justified selection algorithms

Define a small set of real candidate rewrites with exact source-match conditions and fixed benefits for the experiment. Separate choosing candidates from validating their composed effect on the program.

Provide three structural instances: disjoint quota partitions, a forest conflict graph, and an unconstrained general small conflict graph. Use the appropriate checked selection algorithm for each. Include a prerequisite chain that makes local greedy reward insufficient, and two individually valid edits whose composition violates a coupled invariant.

The experiment demonstrates the intended mathematical leverage: recognizing a stronger property can select a better algorithm. It does not pretend that one general `Greedoid` trait magically provides optimality or that every feasible transformation sequence has the same formal structure. The planner can return a valid best-known sequence when no complete optimum proof is available, with its result class stated explicitly.

# 78. The ESF and import story after this recovery

The oldest plan contains two genuinely complementary ambitions: import mathematical knowledge, and attach executable algorithms to it. The correction is to make their connection explicit instead of demanding the entire mathematical library before the first consumer can work.

A small useful unit of imported knowledge may contain a selected algebraic structure, one theorem under exact hypotheses, a source-to-Loom interpretation, and a separately admitted executable realization. A discovery index can find candidate correspondences. A checker establishes that a particular correspondence applies. A cost model ranks eligible realizations. These are separable responsibilities that may use existing data structures; they do not imply four more compiler passes or repositories.

The recurrence and boundary examples make this concrete. A monoid homomorphism justifies a block summary. A boundary table justifies a contextual substitution. A finite strong-exchange instance justifies a greedy selector. A linear obstruction justifies rejecting a particular affine constraint system. The knowledge is useful precisely because its hypotheses and outputs are specific.

The original “Exact versus Heuristic” flag is too weak to carry these differences. A relaxation can give a lower bound without a feasible witness. An approximate realization can satisfy an explicitly selected quality contract without preserving an exact optimum. A grammar summary can preserve an endpoint without emitting every step. A library dictionary can establish operations/laws while saying nothing about their native ownership protocol. Preserve the different result relationships, and compose them only through matching subjects.

A good first authentic-import experiment is therefore **small but semantically complete**, not a synthetic JSON catalog mislabeled imported mathematics. Manual enrichment remains useful for algorithm implementations and measured cost models; it should be explicitly attributed and independently checked where it makes a mathematical claim. Nothing here claims that the historical transpiler correctly processed all of Mathlib, that today's bridge is implemented, or that a particular library release contains every cited executable algorithm.

# 79. A smaller effects and controller research path

The language need not choose between immediately adopting native multi-shot handlers and permanently rejecting every effect-related idea. JO's controller `StrategyEGraph → (A, StrategyEGraph)` already describes ordinary state threading. Its context-weight pair describes a Writer-style accumulation. A finite command syntax can describe proposed measurements and candidate checks before those operations execute.

These constructions can support a research controller whose decisions are inspectable and replayable under an explicitly chosen interpreter. They do not establish that replaying an external effect is safe. A log interpreter can record an intended operation; a simulator can interpret it in a model; an executing interpreter needs the relevant permissions and runtime contract.

The established handler literature demonstrates concrete implementation routes through folds, CPS, and abstract machines [B11-E08, B11-E09]. It neither makes every handler zero-cost nor forces one particular native representation. A comparison experiment should state the intended direct-style semantics, what is reified, what continuation state is retained, and which observations are preserved.

For Loom, the resource connection is particularly important. A resumable computation can retain captured data, code, borrows, and obligations. A one-shot resume transfers them differently from discarding or resuming twice. The fact that the control syntax is a mathematical datatype does not make its captured runtime resources freely duplicable. This connects to current ownership principles without proposing a handler change to the active compiler.

# 80. What should be measured when the controller improves

A research controller's progress report should distinguish at least the following mathematical products in ordinary prose or existing records: a new candidate behavior; a valid witness; a stronger bound; a refuted conjecture with a reusable obstruction; a new interpretation; a cheaper checked realization; and a shorter representation of existing evidence.

A single discovery-rate number can reward repeated spellings, easier workloads, or cheaper but less informative evidence. RC-516 identifies the measure problem; A15 identifies the causal-comparison problem. Neither makes adaptive exploration illegitimate. They make its experiment more informative.

A useful mode-switch trial begins from a declared state and compares selected actions under matched resource bounds. A useful structural curriculum includes an adversarial family, not just size growth. A useful compression score includes the representation and dictionary overhead. A useful optimization report separates the cost of finding a candidate from the cost of executing its residual program and the cost of checking its justification.

The old “no machine learning in cost calibration” direction should not be treated as a mathematical requirement. Learned, measured, and analytic estimates can coexist as estimates, while the correctness checker remains independent. Conversely, running a learned controller under a mathematical name does not make its choices globally optimal or its hypotheses true.

# 81. Parallel Draft 10 reconciliation and connections worth retaining

This section is not a semantic union that declares two colliding record identifiers identical. The complete D10-P document is retained as a separate source, and the following table preserves its distinct contributions in the continued ledger's navigation.

| Qualified parallel source | Retained contribution | Relation to this branch |
|---|---|---|
| D10-P:RC-503 and §73 | Evidence transformations keep exact claim, context and policy fixed; cheaper proofs can have different assumption sets | Complements RC-503 and RC-506; no separate duplicate primary record |
| D10-P:RC-504 and §69.4 | A binder-syntax focus may need both an occurrence path and the actual dependent telescope | Complements RC-504 and the Lean substitution discussion; a path alone is not the context |
| D10-P:RC-505 and §§67–68 | Directional correspondence composition and a genuine predicate image/inverse-image adjunction | Retained under its qualified identity; connects RC-510 and §§77–78, not the main branch's finite quotient RC-505 |
| D10-P:RC-506 and §74 | Exact evidence/materialization planning separates completed computations from resident results; a five-node example trades recomputation for space | Retained under its qualified identity; connects A18/A23, not the main branch's portfolio RC-506 |
| D10-P:§71 | A persistence barcode can lose the identities of named states needed by a particular barrier query | Strengthens RC-420's observation contract; marked queries need explicit identity transport |
| D10-P:§75 | State-dependent switching among individually stationary kernels can destroy the common stationary distribution | Retain as a control for A27 and RC-512–RC-513; a sampler is not automatically an adaptive policy |

In particular, the evidence portfolio and the residency planner should be allowed to cooperate. A portfolio offers several admitted justifications for one exact claim. A materialization plan chooses which required objects to keep or reacquire under the selected cost and independence policy. Choosing a cheaper proof does not erase its dependencies; evicting a body does not itself falsify its earlier checked conclusion. A consumer demanding fresh reconstruction may have different requirements from one allowed to use retained checked authority.

This synthesis is useful without building another persistent MasterGraph. The mathematical archive, selected session environment, temporary reasoning state, and runtime resource ownership remain different scopes.

# 82. Evidence, research references and preservation boundary

## 82.1 Exact reference controls executed here

The accompanying `reference/controls.py` contains **22 independently named finite groups**, using integers and Python's exact `Fraction` arithmetic. It uses unconditional checks, not Python `assert`, and was executed under ordinary Python, `-O`, and `-OO`. All three final JSON results are byte-identical.

| Reference group | Actual scope |
|---|---|
| Guarded prefix summary | 781 short words; 5,467 starting-state guard comparisons; 125 associativity controls |
| Prefix failure localization | 5,467 comparisons of summary-guided first failure with sequential checked execution |
| Motion power and historical mutants | 1,188 power cases, omitted-square, unrotated-translation and XOR-heading discriminators |
| Authentic dragon grammar prefix | 2,058 explicit-expansion comparisons, published `(18,16)` checkpoint, separately labeled large reference query |
| Unused final square | A fitting power result versus an unnecessary overflowing intermediate |
| Conflict-forest selection | 3,078 comparisons with exhaustive independent-set selection |
| Dependency ideals | Union/accessibility on one three-element prerequisite system; budgeted greedy counterexample |
| Endpoint-conditioned Hermit | 729 complete symmetric four-vertex matrices and a context distinguishing equal closed optima |
| Boundary common-offset reuse | 64 exterior contexts |
| Affine quantitative transport | 729 composition checks and offset/ratio counterexample |
| Affine sheaf cycle obstruction | One compatible and one incompatible rational cycle demand with explicit witnesses |
| General sheaf resolvent | A negative-entry resolvent showing that arbitrary sheaf Laplacians are not Markov generators |
| Rational graph resolvent | 300 graph/parameter cases with exact symmetry, nonnegativity, row/column sums and relabeling |
| One-sided normalization | A row-stochastic matrix that is not doubly stochastic |
| Symmetric choice | Four-cycle has no rotation-fixed selected vertex; uniform orbit survives |
| Polynomial feature lift | Eleven exact cubic readout examples and quadratic/cubic nonlinearity controls |
| Patch interchange | Commuting updates with individually valid but jointly invalid invariant |
| Semantic-class prior | Alias mass preserved by apportionment, changed by uniform spelling count |
| Sort witness | Constant-empty, wrong-comparator and nonempty-premise controls |
| Context-weight Writer | Pointwise monoid law and loss of total weight under normalization |
| Proof versus history | Two individually valid successor transfers, only one serialized publication |
| Finite reified state | Explicit `get/put/get` recipe, outputs `(3,7)` and final state 7 |

These are mathematical reference models and discriminators. They do not execute the historical Rust files, validate a current compiler patch, prove a general algorithm in Lean, or reproduce the old benchmark measurements. The finite tests supplement the stated derivations; they do not turn a finite sample into a theorem over arbitrary programs.

The large dragon coordinate is computed by the supplied grammar-summary implementation after its small-depth and published-checkpoint controls. No independent external reference answer was used for that large coordinate. Query visits are not end-to-end cost: the cached block-table preparation and integer arithmetic remain separate work.

## 82.2 Selective primary-theory checks

The sources below were checked for the particular claims stated here. They are not Loom authority, and their use does not imply that the historical implementation instantiated their hypotheses. Bibliographic keys are local to this increment.

**B11-E01 — Project Euler, Problem 220, “Heighway Dragon.”**
`https://projecteuler.net/problem=220`
The official problem fixes the grammar, movement interpretation, requested large prefix and the smaller `(18,16)` checkpoint. The reconstruction uses that actual grammar rather than the historical constant-power approximation. Only the small published checkpoint is an external numerical oracle here.

**B11-E02 — Mohammad Abdulaziz, Thomas Ammer, Shriya Meenakshisundaram and Adem Rimpapa, “A Formal Analysis of Algorithms for Matroids and Greedoids,” arXiv:2505.19816v2 (2025).**
`https://arxiv.org/html/2505.19816v2`
Theorem 4 identifies the strong-exchange condition for the described greedoid greedy maximum-weight-basis characterization. The work is an Isabelle/HOL formalization, with executable graph-algorithm instantiations; the authors explicitly distinguish their informal runtime analyses from machine-verified results. This supports a premise-bearing reusable algorithm interface, not automatic optimality of arbitrary transformation catalogs.

**B11-E03 — Taneli Mielikäinen and Esko Ukkonen, “Complexity of Maximum Matroid-Greedoid Intersection and Weighted Greedoid Maximization,” arXiv:cs/0405094 (2004).**
`https://arxiv.org/abs/cs/0405094`
The paper supplies hardness results for general oracle-presented problems. It prevents importing an unconditional greedy-optimality claim while leaving restricted feasible families and independently verified concrete algorithms available.

**B11-E04 — Jakob Hansen and Robert Ghrist, “Toward a Spectral Theory of Cellular Sheaves,” arXiv:1808.01513v2 (2019).**
`https://arxiv.org/abs/1808.01513`
The paper develops linear cellular-sheaf Laplacians and the relation between harmonic cochains and cohomology. The finite affine demand system and dual certificate in RC-511 are the present reconstruction using linear algebra; no general combinatorial solver follows from the reference. The PDF title page and the relevant Hodge discussion were inspected.

**B11-E05 — Enide Andrade and Geir Dahl, “Doubly Stochastic Matrices and Modified Laplacian Matrices of Graphs,” arXiv:2509.18773; subsequently Linear Algebra and its Applications 739 (2026), 43–67.**
`https://arxiv.org/abs/2509.18773`
`https://doi.org/10.1016/j.laa.2026.03.016`
The inverse of a graph's modified Laplacian provides the established doubly stochastic construction. RC-512 gives its weighted/rational parameter formulation and elementary argument under stated hypotheses. The proposed Loom research use is new here; the matrix theorem is not claimed as novel.

**B11-E06 — Elon Litman, “Scaled-Dot-Product Attention as One-Sided Entropic Optimal Transport,” arXiv:2508.08369v2 (2025).**
`https://arxiv.org/html/2508.08369v2`
The source describes a one-sided entropic optimization interpretation. It does not turn arbitrary row-normalized attention into balanced two-marginal transport. No claim about learning quality or the general applicability of its other interpretations is used here.

**B11-E07 — Charles O'Neill, “Self-Attention as a Parametric Endofunctor: A Categorical Framework for Transformer Architectures,” arXiv:2501.02931v2 (2025).**
`https://arxiv.org/html/2501.02931v2`
The paper explicitly scopes its linear treatment and discusses nonlinear extensions. RC-514 independently points out the polynomial dependence of query-key interactions on the original input and proposes an explicit feature lift. The bibliography does not endorse every broad functorial statement in the paper or transfer it to Loom.

**B11-E08 — Gordon D. Plotkin and Matija Pretnar, “Handling Algebraic Effects,” Logical Methods in Computer Science 9(4:23), 2013.**
`https://lmcs.episciences.org/705`
Handlers are treated using models and the homomorphism induced by the free-model construction. This supplies a principled interpretation of a selected reified computation, rather than the historical claim that ordinary functions cannot participate in an implementation.

**B11-E09 — Daniel Hillerström, Sam Lindley and Robert Atkey, “Effect Handlers via Generalised Continuations,” Journal of Functional Programming 30, e5 (2020).**
`https://bentnib.org/handlers-cps-journal.html`
The authors give CPS and CEK-style implementations and distinguish kinds of handlers. This supports a concrete implementation research route; it does not say that every encoding has the same operational cost or resource permissions.

The cited 2025/2026 work was checked online for this increment. No broader “current ecosystem completeness” claim is made. The exact identified bibliographic subjects, not an unpinned notion of latest documentation, are the basis for these corrections.

## 82.3 Preservation and delivery

The companion package contains the four exact conversations, both complete Draft 10 branches, the continued Draft 11 ledger, this additions-only account, the reversible documentary patch, source/turn/path metadata, the executable reference controls and their three result files. Historical test counts in the conversations remain historical claims. No current compiler files were edited, and no Foundation or research feature was adopted.

The main predecessor body's bytes are preserved. The parallel branch's colliding identifiers remain source-qualified; its original text is not rewritten to match the main branch. The manifest binds delivered paths, lengths and hashes. A separate verification report records predecessor-body preservation, unique primary record identities, source coverage metadata, exact patch round trip and identical reference outcomes.

The most valuable next step is one selected construction with a real consumer—not a requirement to implement all ten records. The witness service, guarded grammar summary, finite affine obstruction and restricted transformation selector each provide a small testable route. The wider ideas remain available for later design without becoming obligations of the current compiler preview.
