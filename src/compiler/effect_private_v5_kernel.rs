//! A bounded bridge to the existing EA-1 kernel, not a second semantics table.
//! Costs describe requested logical payload/work, not allocator metadata or CPU
//! time. They apply ONLY to fresh census construction and executable local facts,
//! never arbitrary imported operational expressions.
use super::*;
use std::mem::size_of;

/// General EA expression encoding. The consumer reserves its actual composed
/// expression and encoder workspace; the small local-fact lease is inapplicable.
pub(crate) fn encode_resolved(
    summary: &OperationalSummary,
    bytes: &mut Vec<u8>,
    limits: OperationalEncodingLimits,
) -> Result<(), EffectPreparationError> {
    encode_summary(summary, bytes, limits)
}

const PRIMITIVES: usize = 27;
const RULES: usize = 26;
const LOCAL_BYTES: usize = 38;
const REGISTRY_CAPACITY: usize =
    18 + PRIMITIVE_REGISTRY_DOMAIN.len() + PRIMITIVES * (9 + LOCAL_BYTES);
const NODE_CAPACITY: usize = 18 + NODE_PROFILE_DOMAIN.len() + RULES * 5;
// Both schema constructors' initial allocation plus their single extension and
// conversion-to-box overlap are covered by four complete final payloads.
const SCHEMA_CAPACITY: usize = SUMMARY_SCHEMA_DOMAIN.len()
    + CLAIM_ORIGIN_SCHEMA_DOMAIN.len()
    + 20
    + SUMMARY_SCHEMA_PAYLOAD.len()
    + CLAIM_ORIGIN_SCHEMA_PAYLOAD.len();

#[derive(Clone, Copy, Debug)]
pub(crate) struct Cost {
    pub work: [u64; 7],
    pub live: u64,
}

/// A current local fact has <=7 expression nodes, depth <=3, <=2 failure cases,
/// and four boxed resource slots. Sixteen slots cover owned facts, collection /
/// boxing overlap, and the encoder's explicitly reserved four stack frames.
/// READ covers the finite shallow slot census plus encoded-buffer copying;
/// 128 WRITE units cover <=38 encoded bytes and final-buffer copying;
/// 32 visits cover construction, seven nodes, scalar fields and destruction.
pub(crate) fn local_cost() -> Cost {
    let slot = size_of::<ResourceObservationExpr>()
        .max(size_of::<OrderedFailureExpr>())
        .max(size_of::<SemanticEffectExpr>())
        .max(size_of::<(usize, usize)>());
    let live = (16 * slot + 2 * LOCAL_BYTES) as u64;
    Cost {
        work: [live, 128, 0, 32, 0, 0, 32],
        live,
    }
}

/// The 27/26 fixed tables are scanned without BTreeSet allocation. Each table
/// uses at most n*n duplicate/completeness comparisons. Canonical buffers are
/// pre-sized to 1330/185; actual identities are 597/185 bytes. The four-buffer
/// reservation covers construction, shrink-to-box overlap and both schemas.
/// Fingerprinting consumes each canonical byte in four fixed lanes.
pub(crate) fn construction_cost() -> Cost {
    let local = local_cost();
    let bytes = (REGISTRY_CAPACITY + NODE_CAPACITY + SCHEMA_CAPACITY) as u64;
    let comparisons = (PRIMITIVES * PRIMITIVES + RULES * RULES) as u64;
    Cost {
        work: [
            8 * bytes + PRIMITIVES as u64 * local.work[0],
            4 * bytes + PRIMITIVES as u64 * local.work[1],
            comparisons
                * 2
                * size_of::<LocalNodeSemanticsRule>().max(size_of::<PrimitiveId>()) as u64,
            (PRIMITIVES + RULES) as u64 + PRIMITIVES as u64 * local.work[3],
            comparisons,
            0,
            PRIMITIVES as u64 * local.work[6] + 16,
        ],
        live: 4 * bytes + local.live,
    }
}
pub(crate) fn checking_cost() -> Cost {
    let mut cost = construction_cost();
    cost.work[2] += 2 * (REGISTRY_CAPACITY + NODE_CAPACITY + SCHEMA_CAPACITY) as u64;
    cost
}

#[derive(Debug)]
pub(crate) struct Kernel {
    ea1: SealedEa1LocalOperationalSemanticsAuthority,
    summary: OperationalSummarySchemaIdentity,
    origin: OperationalBoundClaimOriginSchemaIdentity,
}
impl Kernel {
    pub fn reconstruct() -> Result<Self, EffectPreparationError> {
        if PrimitiveId::ALL.len() != PRIMITIVES || LocalNodeSemanticsRule::ALL.len() != RULES {
            return Err(EffectPreparationError::ExecutableRuleIdentityDrift);
        }
        Ok(Self {
            ea1: SealedEa1LocalOperationalSemanticsAuthority::reconstruct()?,
            summary: OperationalSummarySchemaIdentity::current(),
            origin: OperationalBoundClaimOriginSchemaIdentity::current(),
        })
    }
    pub fn check(&self) -> Result<(), EffectPreparationError> {
        let fresh = Self::reconstruct()?;
        // Compare complete encodings, not just cached fingerprint hints.
        for (actual, expected) in self.identities().into_iter().zip(fresh.identities()) {
            if actual != expected {
                return Err(EffectPreparationError::ExecutableRuleIdentityDrift);
            }
        }
        Ok(())
    }
    pub fn identities(&self) -> [&[u8]; 4] {
        [
            &self.ea1.primitive_registry.canonical_bytes,
            &self.ea1.node_profile.canonical_bytes,
            &self.summary.canonical_bytes,
            &self.origin.canonical_bytes,
        ]
    }
    pub fn local(
        &self,
        node: &MonoCatNode,
    ) -> Result<LocalOperationalFacts, EffectPreparationError> {
        self.ea1
            .derive_local_facts(node)
            .map_err(|_| EffectPreparationError::ExecutableRuleIdentityDrift)
    }
    pub fn encode_local(
        &self,
        facts: &LocalOperationalFacts,
    ) -> Result<Vec<u8>, EffectPreparationError> {
        let mut bytes = Vec::with_capacity(LOCAL_BYTES);
        encode_local_facts(
            facts,
            &mut bytes,
            OperationalEncodingLimits {
                max_expression_depth: 3,
                max_expression_nodes: 7,
                max_canonical_bytes: LOCAL_BYTES,
            },
        )?;
        Ok(bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn i3b_ea2_kernel_census_bytes_and_finite_fact_encoding_ceiling() {
        let kernel = Kernel::reconstruct().unwrap();
        kernel.check().unwrap();
        let identities = kernel.identities();
        assert_eq!(identities[0].len(), 597);
        assert_eq!(identities[1].len(), 185);
        assert_eq!(identities[2].len() + identities[3].len(), SCHEMA_CAPACITY);
        let mut total = 0;
        let mut maximum = 0;
        for &primitive in PrimitiveId::ALL {
            let facts = kernel
                .local(&MonoCatNode::CatPrimitive {
                    primitive,
                    arity: primitive.semantic_arity(),
                })
                .unwrap();
            let encoded = kernel.encode_local(&facts).unwrap();
            assert!(encoded.len() <= LOCAL_BYTES);
            maximum = maximum.max(encoded.len());
            total += encoded.len();
        }
        assert_eq!(total, 293);
        assert_eq!(maximum, 38);
        assert_eq!(REGISTRY_CAPACITY, 1330);
        assert_eq!(NODE_CAPACITY, 185);
    }
}
