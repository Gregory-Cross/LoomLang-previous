# Loom recovery increment: algebraic recognition, boundary models, and certified approximation

**Ledger revision:** 0.1-draft.13
**Date:** 2026-09-13
**Scope:** research synthesis and exact finite reference models; not compiler authority.

---

# 84. Algebraic recognition, reusable boundary models, and certified approximation

## 84.1 Scope, provenance, and how to read this increment

**Date:** 2026-09-13. **Immediate predecessor:** Draft 12, SHA-256 `e70238e6c522897769c52fb6c6f5d97b981ce5e6bc6d4c89742a998794f7c2c1`.

This increment integrates the supplied third-review report, *Draft 11 has a strong foundation; the next gains come from algebraic recognition and reusable boundary models* (`Pasted markdown(20260913-053030).md`, source D13-R, SHA-256 `410268b8f38d66d315096d5ebc27b384bb4a85100d3e0af863103653fa25542c`). That report deliberately allocated no RC identities. We continue the actual Draft 12 branch, preserve its body byte-for-byte, and allocate **RC-521–RC-525**, producing **525 distinct retained RC identities**, including the inherited table-only quarantined records. The alternate Draft 10 remains source-qualified; neither its RC-505 nor RC-506 replaces this branch's meanings.

The report's seven reference groups are its producer-reported evidence. Its linked reference ZIP was not available in the current mounted files and was not located by the selected Library title search. We therefore do not claim to have reopened or rerun that archive. Fourteen **new, separately authored** exact finite Python groups accompany this increment. Several intentionally reproduce the same small mathematical examples and counts; they remain new reference implementations, not executions of the report's code.

The supplied report is the organizing source. Fresh external research checks its algebraic applicability claims. New deductions and Loom design proposals are explicitly marked below. No Rust, Loom, Lean, external SAT/LP package, Smith-normal-form implementation, or Gosper/Collins engine was executed. The Python reference includes a small implication-graph 2-SAT decision routine, but not a production solver integration.

The principal synthesis is constructive: **recognize a useful mathematical interface, derive it compositionally where possible, and refine only the parts needed by the consumer.** Exact recognition, complete case decomposition, exact boundary elimination, and certified approximation are complementary choices. They are not competing metaphors or new mandatory compiler phases.

## 84.2 Integration map

| Report topic | Treatment in this revision | Additional development |
|---|---|---|
| CSP polymorphisms | New RC-521 | Compositional preservation through relation construction; distinguish decision and optimization |
| Strong/heterogeneous backdoors | New RC-522 | Checkable adaptive case trees and residual sharing, without claiming automatic discovery |
| Modular integer obstructions | Strengthen RC-511 in §86.1 | Composite-modulus control and row-transform provenance |
| Schur/Kron reduction | New RC-523 | Solve/factorization certificates and residual-based error bounds |
| Strong lumpability | New RC-524 | Correct class mass, action-aware scope, and finite-horizon approximate quotients |
| Finite-control summaries | Strengthen RC-507/508 in §86.2 | State-indexed composition and role of semiring closure |
| Canonical interval summaries | Strengthen RC-507 in §86.3 | A quotient for a weaker observation contract, not first-failure equivalence |
| Connection to Gosper Reals | New RC-525 and §87 | Independent numerical/structural error budgets; corrected refinement-policy tests |

# 85. Five new construction records

## RC-521 — Algebraic tractability witnesses can justify solver selection and survive compositional relation construction

**Sources:** D13-R §1, especially raw lines 13–78; the shared historical blackboard specification in `Regina2.md` and `Joanna(1).md`, literal heading `7.4 The CSP Dichotomy Principle`. The two historical copies repeat the same proposal and are not independent discoveries. **Lineage:** RC-309, RC-419, RC-469, RC-483, RC-505. **Disposition:** RECOVER-CONSTRUCTION; HIGH-VALUE SRE/LIBRARY EXPERIMENT.

### Historical intent and correction

The historical proposal explicitly made algebraic-structure recognition a first-class solver operation. Its dispatch rule, “Taylor polymorphism exists → use constraint propagation,” is too coarse. The additional phrase “no polymorphism” is also incorrect literally: projection operations preserve every relation. A relevant theorem needs a specified nontrivial operation or identities, the appropriate finite relational template, and its actual hypotheses.

The valuable recovered mechanism is not a percentage fit. It is a checked operation that preserves the exact constraint relations and makes a particular solving method applicable. Here *polymorphism* means coordinatewise relation preservation, not source-language generic programming.

For a finite domain D, relation R⊆D^r, and k-ary operation p:D^k→D, require

    t1,…,tk ∈ R  ⇒  p applied coordinatewise to t1,…,tk ∈ R.

The **same selected operation** must preserve every relation used by the selected template. Separate claims that each relation has some favorable operation do not establish a common template-level witness. Conversely, a decomposed instance may legitimately use different certified methods in separately justified components or branches.

### Initial Boolean catalogue

The established Boolean correspondences support a small catalogue: AND preservation for Horn relations; majority preservation for bijunctive relations; ternary XOR/minority preservation for affine relations over GF(2). These are selected cases, not the entire Schaefer classification. Constant-valid classes and other useful cases remain possible. The exact finite-domain, fixed-language scope matters; failure of a small candidate-operation search proves neither hardness of the particular instance nor absence of another tractability argument. See D13-E01.

For a majority-closed Boolean relation, its unary/binary projections can supply an exact 2-CNF description. Each forbidden projected tuple becomes a clause excluding it. Do not discard an empty relation: it represents false, even though preservation conditions are vacuous. Nullary relations, if later admitted, need their own explicit truth-value treatment.

**New finite evidence:** P01 examines all 256 Boolean ternary relations. Exactly 166 are majority-closed and reconstructed by the selected projection conjunction. The emitted 2-CNF is tested with every complete input pin, yielding 1,328 implication-graph decisions checked against original tuple membership. The same group finds 52 affine-closed relations, including the empty relation, and independently checks equation reconstruction for nonempty ones. Contradictory even/odd parity relations retain full pair projections, so the binary projection route is deliberately rejected for them.

### New synthesis: derive closure evidence instead of repeatedly enumerating enormous relations

Primitive-positive construction uses conjunction, equality, variable wiring/identification, and existential quantification. Polymorphisms are preserved by these operations. This is established theory (D13-E01); the proposed Loom benefit is a small **derivation of solver applicability** attached to a relation-building expression.

For example,

    T(x,z) ⇔ ∃y. R(x,y) ∧ S(y,z).

If p preserves R and S, take k satisfying T-tuples and their existential witnesses. Apply p to the x, y, and z coordinates. Preservation of R and S supplies a witness for the combined T-tuple. This proves preservation without materializing T's entire relation table.

That suggests a practical producer/checker split:

    checked finite relation leaves
        → checked relation-construction derivation
        → inherited operation-preservation witness
        → selected representation conversion and solver.

A known majority operation needs no unbounded synthesis search. A proposed learned operation can be checked using the same interface. Counterexamples should include the violating input tuples and resulting tuple, which gives discovery a useful repair signal without trusting its classifier.

Arbitrary disjunction is not a closure-preserving constructor. Three singleton ternary relations containing `000`, `110`, and `101` each preserve majority; their union does not, since majority returns `100`. Pinning arbitrary constants additionally needs preservation of the relevant singleton predicates; idempotent operations suffice. These are precise boundaries on the construction language, not reasons to abandon it.

P02 checks all 256 compositions of Boolean binary relations and the disjunction counterexample. The general preservation argument remains mathematical reasoning, not a machine-checked theorem in this package.

### Keep optimization separate

A CSP decision witness does not automatically justify minimizing arbitrary added costs. For the optimization version, retain the report's **fractional polymorphism** route. For a finite-valued rational template, a binary symmetric fractional polymorphism characterizes exactness of the basic LP relaxation; for general-valued templates allowing infinity, the corresponding characterization uses symmetric fractional polymorphisms of every arity. Do not replace the latter requirement with a two-input test. D13-E02 states these scopes.

A concrete initial checker uses the distribution assigning probability 1/2 to Boolean AND and 1/2 to OR. For a cost f, verify

    [f(min(x,y)) + f(max(x,y))]/2 ≤ [f(x)+f(y)]/2.

For binary Boolean costs, this is equivalent to

    f(00)+f(11) ≤ f(01)+f(10).

P04 tests all 81 cost tables with entries in {0,1,2}; 50 pass. This is an exact witness checker, not an executed LP-exactness theorem or a claim that any feasible 2-SAT solver optimizes those costs.

For later constructive-real costs, a finite list of inequalities can sometimes be certified by interval separation or symbolic evidence. The rational-input complexity theorem is not automatically transferred to arbitrary real oracles, and equality cases may require non-numerical evidence. This is a future realization problem, not a reason to coerce costs into machine floats.

**Next experiment:** one authentic finite relation catalogue, a known candidate operation, a checked conversion, and an actual independently specified solver consumer. Add compositional relation recipes next. Measure catalogue size, checking effort, conversion size, and solving cost separately. The applicability certificate and executable result correspondence remain distinct.

## RC-522 — Complete residual case decompositions recover “almost tractable” structure without approximate classification

**Sources:** D13-R §2; D13-E03. **Lineage:** RC-148/149, RC-309, RC-366, RC-418/419, RC-510, RC-521. **Disposition:** RECOVER-CONSTRUCTION; RECOVER-EXPERIMENT.

The report recovers a useful alternative to either globally recognizing a tractable class or heuristically pretending that a failed fit succeeded: identify a small set of variables such that **every assignment** leaves a tractable residual. This is the established strong-backdoor idea. A heterogeneous backdoor permits different certified classes on different branches; it can be much smaller than a homogeneous one, but finding it remains a separate task.

For k Boolean variables, direct exhaustive branching has 2^k cases. A supplied backdoor plus complete residual verification can be useful without an optimal-backdoor finder. Weak backdoors or one successful branch are insufficient for a universal UNSAT conclusion.

**New finite evidence:** P03 uses a ten-clause catalogue over four variables in which every three-literal clause contains x0. Across all 1,024 subsets, the two x0 assignments yield 2,048 residual 2-SAT decisions. The combined results agree with exhaustive original assignments. Seven of those formulas are unsatisfiable. The backdoor is supplied, not discovered.

### New synthesis: a certified case tree can be adaptive

A fixed backdoor set is one useful representation. A more flexible proposal is a finite case tree whose internal nodes choose a variable or another exhaustively covered decision. Different branches can choose different later variables. Each leaf carries either a checked contradiction or a residual interpretation and applicable solver witness.

This is not automatically a classical fixed-set strong backdoor; label it a **complete case-decomposition certificate**. Its correctness is a simple compositional obligation:

- Branches cover every admitted value of the selected decision.
- Each residual is exactly the original problem under that path's assignments.
- Every leaf's selected method applies and its answer/witness translates back.
- The consumer combines leaf answers with the correct rule.

For satisfiability, a valid successful branch proves SAT; concluding UNSAT requires all covered branches to fail. For optimization, combine conditional optimum values with min and retain all fixed costs and witness reconstruction. For counting, avoid overlap or correct multiplicity; a SAT-preserving existential gadget need not preserve numbers of assignments.

A shared DAG can avoid solving identical residuals repeatedly, but equivalence must bind fixed assignments, variable correspondence, costs, and witness reconstruction—not merely the same residual spelling. A partial discovered tree can already be useful: recognized branches use their specialized solvers while remaining leaves use an exact general method. That gives an anytime construction path without reclassifying the entire instance prematurely.

**Connection to the governor:** finding a residual certificate, branching, numerical refinement, and solving a recognized leaf are different priced actions. Their feasibility is checked independently of the policy selecting them. No new universal controller is required to test this.

## RC-523 — Quadratic boundary operators can replace interiors, with explicit reconstruction and error certificates

**Sources:** D13-R §4; D13-E04. **Lineage:** RC-418, RC-509, RC-511/512, RC-518/519. **Disposition:** RECOVER-CONSTRUCTION; HIGH-VALUE BOUNDARY SERVICE.

The report's Schur/Kron construction is an exact operator-valued instance of the boundary-function idea. It is not graph compression judged by appearance. For a symmetric quadratic expression with boundary b and interior i, write

    E(b,i) = bᵀAb + 2bᵀCi + iᵀDi − 2f_Bᵀb − 2f_Iᵀi + c,

with D positive definite. Set

    X = D⁻¹Cᵀ,       r = D⁻¹f_I,
    S = A − CX,      g = f_B − Cr,      k = c − f_Iᵀr.

Then the minimizing interior and boundary value are

    i*(b) = r − Xb,
    E_min(b) = bᵀSb − 2gᵀb + k.

The load vector and constant are essential for the value contract. A matrix-only representation can preserve part of the response while reporting the wrong minimum. Eliminating two unit edges in series gives conductance 1/2, not 0 or 1.

### New synthesis: check solves, not a literal inverse artifact

The reusable certificate need not store a full D⁻¹. It can retain X, r, and an appropriate positive-definiteness certificate, then check

    DX=Cᵀ,       Dr=f_I,

and the displayed definitions of S, g, k. The central identity is

    E(b,i) = E_min(b) + (i+Xb−r)ᵀD(i+Xb−r).

It gives both the lower-bound argument and witness reconstruction. An exact LDLᵀ factorization with positive pivots is one candidate positivity certificate; this package does not implement that checker. Factorized or sparse solves may be preferable, while fill-in can make the reduced operator dense. A smaller vertex set does not guarantee a smaller representation.

The identities justify all boundary queries at once. A consumer needing only the minimum need not reconstruct the full interior. A consumer needing an actual full solution must request i*(b) and retain the reconstruction relation.

### New derivation: an approximate interior can still give a rigorous answer interval

For a candidate interior î, define residual

    ρ = Dî + Cᵀb − f_I.

Square completion gives

    E(b,î) − E_min(b) = ρᵀD⁻¹ρ.

If a separately certified λ>0 satisfies D ⪰ λI, then

    E(b,î) − ||ρ||²/λ ≤ E_min(b) ≤ E(b,î).

This is a useful link to Gosper/refinable reals: a consumer may need only a separated value bound, not an exact matrix inverse or a completed interior solution. The lower spectral bound cannot be inferred from “the residual looks small.” Interval arithmetic must enclose every quantity with the correct direction. Exact equality checking for general real-valued coefficients requires symbolic evidence or an explicitly incomplete procedure.

**New finite evidence:** P06 checks 4,374 candidate-energy queries on 27 weighted four-vertex path networks with exact rational loads and boundaries. It verifies solve identities, square completion, exact residual error, and the enclosure above. Here λ=min(first edge weight,last edge weight) is justified by the explicit interior matrix decomposition, not by an approximate eigenvalue computation. Omitting the constant is detected on 1,944 boundary/load queries.

**Singular alternative, derived but not implemented:** for positive-semidefinite D, a finite minimum requires `f_I−Cᵀb` to lie in its range. Under that condition a pseudoinverse and nullspace description can supply minimizers. Otherwise a nonzero linear component along a null direction makes the energy unbounded below. This could be a separate exact boundary result rather than a generic inversion failure, but it needs a selected checker and scope.

Kron reduction preserves selected boundary response. It does not by itself preserve time-step transition probabilities, all spectral information, arbitrary constraints, or TSP visitation requirements. Retain those as different consumers.

## RC-524 — Stochastic quotients preserve class-level behavior; approximate quotients can carry a finite-horizon error budget

**Sources:** D13-R §5; D13-E05. **Lineage:** main-branch RC-505, RC-429, RC-512/513/516; not alternate D10-P:RC-505. **Disposition:** RECOVER-CONSTRUCTION; RECOVER-EXPERIMENT.

Let P be a finite row-stochastic transition matrix and C the 0/1 matrix mapping concrete states to partition classes. Exact strong lumpability is expressed by

    PC = CQ,

where Q is row-stochastic on the classes. Equivalently, every pair of states in one class has equal total transition probability into each destination class. This established condition preserves the class process for arbitrary initial distributions (D13-E05).

For the path kernel

    P = (1/8) [[5,2,1],[2,4,2],[1,2,5]],

merge the endpoints into E and keep the middle M. Then

    Q = [[3/4,1/4],[1/2,1/2]].

Uniform original stationary mass pushes to `(2/3,1/3)`, not uniform mass on two classes. P07 checks the matrix relation, stationary pushforward, and 381 finite class-trajectory probabilities through six transitions from each original state.

### New synthesis: preserve the class mass in the graph-operator representation

For an undirected Laplacian L and an equitable partition C, define

    M = CᵀC,     L_hat = CᵀLC,     L_bar = M⁻¹L_hat,

and verify `LC=C L_bar`. Then direct multiplication gives

    (I+τL)⁻¹ C = C (I+τL_bar)⁻¹
               = C (M+τL_hat)⁻¹ M.

Thus the compressed resolvent uses both an energy matrix and a mass matrix. Dropping M is generally wrong. The endpoint/middle partition has M=diag(2,1); its quotient is not a symmetric transition matrix with uniform class mass.

This is a derived specialization of the invariant-subspace relation, not a new general graph-quotient theorem. P08 checks four rational τ values. It rejects treating the unweighted coarse Laplacian's resolvent as the correct quotient.

This reduction differs from RC-523. **Lumping aggregates states while preserving selected dynamics; Kron reduction eliminates interior variables while preserving boundary response.** They can be components of a larger method only when each next consumer asks for the property actually retained.

### New derivation: controlled approximation rather than approximate equality

An almost-lumpable chain can still have a useful finite-horizon model. Suppose a supplied stochastic Q satisfies, for every concrete state x,

    TV((PC)[x,·], Q[class(x),·]) ≤ ε.

Starting the quotient at the exact pushed-forward initial distribution, the class distributions after t steps differ in total variation by at most `min(1,tε)`. Proof: each concrete step contributes at most ε after aggregation, and multiplication by a stochastic matrix does not increase total variation. This is a marginal-distribution bound, not an assertion of exact path-process equivalence.

If α<1 is a verified total-variation contraction bound for Q, the same argument yields

    error_(t+1) ≤ ε + α error_t,
    error_t ≤ ε(1−α^t)/(1−α).

P09 perturbs one row of the exact example and checks 117 transient comparisons through time 12 at three rational defect sizes; Q has α=1/4. This experiment checks the displayed small model, not a general approximate-bisimulation implementation.

For controlled processes, all relevant action kernels and observations/rewards/permissions must respect the selected correspondence. A policy depending on the hidden concrete representative can invalidate the quotient even when every uncontrolled kernel was valid. A policy expressed only through class state—or class history with the appropriate model—provides a narrower legitimate use. Do not silently extend this to every adaptive controller.

The practical product can therefore be either an exact finite quotient or a smaller model with a declared horizon and certified error. This recovers more of the historical coarse/fine intuition without calling close transition rows identical.

## RC-525 — Boundary and numerical approximation can be refined independently under a consumer's explicit error contract

**Sources:** new synthesis from D13-R §§2,4–6 and Draft12 RC-517–RC-520; not a claim that the historical conversations already contained this construction. **Lineage:** RC-366, RC-469, RC-506, RC-509/510, RC-518/519, RC-523/524. **Disposition:** RECOVER-CONSTRUCTION; RECOVER-EXPERIMENT.

The report makes exact structural recognition and exact boundary response concrete. Gosper Reals make numerical information demand-driven. Together they suggest a useful additional route: a consumer can choose between refining the **representation of the problem** and refining **numbers inside the current representation**, while retaining separate error accounts.

### A small general inequality

Let C(b) be the true finite-boundary cost and C_hat(b) a surrogate with a **uniform** certified bound

    |C(b)−C_hat(b)| ≤ ε

on the full boundary domain relevant to the consumer. For an unchanged exact exterior E(b), define F=C+E and F_hat=C_hat+E. Then

    |min F − min F_hat| ≤ ε.

If b_hat minimizes F_hat, its true regret satisfies

    F(b_hat)−min F ≤ 2ε.

With an η-suboptimal surrogate solver, the bound becomes `2ε+η`. These inequalities follow by applying the error bound at the selected point and a true minimizer. They preserve an approximation contract; they do not preserve the exact minimizer in general. P10 checks 19,683 three-boundary-state examples, including 417 tight `2ε` outcomes.

A measured average discrepancy is insufficient. Every boundary choice the exterior may exploit needs the stated coverage, or the consumer must restrict the domain explicitly.

### An interval interface is often better than one global epsilon

For each feasible candidate b, retain `F(b)∈[l_b,u_b]`. Then

    min_b l_b ≤ min_b F(b) ≤ min_b u_b.

Choosing a feasible candidate j with a certified upper cost u_j gives

    F(j)−min_b F(b) ≤ u_j−min_b l_b.

This can certify an epsilon-optimal choice even when candidate intervals overlap. A lower bound for an unenumerated remainder must be included; incomplete candidate coverage cannot establish a global optimum bound. The candidate needs a feasible witness for the original problem, not merely a relaxed state whose cost looks good.

Useful actions now include: refine one Real observation; improve one interior solve; enlarge a boundary representation; split a residual into exact tractable cases; improve the feasible incumbent; or stop because the requested gap is already established. None must be driven by an AI policy initially.

### Keep different uncertainties distinct

If structural approximation contributes ε_s and certified numerical approximation contributes ε_n to the same pointwise cost under compatible hypotheses, their sum can bound that cost discrepancy. Do not use extra CF terms to erase a structural modeling error, recover unavailable measurement information, or prove that the entire constraint system was represented.

For a quadratic service, RC-523's residual certificate supplies a structural/solve enclosure; a CF engine can refine evaluation of its entries. For a stochastic service, RC-524's aggregation defect and numerical coefficient error require an explicit transition-error calculation and horizon. For finite combinatorial boundaries, exact rational cost tables can be the first experiment before any CF engine exists.

**Proposed integrated experiment:** a tiny residual problem with two valid boundary realizations and lazy cost observations. Fix an exact or epsilon-optimal request before choosing the execution policy. Compare numerical-only refinement, structure-only refinement, and a policy choosing between them. Check the final requested result relationship and every pruning certificate; do not require identical intermediate intervals or identical search traces. This makes precision acquisition and structural analysis comparable priced actions without conflating their meanings.

# 86. Dated reassessments of existing entries

## 86.1 RC-511 and RC-001–RC-004: modular obstructions are a positive recovery of finite algebra

**Basis:** D13-R §3 and D13-E06. **Assessment:** strengthen the existing record, rather than allocate another generic obstruction identity.

For integer A,b, a modulus m≥2 and integer row vector y certify impossibility of Ax=b over integers when

    yᵀA ≡ 0 (mod m),        yᵀb ≠ 0 (mod m).

This works because any integer solution would make both sides equal modulo m. For the triangle degree-one equations, y=(1,1,1), m=2 certifies the parity conflict although the rational solution has all edge values 1/2. The ordinary degree-two triangle is not refuted by that certificate.

The construction is a useful regrounding of the old syndrome intuition: the output is an exact obstruction to a declared integer system. It is not a Reed–Solomon decoder for arbitrary TSP structure. Passing the relaxation does not prove Boolean values, nonnegativity, or connectivity.

A composite modulus can be essential to a small certificate. `4x=2` has no contradiction modulo 2 but does modulo 4. A prime-field-only checker would miss this certificate family; retain modular rings, not only fields.

Smith normal form supplies a systematic source of such information. With `D=UAV` and U,V unimodular, consistency requires the appropriate nonzero diagonal d_j to divide `(Ub)_j`, and zero rows require `(Ub)_j=0`. A failing divisibility test provides the row of U and modulus |d_j| as the obstruction. A zero-row contradiction instead provides an exact rational/linear obstruction. The transforms and right-hand side binding matter: diagonal invariant factors alone do not explain a particular b.

Sage documents the transformation-matrix interface; it was researched, not executed. P05 independently scans 2,025 small matrix/right-hand-side subjects, finds 760 modular certificates using moduli 2,3,4, and checks that none conflicts with an explicitly enumerated small integer solution. This finite cross-check is not a completeness proof for the search or an SNF implementation. The soundness of each displayed modular certificate is the elementary algebraic argument above.

A branch-local obstruction can carry its fixed-decision assumptions and exclude that branch. Learning a reusable global nogood needs a justified implication from those assumptions, not merely the same modulus or syndrome bytes.

## 86.2 RC-507/508: finite-control summaries are a useful intermediate step before general recursion analysis

**Basis:** D13-R §6; historical `Closed semirings for Kleene star` and `Monoid-Tree synthesis for MapReduce` leads in the shared Joanna/Regina2 material; D13-E07.

Let Q be a fixed finite control set and M a declared compositional summary monoid. A block can be summarized by

    S: Q → Q × M.

For A then B, first obtain `(q1,m1)=A(q)`, then `(q2,m2)=B(q1)`, and return `(q2,m1⋅m2)`. Associativity follows from function composition and M's law; the finite table is an executable representation. The row selected by the entering state is essential.

For checked increment or scalar resource-count traces, use the inherited `(Δ,l,h)` prefix monoid. The controller can change the increment according to its finite mode. If a branch tests the unbounded numeric accumulator in a way not captured by the selected finite state, this fixed table is not sufficient; use a proven finite abstraction, guarded/piecewise summary, or leave the block unsummarized. Finite control is a hypothesis, not a property of every program.

P11 checks 255 binary words, 1,793 split compositions, and 3,570 bounded-state executions against sequential stepping. A recursive grammar is checked by explicit expansion through depth 7, then summarized through depth 60 without expansion. The large-depth result is a reference computation over exact integers; it does not prove current Loom code generation, bit-complexity bounds, or the real live-owner census.

Nondeterministic alternatives lead naturally to weighted transition matrices. Boolean, min-plus, and probability algebras answer different questions. Finite products need only their selected semiring operations. Infinite closure additionally needs the corresponding star/convergence/well-definedness hypotheses: reachable negative-cost cycles, divergent probability sums, or nonterminating effects cannot be removed by naming Kleene star. Preserve path reconstruction and cost factors where the consumer needs them.

This strengthens the old grammar idea without turning a shortest walk into a Hamiltonian tour. Visited-set or boundary feasibility information remains necessary for that different problem.

## 86.3 RC-507: interval summaries are a smaller representation for a weaker consumer

**Basis:** D13-R §7. The report connects this to earlier CORE9 work; that earlier document was not independently retrieved here. We derive and test the stated construction directly rather than claim a new review of CORE9.

For ordered checked integer translations on carrier [L,U], a prefix summary `(Δ,l,h)` has successful input interval

    [a,b]=[L−l,U−h],

including empty-prefix bounds. A weaker observer asking only for final value or one common overflow result can retain `([a,b],Δ)` and one canonical always-failure element for an empty interval.

Composition of two nonempty summaries is

    ([a_A,b_A] ∩ [a_B−Δ_A,b_B−Δ_A], Δ_A+Δ_B),

normalized to always-failure if the intersection is empty. The intermediate arithmetic needs a safe implementation. For nonempty summaries both an input and output inhabit [L,U], which implies |Δ|≤U−L; this does not permit unchecked machine arithmetic while computing an ultimately empty candidate.

The summary forgets the first failing position. `+1,−1` and `+0,+1,−1` have the same final-value/common-overflow behavior but fail at different positions from U. Retain a decomposition tree or stronger observation where location matters.

P12 checks 1,820 executions and 1,600 compositions and the first-failure distinction. These are two related representations with explicit consumers, not contradictory choices about which one is the only correct summary.

## 86.4 RC-309, RC-469 and RC-506: applicability can be checked before complete automation exists

The first algebraic-recognition experiment does not need full Mathlib import or synthesis of arbitrary polymorphisms. A fixed operation catalogue and finite explicit relations suffice. An importer may later provide the relevant preservation or algorithm-applicability theorem through its exact interpretation; imported validity, interpretation, executable conversion, and solver behavior remain separate relationships.

The same exact consumer claim can have several evidence routes: direct finite enumeration, a compositional preservation derivation, a theorem instantiation, a supplied residual decomposition, or an appropriate numerical enclosure. A smaller representation is useful only when it preserves the required subject and observations. Discovery may choose the cheapest candidate evidence, but cannot silently change the requested result contract or its assumptions.

This is a more practical account of SRE's first role than requiring a universal mathematical recognizer before any useful structural dispatch.

# 87. Corrections and refinements to the Gosper increment

The new boundary methods strengthen the case for RC-517–RC-520, but three assertions in Draft 12 need explicit refinement. The old text remains historical; this section is the later assessment.

## 87.1 Compare whole-real enclosures across changes of CF coordinates

Draft12 describes tightening `tail_interval` while preserving committed terms. Within one unresolved coordinate, interval nesting is appropriate. Once a term is committed, the residual coordinate changes by a fractional-linear transformation. Raw old/new tail intervals need not be subsets.

For example, x≈3/2 can start with enclosure `[1,2]`. After committing prefix `[1]`, the residual tail t represents `x=1+1/t`. Tail bounds `[5/3,5/2]` imply whole-real bounds `[7/5,8/5]`, which refine `[1,2]` even though the numerical tail interval itself is not contained in `[1,2]`.

The correct invariant is about the denoted whole-real enclosure after applying the prefix's transformation, respecting orientation, endpoints, and poles. P13 checks this exact rational example. Collins's interval-enriched representation also distinguishes digit-producing updates from refinements in the current coordinates (D13-E08).

## 87.2 Do not demand identical intermediate observations from different correct policies

Draft12 RC-520's proposed discriminator requires byte-identical certified output observations across operand-refinement policies. That is too strong without an independently selected canonical-observation protocol. Different policies can produce different valid enclosures, consume different terms, or establish the same requested fact at different stages.

The correct cross-policy tests should check: fixed subject; sound observation; refinement progress under the selected productivity assumptions; the consumer's required accuracy or established decision; explicit interruption; and the recorded work. Different exact-real realizations also need their own correspondence. If deterministic replay is required for one fixed policy/input/tool configuration, test that separately.

For sqrt(2), both `[7/5,3/2]` and `[141/100,142/100]` are valid rational enclosures, established by squaring their positive endpoints. They have different serialized contents. P13 preserves that simple counterexample. No CF arithmetic engine was run.

## 87.3 Overlapping intervals prohibit an unsupported interval-only verdict, not every other proof

Draft12 RC-519 says an exactness-critical prune is forbidden while intervals overlap. It also proposes identical pruning across different strategies. Both need narrower wording.

The test `lL≥uU` is one sufficient minimization-prune certificate. Its failure means that **those intervals alone** do not justify that test. A separately established equality, symbolic inequality, dominance argument, or exact algebraic calculation may justify the prune despite overlapping numerical enclosures. Conversely, two valid refinement/search policies need not prune at the same time or visit the same nodes.

A cost tie can be pruned when the consumer needs one optimum and an incumbent of that cost already exists. Enumerating every optimum needs different tie handling. An epsilon-optimal request can stop once its certified gap is small enough even with overlapping candidate intervals. P14 checks all three distinctions on finite exact examples.

The policy-comparison obligation is **sound individual decisions and the same requested result guarantee**, not identical traces. Same chosen witness is required only when deterministic tie selection is part of the selected contract.

## 87.4 Preserve domain and productivity conditions

A general real observation such as equality, floor at an integer boundary, or an exact fixed CF prefix can remain unresolved even though approximation requests make progress. Division needs its nonzero-domain handling; a denominator whose current interval crosses zero is not automatically zero, nor a valid reason to invert that interval as if bounded. Collins's approximation construction is not a general total decision procedure for such questions.

Retain exact mathematical subject/producer identity and justified equivalence links. Do not infer a computable universal canonical identifier for arbitrary equal reals. Cache identity and observation identity remain different, as do mathematical undefinedness and resource interruption.

These refinements make the Gosper interface more useful for heterogeneous consumers rather than displacing it with a floating-point semantic model.

# 88. Practical research sequence and verification account

## 88.1 Smallest useful sequence

**First:** implement the finite relation-catalogue recognition-to-solver experiment, including complete relations, exact operation identity, converter, and source-result checks. Then add a supplied backdoor and complete residual case coverage. This directly tests the report's strongest recovered mechanism.

**Second:** expose one exact quadratic boundary service and one modular obstruction checker. Both return compact mathematical objects that another consumer can use. Use exact rational/integer arithmetic before CF integration.

**Third:** test one stochastic quotient and one finite-control summary on a genuinely relevant small controller or protocol model. Measure the representation size and checking cost, not only the number of reduced states.

**Fourth:** connect a real numerical-refinement producer to one of those consumers. Test the separate value of a better boundary model and finer numeric observations. Keep exact and epsilon-result requests explicit. A favorable toy is not proof of faster arbitrary TSP or a new Foundation prerequisite.

No repository or gate changes are proposed by this recovery increment. The current compiler path and separate developer-verification pilots remain independently selected work.

## 88.2 New exact reference groups

All groups use Python integers and `fractions.Fraction`; no acceptance predicate is implemented with Python `assert`. The same source was executed under ordinary Python, `-O`, and `-OO`, and the three result files are byte-identical.

| Group | Exact executed scope | Important limitation |
|---|---|---|
| P01 | 256 ternary Boolean relations; 166 majority-closed; 52 affine-closed; 1,328 pinned 2-SAT checks | A finite catalogue, not a general recognition-complexity result |
| P02 | 256 binary relational compositions; disjunction counterexample | General pp-preservation remains a mathematical argument |
| P03 | 1,024 formulas; 2,048 residual decisions | Backdoor supplied; no discovery performance claim |
| P04 | 81 binary rational-valued cost tables; 50 half-AND/OR witnesses | No LP solve or general exact-relaxation implementation |
| P05 | 2,025 matrix/RHS subjects; 760 found modular obstructions | No SNF implementation or complete obstruction search |
| P06 | 27 weighted networks; 4,374 energy/residual queries | Selected rational SPD interiors, not arbitrary real linear algebra |
| P07 | Exact stochastic quotient; 381 trajectory probabilities | Fixed chain and partition |
| P08 | Four mass-weighted resolvent quotient checks | Equitable partition verified; no arbitrary coarsening |
| P09 | 117 approximate-quotient comparisons, horizon 12 | Marginal total-variation error, not exact path equivalence |
| P10 | 19,683 boundary-cost queries; 417 tight regret cases | Finite complete boundary domain |
| P11 | 255 words; 1,793 splits; 3,570 state/resource conditions | Control and scalar-count model, not real ownership |
| P12 | 1,820 interval-summary executions; 1,600 compositions | Weaker final-value/common-failure observation |
| P13 | CF-coordinate transport and two distinct valid sqrt(2) bounds | No Gosper/Collins engine |
| P14 | Overlap, independent comparison, tie and epsilon controls | No branch-and-bound implementation |

The reported counts are not summed into one pseudo-test total: their units differ. The bundle includes the source, results, input hashes, preservation check, and reversible documentary patch. It does not include fonts, verifier binaries, or an invented copy of the unavailable third-review reference ZIP.

## 88.3 Primary references consulted

External references below are local to this increment; earlier bibliography keys retain their original meanings. These are supporting theory or tool interfaces, not evidence of current Loom implementation.

**D13-E01.** Libor Barto, Andrei Krokhin, Ross Willard, *Polymorphisms, and How to Use Them*, in *The Constraint Satisfaction Problem: Complexity and Approximability*. The pp-construction material and Boolean/majority solver scope were inspected, including PDF pages 7 and 30. The document predates later resolution of the finite CSP dichotomy; no outdated open-conjecture statement is imported as current.

`https://drops.dagstuhl.de/storage/02dagstuhl-follow-ups/dfu-vol007/DFU.Vol7.15301.1/DFU.Vol7.15301.1.pdf`

**D13-E02.** Vladimir Kolmogorov, Johan Thapper, Stanislav Živný, *The power of linear programming for general-valued CSPs*, arXiv:1311.4219v3; SIAM J. Computing 44(1), 2015. Supports the distinct finite-valued and general-valued fractional-polymorphism conditions.

`https://arxiv.org/abs/1311.4219v3`

**D13-E03.** Serge Gaspers, Neeldhara Misra, Sebastian Ordyniak, Stefan Szeider, Stanislav Živný, *Backdoors into Heterogeneous Classes of SAT and CSP*, arXiv:1509.05725v2; JCSS 85, 2017. Supports the strong/weak and heterogeneous-backdoor distinctions; does not certify a proposed particular backdoor.

`https://arxiv.org/abs/1509.05725v2`

**D13-E04.** Florian Dörfler and Francesco Bullo, *Kron Reduction of Graphs with Applications to Electrical Networks*, arXiv:1102.2950. Boundary-response and Schur-complement precedent. Loaded square completion and residual bounds in this increment are explicitly derived specializations.

`https://arxiv.org/abs/1102.2950`

**D13-E05.** Martin Nilsson Jacobi and Olof Görnerup, *A dual eigenvector condition for strong lumpability of Markov chains*, arXiv:0710.1986v2. Its equal aggregate-transition criterion supports exact lumpability. The elementary finite-horizon approximate bound here is independently derived; no spectral algorithm from that paper was implemented.

`https://arxiv.org/abs/0710.1986v2`

**D13-E06.** SageMath, *Dense matrices over the integer ring*, `smith_form` documentation; consulted 2026-09-13. Documents transformation matrices with `D=UAV`. Sage was not executed.

`https://doc.sagemath.org/html/en/reference/matrices/sage/matrix/matrix_integer_dense.html`

**D13-E07.** Mehryar Mohri, *Semiring Frameworks and Algorithms for Shortest-Distance Problems*, Journal of Automata, Languages and Combinatorics 7(3), 2002, author publication page. Supports precisely scoped weighted path algorithms, not a blanket solution of arbitrary recursive programs.

`https://cs.nyu.edu/~mohri/distance.html`

**D13-E08.** Michael J. Collins, *Transcendental Functions on Continued Fractions*, arXiv:2412.19929v2. Sections 3.1–3.6 distinguish interval-enriched digit processing, approximation extraction, heuristics/productivity, and division behavior. Its use here refines Draft12's proposed observation interface, not a claim that this package implements the paper.

`https://arxiv.org/html/2412.19929v2`

## 88.4 Resulting direction

The strongest new research path is **certified structural dispatch with reusable, consumer-specific boundaries**. A relation's closure operation can justify a solver; a complete residual tree can isolate the difficult part; a modular row can explain an integer impossibility; a reduced quadratic can answer many boundary queries; a stochastic quotient can preserve or bound class behavior; and a finite-control summary can replace repeated expansion. Gosper/Collins refinement then supplies numbers only as accurately as those consumers need.

The improvement is not to make every old metaphor into one universal mechanism. It is to recover several concrete mechanisms that can cooperate without losing the statements, correlations, costs, and domains that make their outputs useful.
