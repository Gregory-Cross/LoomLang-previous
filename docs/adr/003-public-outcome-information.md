# ADR 003: Public outcome information and usable continuations

Registry identity: ADL-RESEARCH-004. Status: ResearchOnly; decision state: Open. No interface, recovery mechanism, ABI, semantic amendment or implementation selected. Scope: T05's prospective opaque module/recovery interface, with T07 explanatory work remaining free to proceed. Existing frozen lanes and accepted interface contracts remain unchanged.

## Question and constraints

Can an opaque caller know or do enough to fulfill the outcome and usage contract it is promised? Exact governing clauses and SHA-256 source pins are in [the registry](../architecture-decisions.toml): `target` TARGET-EFFECT-004, TARGET-EFFECT-005, TARGET-EFFECT-009, TARGET-CHECK-001, TARGET-CHECK-008, TARGET-REUSE-003, TARGET-PIPE-005, TARGET-PIPE-008 and TARGET-PIPE-009; `generic` G-04. The [module chapter](../spec/drafts/specification-suite/compiler/validating-module-interfaces.md) separates public mathematical truth, admitted projection, actual call premises and complete execution outcomes.

## Decisive counterexample and alternatives

A candidate interface hides two feasible paths. Before conditional transfer, failure leaves original linear R available and owed. After transfer and authorized discharge, failure leaves no R or replacement. Both return only F, with no other usable discriminator, state test, permission-bearing value or preserved continuation distinction. The public handler promises to settle any remaining obligation and return normally.

Always close/retry is invalid on the discharged path; always ignore/return is invalid on the still-owed path. Knowing statically that both are possible does not choose the required runtime action. This is an underspecified candidate, not an admitted construct or a theorem that every opaque interface fails.

| Unselected option | Obligation before admission | Tradeoff |
|---|---|---|
| Normalize both paths to one public ownership state | Establish normalization, its observations, failures and remaining obligations on each path | Simpler caller; callee may lack permission or ability to normalize |
| Return admitted outcome-associated state/permission | Define its usable public meaning, dependency closure, importer checks and actual use rules | Explicit recovery surface; no automatic Result/status design |
| Preserve hidden control or distinct continuations through a checked ABI | Establish consumer access and cross-boundary correspondence, including opaque/portable callers | Can keep data hidden; more demanding ABI/compilation contract |
| Reject this recovery promise | Diagnose precisely which capability cannot be supported | Simpler admitted interface with fewer guarantees |

Proof representation may be erased where justified. Computationally required discriminators, state or control cannot be erased merely because a proof described them. This proposed design criterion expresses what the retained outcome/usage obligations require of a future mechanism; it selects no runtime theorem object or implicit dictionary.

## Effect, confirmation and reconsideration

The decision blocks admission/implementation of this unresolved interface mechanism, not the meaning of existing usage rules. Confirmation must cover both feasible incoming states, completed cleanup boundary, usable caller information, exact source-to-public projection, hidden dependency closure, trust/precision, importer checks and version invalidation. Strong private evidence may support an applicable weaker public observation through a checked projection; weak status agreement cannot support a stronger continuation guarantee. No method can take public projection validity as its own premise.

Reconsider the chosen mechanism if a promised continuation needs a distinction its interface cannot transport, or a portable consumer cannot honor hidden continuation requirements. Changed assumptions require scoped reassessment; they do not revoke unaffected frozen authority.
