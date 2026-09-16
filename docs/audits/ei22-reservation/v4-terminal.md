# EI22 terminal V4 comparison and resident topology

Source-only conditional envelope, not execution, admission policy or a whole-invocation acceptance. D/P are the pinned rust preimages; CM is callable_materialization.rs; V4 is pcg/callable_topology.rs. U excludes borrowed inputs, counts rejecting prefixes and return. Deliberate conservative aggregate/index allowances do not redefine canonical readiness.

## 1. Terminal projection ownership

D:10827 creates its own I1Session. Native projection remains owned while V4 projection is constructed; both remain through equality, serialization and report mint. The topology, native and core bindings are borrows. Serialized native_bytes/v4_bytes/payload and session collision bytes are not additional typed authority populations. Consequently, with projection return bounds p_N,p_4 and helper bounds u_N,u_4,

`U_T <= 1+max(u_N, p_N+u_4, p_N+p_4+1)`, `r_T=1`.

The leading1 is this session, the final1 the correspondence record. Its identity is embedded. P/W/I caller residents must be added separately. A return-only r_T never replaces U_T.

Use D-local dimensions O owners, n native call occurrences, e_D/e_C direct/candidate edges, o open dependencies, t iterations, K shadow construction relations, s SCC records. A returned native projection has:

`p_N = 1+2O+2n+e_C+t+K+s`.

The1 conservatively counts its aggregate; definition-universe and SCC-member projections contribute O each. Each call contributes a call and conservative target-variant allowance; closed targets additionally own their candidate-owner arrays, totaling e_C. Iteration/construction/SCC records contribute t/K/s. Scalar paths, tags and embedded owner/protocol identities are not independently charged.

D:10077 builds occurrence and edge indexes before calls. A conservative prefix bound is

`u_N <= p_N+2n+e_D+2e_C+o+2`.

This deliberately counts each cloned occurrence identity plus its map entry (2n), direct/open lookup entries, and both candidate-map entries and borrowed candidate-list positions (2e_C). The occurrence Vec is consumed into the map; no full duplicate occurrence projection population survives. Candidate lists are removed/moved before their target arrays are constructed. Target arrays fit the potential p_N slots, even before duplicate/ordinal rejection. The extra2 covers detached owner/protocol identities while a pending record is assembled. Construction projection helper D:10000 borrows shadow/session-free inputs and moves its records into the returned collection. All sorts move records; no complete projection clone occurs.

For the V4 projection define, from the **actual projected topology**:

* n_4 = sum of structural path counts for call-site records, plus traversal invocation count;
* a_4 = sum over closed indirect call sites of path_count*candidate_count, plus traversal candidate count;
* t_4/K_4 = summed path counts for iteration/non-current construction sites;
* s_4/m_4 = SCC record/member counts; c_max = maximum closed ordinary call-site candidate count (zero if absent).

Then

`p_4=1+O+2n_4+a_4+t_4+K_4+s_4+m_4`,

`u_4<=p_4+2+c_max`.

D:10318 clones source_owner and constructs a target template once per call-site record; that template survives every structural-path call clone. Its target aggregate and c_max candidate-owner projections, plus source_owner, require the displayed extra. Traversal targets instead move directly into their call. SCC member arrays, construction records and definition-universe projections move through the final sorts. Pending construction fields fit a potential construction slot plus the two detached-identity allowance. Missing owner/protocol/path, duplicate target, ordinal, comparison-work and sorting failures occur within these potential populations. Do not infer a_4 from successful comparison equality: the projections coexist **before** that check.

## 2. Fresh-builder source substitutions

P:5331 successfully runs CM:404's default build_topology before the frozen interval. Thus T always sees that freshly rebuilt topology, never the retained original. Source dimensions may conservatively be supersets of the relevant sites rather than exact completed counters.

CM:899 reachable_nodes deduplicates nodes per owner. CM:974's structural collection enumerates all execution paths, bounded on successful construction by N<=65,536. A site may have many paths; count their sum, not unique graph nodes. Call-site, traversal, iteration and construction projected paths are corresponding subsets of that source occurrence population. In particular n_4,t_4,K_4<=N. The one traversal callback path is [0] (CM:validate_derived_indexes), and traversal keys are unique source occurrences.

CM:705 creates ordinary closed candidate lists only as singleton construction-helper lists. No later assignment enlarges those call-site lists. Therefore c_max<=1 and ordinary path-expanded candidate slots are at most the number of closed ordinary call paths. Traversal candidates arise from sets, are nonempty/unique valid definition IDs, and canonical_candidate_knowledge verifies their protocols and canonical definition identities (CM:2120–2185). Each list is <=O; total traversal arms are also <=262,144 after successful CM:2680's independent candidate-edge guard. Hence

`a_4 <= ordinary_closed_path_count + min(traversal_occurrences*O,262144)`.

CM:3868 builds SCCs over all definitions, and validation reconstructs their unique membership: m_4=O and s_4<=O. These established-before-T facts are valid for every T rejecting prefix. They cannot retroactively bound a failed **V4 constructor** prefix. Source subsets and shared counts remain coupled; no claim that every separate maximum can occur simultaneously.

## 3. Complete V4 resident-field census

For any already resident CallableTopology, let q count protocol requirements; d/p count canonical definition/protocol identity entries; k/c/i/v/w/s count construction, call, iteration, traversal-invocation, value-site and SCC records; h logical capture records; a all ordinary/traversal candidate slots; m SCC member slots; j entries in scc_by_definition, three by-site indexes and the structural by-node index; and z structural path elements. From V4:44–265,

`R(topology) <= 2+q+d+p+k+c+i+2v+w+s+h+a+m+j+z`.

The two aggregates are topology and structural-index wrapper; the extra v conservatively covers candidate-knowledge variants. Candidate DefId slots and SCC members are conservatively counted as independent owner projections, even though coordinate-only interpretations could count less. Capture paths are owning logical capture records; their internal numeric projections and capture-mode flags are scalar data. Canonical identity-map elements are independent projections. Canonical topology bytes/fingerprint, empty map capacity, scalar optional holes, and boxed paths' individual u16 values add no records. Lookup entries count once; keys/values within one entry are not a second population.

For the fresh topology, let P be source protocol-entry count; K0/C0/T0 unique construction/call/iteration sites; V0 traversals; W0 values; B structural by-node keys; Gamma logical captures; A_o/A_t ordinary/traversal candidate slots. CM:498–875 and SCC construction give the usable specialization

`R_new <= 2+2P+2O+2K0+2C0+2T0+2V0+W0+s_4+Gamma+A_o+A_t+O+B+N`.

Every source site population is <=N; captures come from the actual reachable Curry capture lists; A_o<=C0 and A_t<=min(V0*O,262144). Keeping these actual source categories is more informative than substituting global limits. This counts the complete resident topology, not just T's executable subset: protocol requirements, captures, values and reverse indexes remain real owners even though T never projects them.

## 4. Original versus rebuilt residency and stopping boundary

P:5330 takes original_topology out of the module. The original Option remains live while a new topology is installed at5333 and through the entire frozen block, including source/native construction, validation and authority preparation. At5533 assigning the original back drops the rebuilt topology. There is no third complete topology clone in this schedule. Therefore frozen-interval V4 residency is

`R_V4 = R_old + R_new`, with R_old=0 only when original_topology=None.

The generic field census above bounds a nonempty original using its **own** lengths. Do not apply fresh same-source bounds merely because its type is CallableTopology. mono_cat_phase:172/196 publish/restore supplied modules without validating this field; P does not compare original and rebuilt topologies. Test fixtures can explicitly attach an original topology. For a source-only bound eliminating original dimensions, the exact required ingress relationship is: original absent, or original established to satisfy the same source/path/candidate/index/capture population bounds. Selected normal-entry evidence must establish that relationship; a naming convention or source typestate alone does not.

The new builder's workspace occurs before source census/reservation authorization (P:5331 versus5375 onward). These formulas account for its **retained output** during the protected interval; they do not claim to authorize its earlier temporary workspace. No staged-authorization choice or constructor change is proposed. Complete enclosing reservation still needs the sibling source/I1/F/Fv/P interface and the checked preauthorization source-dimensional pass; terminal T and resident topology are no longer unnamed U_T/V4 terms. All16 limits remain unchanged; no corpus admissions are predicted from these formulas alone.
