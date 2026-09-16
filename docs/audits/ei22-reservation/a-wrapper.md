# EI22 A native/wrapper ownership envelope

Status: COMPLETE parameterized source argument for P-derived traversal/ordinary A construction and reverse validation. This is a conservative reservation envelope, not canonical readiness, an implemented estimator, or a claim of useful admission. Borrowed source, topology, shadow, stored replay, and caller-owned observer state are excluded and must be counted by their owners.

Use the exact A/I1/CM identities and source dimensions from history/BOUND.md. Let N=sum N_d, D=number of definitions, h_d and K_d the proved per-definition history/fresh-origin bounds, and j=min(M,sum h_d). Let c be the size of the union of origin catalogues for active definitions. Let I bound returned invocation count: traversal occurrences for traversal mode, indirect CatEval occurrences for ordinary mode; I<=N. Set t=0 for traversal, t=1 for ordinary. All formulas are separately instantiated for mode and forward/reverse order.

For each d retain the history report's shared-cap bound

    R_d = min(sum_prior h_e,M-h_d)+4h_d+2max(h_d,K_d).

Set L_d=(2N_d+5)G_d for active d, and zero otherwise. L explicitly overcounts every owned callable flow leaf as a record, including Open leaves and leaves already covered by candidate/origin accounting. This avoids making a zero-origin argument erase flow-shaped ownership. Product/Sum containers and NonCallable/scalar tags are not authority records.

## Usable formulas

Max over an empty set is zero. Define:

    r = 2 + I + (2+t)j
    Z = c + 2j + I + 1
    W_raw = 4N + D + 2
            + max_d(5N_d + h_d + 2R_d + K_d + L_d + 13)
    W_final = N + 4j + I + 12
    U_native = 1 + Z + max(W_raw,W_final,r)

The native return bound is r. The leading 1 is its own I1Session; Z bounds its retained collision-index entries as a deliberate overcount, without asserting that canonical census must count the collision byte table. Summing session/index maxima with each stage deliberately overcounts noncoincident owners.

For terminal V4 comparison use v=max(2j,j+5), returning unit. Therefore:

    U_wrapped = max(U_native,r+v);  r_wrapped=r
    U_reverse_validator = max(U_reverse_builder,r_reverse+2I)
    r_reverse_validator = 0

Choose the reverse native builder for native validation, reverse wrapped builder for V4 validation. A caller constructing and then validating while retaining the original uses max(U_builder,r+U_reverse_validator). Sequential traversal then ordinary construction uses max(U_T,r_T+U_O). These are actual call compositions, not additional recursive generations inside A. Further callers add their retained records once.

## Record and prefix accounting

P15.2:721–745 counts logical records and retained projections; embedded identities, collection containers, canonical bytes, scalar counters, and nonowning frames are not independent records. The envelope intentionally adds several explicit overcounts below. No multiplier measures bytes or allocator nodes.

**Return r.** A:614–660,682–712,1682–1690,2023–2031 returns one replay containing invocations, candidate arms and origins; ordinary invocations also own declaration projections. The root plus scalar-readiness structure is conservatively counted as two. Each invocation adds one, arms<=j and origins<=j. Ordinary declarations<=j before deduplication (A:1748–1785). Their embedded semantic, occurrence, candidate and origin identities are not additional deep record populations.

**Session/index Z.** A:2384,2700 creates one session, with I1:363–367's collision_index. During raw replay, all origin mints are exact construction-catalogue subjects: repeated processing reproduces identical canonical origin bytes, so at most c different origin entries can be inserted. I1:492–511 rejects unequal collision content and reuses equal entries. Finalization mints two identities per arm, one per invocation, then one replay root (A:1571–1633,1680–1681,1892–1951,2020–2022,2415–2417,2731–2733). This gives Z even on partial/failing finalization. This bound counts each collision-index entry once, not its retained bytes. Direct-origin production is test-only; the ordinary direct-declaration helper is unreachable from P-constructed candidate sets, but v conservatively allows it.

**Global raw terms 4N+D+2.** The occurrence map has <=N map entries and <=N retained occurrence-path elements (A:975–977; CM:1010–1026). Count both. Raw maps have at most N invocation values across their disjoint traversal/ordinary keys; count both each value and each lookup entry, another 2N. The ordered definition-ID vector has D elements (I1:594–599 moves/reverses it). Count the raw aggregate and scalar budget as two further records. These maxima remain even when origin history is zero.

**Current raw terms.** Node-by-path entries <=N_d; count state-map entries and occurrence-state values separately, <=2N_d. Pending entries <=1+2N_d+h_d. To prove this last bound: every successful positive-mass installation costs at least one J_d unit. A reachable zero-mass slot is entirely Open/NonCallable because closed sets are nonempty; its fixed shape is then terminal. Thus each slot has at most one successful zero-charge installation. There are <=2N_d slots. Only successful changes enqueue children/parents, plus the initial root (A:607–608,1037–1053,1453–1464). Popping/retrying cannot create another queue entry by itself. This also bounds failing prefixes before the next work guard. It yields 5N_d+h_d plus the queue's initial one.

At collection time, CM's active-node set, frames, copied frame paths and child-ID lists are <=4N_d together: the pre-existing successful structural tree has N_d occurrences and fewer than N_d child edges. They fit the same current 5N_d allowance, although these nonowning traversal structures need not all count canonically.

The 2R_d term counts origins plus candidate entries. The extra empty map destination during union is separately included below. K_d covers the copied stable-construction projection list (A:868–903). The constant 13 covers one initial queue entry, six simultaneous local path/projection values, one empty candidate destination or replacing raw invocation, and five detached construction/identity values; these are generous per-site overcounts, not hidden global overhead. Union and raw replacement occur separately. Cloned produced-owner arguments and freshly minted identities are covered before their enclosing origin is assembled.

L_d covers <=2N_d installed input/output shapes of at most G_d leaves each, plus five transient G_d-sized leaf populations. Child assignment requires loop input, incoming and joined prefix; Case/If additionally retains two child clones; final output merge holds input G_d, fresh output <=2G_d and joined prefix <=G_d. A fresh Open seed and its converted copy can coexist with loop input, at most 3G_d. All fit five; repeated assignments are sequential. Larger rejecting outputs and seed failure prefixes are included. This overcount is separate from origin mass and from uncounted Product/Sum storage.

**Finalization W_final.** Raw-to-final moves partition origin/arm owners (A:1519–1577,1845–1898,2396–2408,2712–2724). At most N invocation objects survive including unused traversal raw records in ordinary mode, plus <=3j arms/origins/declarations. Add <=j seen-origin/index projections and <=I copied invocation-identity projections during canonical ordering (A:1584–1591,2142–2149,2337–2344). Count these collections conservatively even where they contain only canonical bytes. The constant 12 covers budget/raw/result/readiness aggregates (four), seven detached semantic/candidate/occurrence/origin-set/invocation/root/declaration identities, and one just-forming result object. Their actual peaks need not coincide.

**Comparison/validation.** A:2082–2122 and 2264–2299 retain at most two j-sized candidate indexes. Ordinary declaration reconstruction follows the match scope (2312–2317), so its j-sized projection vector does not overlap those indexes. The +5 allowance covers the direct helper's session, two index entries, producer and declaration projections (1706–1721); it is conservative for constructed P data. Wrapper functions 2440–2465 and 2756–2785 retain native r across comparison and return it.

Reverse validators 2567–2669,2876–2999 call exactly one reverse native/wrapped builder, then retain that result through equality/canonical checks. They create no outer I1Session or report record. Before payload traversal of stored data, invocation/root equality must succeed, so its invocation dimension is the reconstructed I; mismatched stored candidates reject first. Two I-sized identity-projection lists safely cover the tail; serialized payload arrays add no records. Identity validation only hashes borrowed bytes into fixed scalar digest lanes (I1:41–56,120–134). The validator returns unit.

## Boundaries and verification

The source-derived Q/G/h computation remains unimplemented, with the exact timing/checked-arithmetic conditions in history/BOUND.md. Existing pre-A invariants justify these bounds for reached P-derived A, not for arbitrary standalone supplied shadow/topology/replay values. No zero-origin branch removes occurrence indexes, sessions, returned roots, or Open invocation objects. External observer bookkeeping/diagnostics are caller-owned or excluded by the stated units, not new A authority generations.

All A/I1/CM hashes still match before-source; D/P edits are unused. Source reads include complete wrapper/validator bodies and all their ownership-producing helpers. No model/Rust execution, source edits, new limits, acceptance, or V4 cutover. These formulas close A for composition; admission utility and the complete enclosing reservation remain parent obligations.
