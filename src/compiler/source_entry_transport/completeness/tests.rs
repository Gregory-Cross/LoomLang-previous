//! Operation-specific refusal controls. No textual or native-A coverage claim.

use super::*;
use crate::pcg::arena::{MonoCatGraph, SourceAnchor};
use crate::pcg::module::MonoCatDefinition;
use crate::pcg::source_identity::{
    BoundRootDeclarationAuthorityV1, SourceCompilationIdentityContextV1,
    SourceExecutableDefinitionOriginV1, SourceRootDeclarationOriginV1,
    independently_validate_module_source_authority,
};

const RAW_BUILDER: &str = "c2-refusal-scalar-origin-v1";

#[derive(Default)]
struct Budget {
    reserve_limit: usize,
    accepted: [usize; 3],
    attempted: Vec<(TransportWork, usize)>,
    denied: Option<(TransportWork, usize, usize)>,
}

impl Budget {
    fn with_reserve(limit: usize) -> Self {
        Self {
            reserve_limit: limit,
            ..Self::default()
        }
    }

    fn observe(&mut self, work: TransportWork, amount: usize) -> Result<(), ()> {
        self.attempted.push((work, amount));
        let index = match work {
            TransportWork::Visit => 0,
            TransportWork::Operation => 1,
            TransportWork::Reserve => 2,
        };
        let next = self.accepted[index].checked_add(amount).ok_or(())?;
        if work == TransportWork::Reserve && next > self.reserve_limit {
            self.denied = Some((work, amount, self.accepted[index]));
            return Err(());
        }
        self.accepted[index] = next;
        Ok(())
    }
}

fn scalar_owner() -> (MonoCatModule, DefId, BoundId) {
    // Explicit raw association fixture; its seals independently validate.
    // The test isolates prepare's actual prefix, without compiler acquisition.
    let context = SourceCompilationIdentityContextV1::new(
        vec!["LoomRegression".into()],
        vec!["Main".into()],
        Vec::new(),
    )
    .unwrap();
    let source = SourceRootDeclarationOriginV1::named_root(
        &context,
        context.entry_unit().clone(),
        "owner".into(),
    )
    .unwrap();
    let origin = SourceExecutableDefinitionOriginV1::monomorphic(
        BoundRootDeclarationAuthorityV1::bind_with_generated_forms(&context, source, 0, 0, &[])
            .unwrap(),
    )
    .unwrap();
    let mut module = MonoCatModule::new(MonoCatGraph::new());
    let node = module
        .graph
        .add_node(MonoCatNode::CatUnit, SourceAnchor::Unknown);
    let owner = module.definitions.push(MonoCatDefinition {
        name: "owner".into(),
        kind: DefinitionKind::GlobalInitializer,
        user_parameter_count: 0,
        root: node,
        signature: None,
        provenance: SourceAnchor::Unknown,
    });
    let binder = BoundId::new(0);
    module.source_identity_context = Some(context);
    module.source_definition_origins[owner] = Some(origin);
    module.source_definition_authority_required.insert(owner);
    module.source_root_binders.insert(owner, binder);
    independently_validate_module_source_authority(&module)
        .expect("valid raw scalar source-origin prerequisite");
    (module, owner, binder)
}

fn prepare_with_budget(
    module: &MonoCatModule,
    budget: &mut Budget,
) -> (Result<Completeness, TransportError>, usize, usize) {
    let mut observer = |work, amount| budget.observe(work, amount);
    let mut meter = Meter {
        observer: &mut observer,
        visits: 0,
        records: 0,
    };
    let result = Completeness::prepare(module, &mut meter);
    (result, meter.visits, meter.records)
}

#[test]
fn c2_refusal_scalar_prefix_exact_and_one_short() {
    let (module, owner, binder) = scalar_owner();
    let origin = module.source_definition_origins[owner]
        .as_ref()
        .unwrap()
        .clone();
    let context = module.source_identity_context.clone();
    let owner_node = module.definitions[owner].root;
    let graph_extent = module.graph.nodes.len();
    let bound_bytes = origin.bound().authority().canonical_bytes().len();
    let payload = 17 + bound_bytes; // no lambda entries
    let canonical = 36 + payload; // generated-form census domain
    let g0_operations = 8 + 8 * canonical + 3 * payload + bound_bytes;
    // prepare + origin + census + required-origin + binder effects, and
    // lookups at source-root len 1 and empty reverse-root len 0.
    let prefix_operations = 5 * 16 + (1 + 1) + (0 + 1);
    let exact_reserve = 2 * 3 + 2 * 2;
    assert_eq!(exact_reserve, 10);

    let mut exact = Budget::with_reserve(exact_reserve);
    let (result, exact_work, exact_records) = prepare_with_budget(&module, &mut exact);
    let checked = result.unwrap();
    assert!(!checked.selected());
    assert_eq!(checked.bound_roots.get(&binder), Some(&owner));
    assert!(
        checked.roots.is_empty()
            && checked.lets.is_empty()
            && checked.lambdas.is_empty()
            && checked.layers.is_empty()
            && checked.constructors.is_empty()
            && checked.claims.is_empty()
            && checked.owners.is_empty()
    );
    assert_eq!(
        exact.accepted,
        [4, g0_operations + prefix_operations, exact_reserve]
    );
    assert_eq!(exact_work, 4 + g0_operations + prefix_operations);
    assert_eq!(exact_records, exact_reserve);
    assert_eq!(exact.denied, None);
    assert_eq!(
        exact
            .attempted
            .iter()
            .copied()
            .filter(|(work, _)| *work == TransportWork::Reserve)
            .collect::<Vec<_>>(),
        vec![(TransportWork::Reserve, 6), (TransportWork::Reserve, 4)]
    );

    let mut short = Budget::with_reserve(exact_reserve - 1);
    let (result, short_work, short_records) = prepare_with_budget(&module, &mut short);
    assert!(matches!(
        result,
        Err(TransportError::ObservationInterrupted)
    ));
    assert_eq!(short.denied, Some((TransportWork::Reserve, 4, 6)));
    assert_eq!(short.attempted.last(), Some(&(TransportWork::Reserve, 4)));
    assert_eq!(short.accepted, [3, g0_operations + prefix_operations, 6]);
    assert_eq!(short_work, 3 + g0_operations + prefix_operations);
    assert_eq!(short_records, 6);
    // The complete G0 work survives the denied entry materialization. The
    // owner and all raw source associations remain usable for the retry.
    assert_eq!(
        module.source_definition_origins[owner].as_ref(),
        Some(&origin)
    );
    assert_eq!(module.source_identity_context, context);
    assert_eq!(module.source_root_binders.len(), 1);
    assert_eq!(module.source_root_binders.get(&owner), Some(&binder));
    assert_eq!(module.definitions[owner].root, owner_node);
    assert_eq!(module.graph.nodes.len(), graph_extent);
    let mut retry = Budget::with_reserve(exact_reserve);
    let (result, retry_work, retry_records) = prepare_with_budget(&module, &mut retry);
    assert_eq!(result.unwrap().bound_roots.get(&binder), Some(&owner));
    assert_eq!(retry.accepted, exact.accepted);
    assert_eq!((retry_work, retry_records), (exact_work, exact_records));
    println!(
        "C2_REFUSAL_JSON {}",
        serde_json::json!({
            "case":"scalar-prefix", "mode":"raw", "builder":RAW_BUILDER,
            "textual_coverage":false, "owner":owner.index(), "binder":binder.index(),
            "derived_reserve":exact_reserve, "one_short_limit":9,
            "denied_amount":4, "reserve_spent_before_denial":6,
            "g0_operations":g0_operations, "owner_preserved":true,
            "exact":"Accepted", "one_short":"ObservationInterrupted", "retry":"Accepted"
        })
    );
}

fn initialized_lambda() -> LambdaSlot {
    LambdaSlot {
        parameters: 3,
        layer_offset: 11,
        seen: 2,
        realization: Some(SourceEntryRealizationV1::CurriedStages),
        source: Some(BoundId::new(19)),
    }
}

fn dense_with_budget(
    budget: &mut Budget,
    reserve_seed: usize,
) -> (Result<Vec<LambdaSlot>, TransportError>, usize, usize) {
    let mut observer = |work, amount| budget.observe(work, amount);
    let mut meter = Meter {
        observer: &mut observer,
        visits: 0,
        records: 0,
    };
    meter.charge(TransportWork::Operation, 7).unwrap();
    if reserve_seed != 0 {
        meter.charge(TransportWork::Reserve, reserve_seed).unwrap();
    }
    let result = dense(2, 5, initialized_lambda(), &mut meter);
    (result, meter.visits, meter.records)
}

#[test]
fn c2_refusal_dense_exact_and_one_short_precharge() {
    let elements = 2;
    let fields = 5;
    let extent = elements * fields;
    let reservation = 2 * (extent + 3);
    assert_eq!(reservation, 26);
    let mut exact = Budget::with_reserve(reservation);
    let (result, work, records) = dense_with_budget(&mut exact, 0);
    let slots = result.unwrap();
    assert_eq!(slots.len(), elements);
    for slot in &slots {
        assert_eq!(slot.parameters, 3);
        assert_eq!(slot.layer_offset, 11);
        assert_eq!(slot.seen, 2);
        assert_eq!(
            slot.realization,
            Some(SourceEntryRealizationV1::CurriedStages)
        );
        assert_eq!(slot.source, Some(BoundId::new(19)));
    }
    assert_eq!(exact.accepted, [0, 7 + 16 + extent, reservation]);
    assert_eq!((work, records), (7 + 16 + extent, reservation));
    assert_eq!(
        exact.attempted,
        vec![
            (TransportWork::Operation, 7),
            (TransportWork::Operation, 16),
            (TransportWork::Reserve, reservation),
            (TransportWork::Operation, extent)
        ]
    );

    let mut short = Budget::with_reserve(reservation - 1);
    let (result, work, records) = dense_with_budget(&mut short, 0);
    assert!(matches!(
        result,
        Err(TransportError::ObservationInterrupted)
    ));
    assert_eq!(short.denied, Some((TransportWork::Reserve, reservation, 0)));
    assert_eq!(short.accepted, [0, 7 + 16, 0]);
    assert_eq!((work, records), (7 + 16, 0));
    // There is no extent initialization event after refusal. In the bound
    // helper source this rejected store precedes try_reserve_exact/resize.
    assert_eq!(
        short.attempted,
        vec![
            (TransportWork::Operation, 7),
            (TransportWork::Operation, 16),
            (TransportWork::Reserve, reservation)
        ]
    );
    println!(
        "C2_REFUSAL_JSON {}",
        serde_json::json!({
            "case":"dense-lambda", "elements":elements, "fields":fields,
            "derived_reserve":reservation, "initial_operation_spend":7,
            "exact":"Initialized", "one_short":"ObservationInterrupted",
            "extent_initialization_after_refusal":false
        })
    );
}

#[test]
fn c2_refusal_dense_internal_limit_is_not_observer_interruption() {
    let reservation = 2 * (2 * 5 + 3);
    let internal_limit = 1_048_576;
    let reserve_seed = internal_limit - (reservation - 1);
    let mut budget = Budget::with_reserve(usize::MAX);
    let (result, work, records) = dense_with_budget(&mut budget, reserve_seed);
    assert!(matches!(
        result,
        Err(TransportError::QuotaExceeded(TransportQuota::Reserve))
    ));
    assert_eq!(budget.denied, None);
    assert_eq!(budget.accepted, [0, 7 + 16, reserve_seed]);
    assert_eq!((work, records), (7 + 16, reserve_seed));
    // Meter refuses internally before calling the observer for this store.
    assert_eq!(
        budget.attempted,
        vec![
            (TransportWork::Operation, 7),
            (TransportWork::Reserve, reserve_seed),
            (TransportWork::Operation, 16)
        ]
    );
    println!(
        "C2_REFUSAL_JSON {}",
        serde_json::json!({
            "case":"dense-internal-limit", "derived_reserve":reservation,
            "reserve_seed":reserve_seed, "observer_denied":false, "result":"Limit"
        })
    );
}
