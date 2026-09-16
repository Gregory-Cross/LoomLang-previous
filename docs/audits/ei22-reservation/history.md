# EI22: source catalogue closes A installation-history bound

Status: COMPLETE for the assigned mathematical A-history/copy contribution; no complete U_A, reservation implementation, admission result, or acceptance. The source-to-first-shape relation below avoids assuming A agrees with declared V4 flow shapes. Its conservative growth bound can be expensive; usefulness requires corpus evaluation by the parent.

A, I1, CM and P name the exact files in DEPENDENCIES.json. All dependency hashes match EI22 before-source; HEAD/index match the card. Previously read required skills remain unchanged; current initializer routing was supplied by the parent. This extends the EI21 injection and counts logical candidate/origin owners, not allocator bytes.

## Source dimensions and timing

P:5330–5333 builds and installs fresh topology before S and reservation at 5373–5395. P:4803–4819 successfully constructs shadow before entering A. Thus a prefix reaching A has the completed topology and I1 invariants below; failure earlier creates no A replay ownership. This conditional reachability fact does not authorize preceding topology/I1 work.

For a definition d, N_d is its structural occurrence count, F_d its CatFanout occurrence count, E_d its CatInl/Inr occurrence count. Use occurrences, including repeated ports, not distinct graph nodes. CM:1010–1026 checks the total N<=65,536 before retaining paths. A:975–999 recollects/checks occurrences before replay. Define active_d by the exact A:1003–1023 predicate for the selected include_ordinary mode. Inactive definitions have no state replay.

Define the source semantic-object leaf function:

    lambda(Callable(_)) = 1
    lambda(Unit | I64 | Bool) = 0
    lambda(Product(fields) | Sum(fields)) = sum(lambda(field) for each port)

Repeated equal child IDs contribute repeatedly. Do not traverse a callable's protocol domain/codomain for this function: CM:1337–1342 treats Callable as a leaf. I1:671–685 visits all semantic objects/protocols; 817–828 rejects cycles; its successful completion precedes A. The Product/Sum subgraph is therefore acyclic on the reached domain. The function is well-defined by a source-DAG fold, without constructing unfolded trees.

Let Q_d be max(1,lambda(x)) over the semantic roots that A can request for d: root source signature or fallback definition domain, and every present node target signature in d. Taking all source semantic objects instead is a sound simpler catalogue. CM:2060–2092 identifies these roots; CM:1289–1416 builds exactly the corresponding Open shape. This bounds the very first seed and every partial seed construction, before the first A slot exists. Missing signatures yield NonCallable where the helper permits them; errors cannot create larger retained seeds. The extra 1 covers a fresh construction's singleton Callable leaf.

Q_d is source-obtainable but **is not calculated by the current S census**: P:2476–2503 counts object entries, not repeated Product/Sum ports or unfolded leaves. A future up-front use must explicitly compute/check this dimension before authorizing replay, account for that computation, and disposition its early-failure behavior. No such preflight is implemented or implicitly approved here. Acyclicity established later by I1 is a theorem premise for reached A; an earlier calculation must detect cycles itself or reuse a separately justified prior invariant. Integer overflow cannot be treated as a valid small Q.

## First installed shapes, including rejecting transients

Set G_d=Q_d(E_d+1)2^F_d. Every successfully installed input/output slot has at most G_d callable-leaf positions.

Proof: after its first installation, a slot's structural tags, child lengths and Callable protocols are fixed. A:419–420,475–476,491–492 rejects incompatible joining; A:569–573 installs only a changed compatible result. Changing knowledge never changes positions. Consider the maximum leaf count among installed slots and Q_d. Input assignments clone/subselect existing inputs or suffix-open their leaves. Other output cases clone/subselect an existing slot/input, return an Open seed, produce one Callable construction, or join equal shapes. These cannot increase that maximum.

The only exceptions in the exhaustive A:1093–1448 match are CatFanout (1141–1145), which concatenates two output-slot shapes and at most doubles the maximum, and CatInl/Inr (1165–1176), which replaces one seed subtree with input and adds at most Q_d. Each such occurrence can increase the installed maximum only on its output slot's **first** successful installation. Later successful updates preserve that slot's shape; a differing result rejects. There are at most F_d doublings and E_d additions. Ordering all additions before all doublings upper-bounds every ordering, giving G_d. First input installations cannot add another growth event because their incoming trees already obey these bounds.

A fresh output that will fail at installation can have up to 2G_d leaves (fanout), or G_d+Q_d<=2G_d (injection). It is not counted as a new fixed slot. Exact joins retain no result shape larger than their compatible operands; suffix rewriting preserves positions. Thus larger first/rejected transient shapes are covered rather than assumed equal to source target signatures. This is an induction on first installations, not a flow-sensitive abstract interpreter.

## Candidate/origin catalogue

Make a source-wide catalogue C of non-current construction-occurrence subjects (owner,path,helper,kind). CM:518–635 emits at most one construction per reachable site; CM:899–939 deduplicates sites; I1:1389–1474 expands each non-current construction over its structural paths. Each catalogue subject determines exactly one construction origin and produced-helper candidate. Therefore |C|<=N; multiplying separately by number of candidate definitions would be unnecessary.

For d, C_d contains its local non-current construction subjects and, for every local CurrentClosure helper, all catalogue subjects with that helper. Including nonrecursive kinds in the latter set is conservative; I1:1949–2074 actually selects only Fix/recursive-Curry relations. A:859–912 copies that proven origin list or emits the single local subject. All other raw-replay arms only copy, union, project, or open knowledge. The sole direct-origin call is cfg(test) A:2481–2489 and does not feed this constructed replay. Hence every closed pair (candidate,origin) in d belongs to C_d.

Write c_d=|C_d|. Set K_d to the maximum catalogue list size at a local construction: one for a non-current construction, and the same-helper catalogue size for CurrentClosure; zero if none. Thus K_d<=c_d. This is a conservative source catalogue, not a claim that every member reaches every leaf.

For an actual first-installed slot shape with position set P_s, its universe is P_s x C_d, so b_s=|P_s|c_d bounds position-specific memberships. The same origin at two leaves counts twice. Uniform source bounds are q_s<=G_d and b_s<=B_d=G_dc_d. If inactive_d or c_d=0, set history and fresh-origin bounds to zero: initial shapes are Open, and no remaining operation invents closed membership. Open/raw/index/session owners still require their separate accounting.

## Whole-slot installation history

The requested inequality is sound:

    J_s <= b_s(b_s+1)/2 + q_s b_s.

Count successful installation charges, not counter values after failure. A:563–573 counts the whole merged slot, charges before replacement, and skips unchanged trees. At each fixed position, closed membership only grows until Open becomes absorbing. Each position-specific pair is introduced at most once. For installations introducing members, cumulative numbers of distinct introduced members form a strictly increasing subsequence of 1..b_s; current mass is no greater than that cumulative number. Their total charge is at most the triangular sum. A changed installation introducing no new member must open a previously non-Open callable position, except the initial zero-mass installation. There are at most q_s such events, each charging at most b_s. Simultaneous opening/introduction belongs to the first class, avoiding double counting.

There are at most 2N_d slots, hence the fully source-derived conservative result:

    H_d = 2N_d [ B_d(B_d+1)/2 + G_d B_d ]
    h_d = min(M,H_d), M=1,048,576
    J_d <= h_d;  sum_d J_d <= M.

Use H_d=K_d=0 for inactive/no-origin d before computing large shape powers. Keeping per-slot bounds, where independently available, improves the uniform 2N_d bound but is not required. These formulas describe integers; checked/saturating implementation is not supplied. In particular, saturating B(B+1) before dividing by two can undercount. Divide an even factor first or compare against the cap with a proved rule.

## Current-definition copy contribution and failure prefixes

Completed definitions retain raw maps but release states. The EI21 historical-charge injection applies separately to each d: prior raw mass<=J_<d; current raw, installed states, and loop input clone are each <=J_d. Child-assignment input plus merged prefix add <=3J_d; Case/If clones plus join add <=2J_d; fanout/suffix/raw replacement add <=J_d. Final output merge adds output <=max(J_d,K_d) and joined prefix <=J_d+max(J_d,K_d). Therefore:

    m_raw_prefix <= J_<d + 4J_d + 2max(J_d,K_d).

This includes fresh construction before its first charge, denied membership/origin/path checks, and partial recursive joins. Successful charge thresholds are not applied retrospectively to fresh values. Candidate-entry records contribute at most this origin mass plus one temporarily empty joined-map entry. Construction identity projections remain a separate K_d-sized family; do not count their embedded IDs twice.

Preserve the shared ceiling. With h_<d=sum of earlier h_e, a source-only bound is:

    R_d = min(h_<d,M-h_d) + 4h_d + 2max(h_d,K_d).

For fixed current y, prior x<=min(h_<d,M-y). The resulting expression increases with y even where prior allowance decreases, so its maximum occurs at y=h_d. Use actual forward/reverse definition order, or all e!=d as a conservative prior sum. Inactive/no-origin d has no current origin-copy multiplier. The historical example (100,1,1) gives 106 by arithmetic, not a source execution.

Finalization consumes raw records: origin/arm mass partitions between pending raw entries and completed arms, and remains <=sum h_d capped by M. Retained ordinary declaration projections add at most that same membership bound before deduplication. Neither equation is a bound on all A ownership; other records and wrapper generations remain separate, as in EI21.

## Evidence boundary

Read the supplied finite-model code. It explores fixed per-leaf universes and monotone states, checks the triangular formula, and checks the per-definition arithmetic. It deliberately does not establish source shapes/universes. The arguments above supply those source relations; they are not machine-checked or executed. No claim is made that G/H admit the selected corpus, or that the old S-only estimator can recover Q/C without additional work.

No tests, builds, model execution, repository writes, new quotas/profiles, V4 cutover, or approval occurred. Optional inventory was not repeated after the inherited toolkit Git-ownership failure. Scope stops at A history and its candidate/origin copy contribution; B/C/D residuals belong to the sibling task.
