//! Builder-side formation (CONTRACT section 4, steps 1 to 4).
//!
//! A template is checked for index scope, term typing, equal equation sorts and full use of every
//! template universe parameter, formal sort, formal operation and quantified variable. A structure is
//! formed from typed input. Each occurrence's template is read back from the pool, decoded and
//! checked; each binding vector's length is checked before any binding is used; each formal sort's
//! instantiated universe must equal the bound slot's universe; and each law's formal operation
//! signature, mapped through the law's sort binding, must equal the bound operation's signature mapped
//! through its own. Then the checked content is encoded and keyed, and the occurrence keys and the
//! law-sort cache are derived from the structure-content key. No declaration key enters an occurrence
//! key.
//!
//! A structure's declared universe context need not be minimal: an unused structure universe
//! parameter is kept as exact content (only template contexts must be fully used).
//!
//! Every workspace write is priced as output before it happens: usage-flag initialization and marks,
//! pushes of decoded templates, law sorts and index digests, and binding conversion.

use std::mem::size_of;

use super::meter::{Account, CounterId, Debit, Event};
use super::pool::ContentPool;
use super::storage;
use super::syntax::{
    Charged, Declaration, LawTemplate, OperationTemplate, Signature, SortTemplate, Structure,
    Template, Term, Universe, decode_template,
};
use super::wire::{self, DIGEST_BYTES, Domain, Key};
use super::{Binding, CompositionError, OccurrenceKind, Reference, SlotRef, TagField};

/// Usage flags, one byte each, in one exact priced region. Reservation and initialization are
/// separate events: the region is priced first, then its zero-fill (W n, O n) before it happens.
struct Marks {
    flags: Vec<u8>,
    size: u64,
}

impl Marks {
    fn reserve(account: &mut Account, event: Event, size: u64) -> Result<Marks, CompositionError> {
        account.reserve(event, size)?;
        let mut flags = Vec::new();
        if !storage::reserve_exact(&mut flags, size as usize) {
            account.release(size);
            return Err(CompositionError::AllocationFailed { bytes: size });
        }
        Ok(Marks { flags, size })
    }

    fn initialize(&mut self, account: &mut Account, event: Event) -> Result<(), CompositionError> {
        account.charge(
            event,
            Debit {
                work: self.size,
                output: self.size,
                ..Debit::NONE
            },
        )?;
        self.flags.resize(self.size as usize, 0);
        Ok(())
    }

    fn release(self, account: &mut Account) {
        account.release(self.size);
    }
}

fn first_unused(
    account: &mut Account,
    flags: &[u8],
    reference: Reference,
) -> Result<(), CompositionError> {
    account.charge(Event::TemplateUnusedScan, Debit::work(flags.len() as u64))?;
    match flags.iter().position(|flag| *flag == 0) {
        Some(index) => Err(CompositionError::UnusedFormal {
            reference,
            index: index as u64,
        }),
        None => Ok(()),
    }
}

/// Usage flags for template universe parameters. If more parameters are declared than `Param` nodes
/// occur, some index at most the node count is unused, so `min(p, nodes + 1)` flags find the first one.
fn parameter_flags(parameters: u32, nodes: u64) -> u64 {
    u64::from(parameters).min(nodes.saturating_add(1))
}

fn count_parameters(
    account: &mut Account,
    universe: &Universe,
    depth: u64,
) -> Result<u64, CompositionError> {
    account.charge_shaped(
        Event::TemplateParameterCount,
        Debit::work(1),
        &[(CounterId::Depth, depth)],
    )?;
    Ok(match universe {
        Universe::Zero => 0,
        Universe::Param(_) => 1,
        Universe::Succ(inner) => count_parameters(account, inner, depth + 1)?,
        Universe::Max(left, right) | Universe::IMax(left, right) => {
            count_parameters(account, left, depth + 1)?
                + count_parameters(account, right, depth + 1)?
        }
    })
}

/// One universe node: W 1, plus O 1 when it writes a usage flag. `event` is `TemplateUniverseNode`
/// for template contexts and `FormationActualNode` for occurrence actuals (which mark nothing).
fn check_universe(
    account: &mut Account,
    event: Event,
    universe: &Universe,
    bound: u32,
    at: Option<SlotRef>,
    used: &mut [u8],
    depth: u64,
) -> Result<(), CompositionError> {
    let marks = match universe {
        Universe::Param(index) => u64::from((*index as usize) < used.len()),
        _ => 0,
    };
    account.charge_shaped(
        event,
        Debit {
            work: 1,
            output: marks,
            ..Debit::NONE
        },
        &[(CounterId::Depth, depth)],
    )?;
    match universe {
        Universe::Zero => Ok(()),
        Universe::Succ(inner) => check_universe(account, event, inner, bound, at, used, depth + 1),
        Universe::Param(index) => {
            if *index >= bound {
                return Err(CompositionError::OutOfScope {
                    at,
                    reference: Reference::UniverseParameter,
                    index: u64::from(*index),
                    bound: u64::from(bound),
                });
            }
            if let Some(flag) = used.get_mut(*index as usize) {
                *flag = 1;
            }
            Ok(())
        }
        Universe::Max(left, right) | Universe::IMax(left, right) => {
            check_universe(account, event, left, bound, at, used, depth + 1)?;
            check_universe(account, event, right, bound, at, used, depth + 1)
        }
    }
}

/// One signature: W and O one per argument and result (each marks its formal sort).
fn check_signature(
    account: &mut Account,
    signature: &Signature,
    sorts: usize,
    used: &mut [u8],
) -> Result<(), CompositionError> {
    let entries = 1 + signature.arguments.len() as u64;
    account.charge(
        Event::TemplateSignature,
        Debit {
            work: entries,
            output: entries,
            ..Debit::NONE
        },
    )?;
    for &sort in signature
        .arguments
        .iter()
        .chain(std::iter::once(&signature.result))
    {
        if sort as usize >= sorts {
            return Err(CompositionError::OutOfScope {
                at: None,
                reference: Reference::FormalSort,
                index: u64::from(sort),
                bound: sorts as u64,
            });
        }
        used[sort as usize] = 1;
    }
    Ok(())
}

struct TermContext<'a> {
    operations: &'a [Signature],
    variables: &'a [u32],
}

/// Derives a term's sort: exact arity, every argument of its declared sort, result from the signature.
/// Each node is W 1 and O 1 (it marks its variable or operation).
fn type_term(
    account: &mut Account,
    context: &TermContext<'_>,
    term: &Term,
    used_operations: &mut [u8],
    used_variables: &mut [u8],
    depth: u64,
    count: &mut u64,
) -> Result<u32, CompositionError> {
    *count += 1;
    account.charge_shaped(
        Event::TemplateTermNode,
        Debit {
            work: 1,
            output: 1,
            ..Debit::NONE
        },
        &[(CounterId::Depth, depth), (CounterId::TermNodes, *count)],
    )?;
    match term {
        Term::Var(index) => {
            let sort = context.variables.get(*index as usize).copied().ok_or(
                CompositionError::OutOfScope {
                    at: None,
                    reference: Reference::Variable,
                    index: u64::from(*index),
                    bound: context.variables.len() as u64,
                },
            )?;
            used_variables[*index as usize] = 1;
            Ok(sort)
        }
        Term::App(operation, arguments) => {
            let signature = context.operations.get(*operation as usize).ok_or(
                CompositionError::OutOfScope {
                    at: None,
                    reference: Reference::FormalOperation,
                    index: u64::from(*operation),
                    bound: context.operations.len() as u64,
                },
            )?;
            used_operations[*operation as usize] = 1;
            if arguments.len() != signature.arguments.len() {
                return Err(CompositionError::ArityMismatch {
                    operation: *operation,
                    expected: signature.arguments.len() as u64,
                    found: arguments.len() as u64,
                });
            }
            for (argument, expected) in arguments.iter().zip(&signature.arguments) {
                let found = type_term(
                    account,
                    context,
                    argument,
                    used_operations,
                    used_variables,
                    depth + 1,
                    count,
                )?;
                if found != *expected {
                    return Err(CompositionError::SortMismatch {
                        expected: *expected,
                        found,
                    });
                }
            }
            Ok(signature.result)
        }
    }
}

/// Checks one template: index scope, term typing, equal equation sorts, and full use of every
/// universe parameter, formal sort, formal operation and quantified variable. Returns a law's
/// equation sort (a formal-sort index) and `None` for sort and operation templates.
pub fn validate_template(
    template: &Template,
    account: &mut Account,
) -> Result<Option<u32>, CompositionError> {
    let (parameters, universes, sorts, operations, variables) = match template {
        Template::Sort(t) => (
            t.universe_parameters,
            std::slice::from_ref(&t.universe),
            0,
            0,
            0,
        ),
        Template::Operation(t) => (
            t.universe_parameters,
            t.sorts.as_slice(),
            t.sorts.len(),
            0,
            0,
        ),
        Template::Law(t) => (
            t.universe_parameters,
            t.sorts.as_slice(),
            t.sorts.len(),
            t.operations.len(),
            t.variables.len(),
        ),
    };
    let mut nodes = 0_u64;
    for universe in universes {
        nodes = nodes.saturating_add(count_parameters(account, universe, 1)?);
    }
    let parameter_count = parameter_flags(parameters, nodes);
    let size = parameter_count
        .saturating_add(sorts as u64)
        .saturating_add(operations as u64)
        .saturating_add(variables as u64);
    let mut marks = Marks::reserve(account, Event::TemplateFlagsReserve, size)?;
    let result = marks
        .initialize(account, Event::TemplateFlagsInit)
        .and_then(|()| {
            check_template(
                template,
                account,
                &mut marks.flags,
                parameter_count as usize,
            )
        });
    marks.release(account);
    result
}

fn check_template(
    template: &Template,
    account: &mut Account,
    flags: &mut [u8],
    parameter_count: usize,
) -> Result<Option<u32>, CompositionError> {
    let (used_parameters, rest) = flags.split_at_mut(parameter_count);
    match template {
        Template::Sort(t) => {
            check_universe(
                account,
                Event::TemplateUniverseNode,
                &t.universe,
                t.universe_parameters,
                None,
                used_parameters,
                1,
            )?;
            first_unused(account, used_parameters, Reference::UniverseParameter)?;
            Ok(None)
        }
        Template::Operation(t) => {
            let used_sorts = rest;
            for universe in &t.sorts {
                check_universe(
                    account,
                    Event::TemplateUniverseNode,
                    universe,
                    t.universe_parameters,
                    None,
                    used_parameters,
                    1,
                )?;
            }
            check_signature(account, &t.signature, t.sorts.len(), used_sorts)?;
            first_unused(account, used_parameters, Reference::UniverseParameter)?;
            first_unused(account, used_sorts, Reference::FormalSort)?;
            Ok(None)
        }
        Template::Law(t) => {
            let (used_sorts, rest) = rest.split_at_mut(t.sorts.len());
            let (used_operations, used_variables) = rest.split_at_mut(t.operations.len());
            for universe in &t.sorts {
                check_universe(
                    account,
                    Event::TemplateUniverseNode,
                    universe,
                    t.universe_parameters,
                    None,
                    used_parameters,
                    1,
                )?;
            }
            for signature in &t.operations {
                check_signature(account, signature, t.sorts.len(), used_sorts)?;
            }
            let variables = t.variables.len() as u64;
            account.charge(
                Event::TemplateVariables,
                Debit {
                    work: variables,
                    output: variables,
                    ..Debit::NONE
                },
            )?;
            for &sort in &t.variables {
                if sort as usize >= t.sorts.len() {
                    return Err(CompositionError::OutOfScope {
                        at: None,
                        reference: Reference::FormalSort,
                        index: u64::from(sort),
                        bound: t.sorts.len() as u64,
                    });
                }
                used_sorts[sort as usize] = 1;
            }
            let context = TermContext {
                operations: &t.operations,
                variables: &t.variables,
            };
            let left = type_term(
                account,
                &context,
                &t.left,
                used_operations,
                used_variables,
                1,
                &mut 0,
            )?;
            let right = type_term(
                account,
                &context,
                &t.right,
                used_operations,
                used_variables,
                1,
                &mut 0,
            )?;
            if left != right {
                return Err(CompositionError::EquationSortMismatch { left, right });
            }
            first_unused(account, used_parameters, Reference::UniverseParameter)?;
            first_unused(account, used_sorts, Reference::FormalSort)?;
            first_unused(account, used_operations, Reference::FormalOperation)?;
            first_unused(account, used_variables, Reference::Variable)?;
            Ok(Some(left))
        }
    }
}

/// Checks and pools one template; returns its content key.
pub fn intern_template(
    pool: &mut ContentPool,
    template: &Template,
    account: &mut Account,
) -> Result<Key, CompositionError> {
    validate_template(template, account)?;
    let encoded = wire::encode_object(account, template.domain(), template)?;
    pool.insert(encoded, account)
}

/// A formed structure: its content key, populations, occurrence keys (sorts, then operations, then
/// laws, in slot order) and the law-sort cache (each law's equation sort as a structure sort slot).
/// The keys and cache are derived builder workspace; `reconstruct` rederives and compares them.
#[derive(Debug, PartialEq, Eq)]
pub struct FormedStructure {
    pub(crate) key: Key,
    pub(crate) populations: [u64; 3],
    pub(crate) occurrence_keys: Vec<[u8; DIGEST_BYTES]>,
    pub(crate) law_sorts: Vec<u32>,
    pub(crate) footprint: u64,
}

impl FormedStructure {
    pub fn key(&self) -> Key {
        self.key
    }

    pub fn populations(&self) -> [u64; 3] {
        self.populations
    }

    pub fn occurrence_keys(&self) -> &[[u8; DIGEST_BYTES]] {
        &self.occurrence_keys
    }

    pub fn law_sorts(&self) -> &[u32] {
        &self.law_sorts
    }

    /// One occurrence key, after checking `slot` against the completed population.
    pub fn occurrence(&self, kind: OccurrenceKind, slot: u32) -> Result<Key, CompositionError> {
        let (index, reference) = match kind {
            OccurrenceKind::Sort => (0, Reference::SortSlot),
            OccurrenceKind::Operation => (1, Reference::OperationSlot),
            OccurrenceKind::Law => (2, Reference::LawSlot),
        };
        let population = self.populations[index];
        if u64::from(slot) >= population {
            return Err(CompositionError::OutOfScope {
                at: None,
                reference,
                index: u64::from(slot),
                bound: population,
            });
        }
        let offset = self.populations[..index].iter().sum::<u64>() + u64::from(slot);
        let digest = self.occurrence_keys.get(offset as usize).ok_or(
            CompositionError::ReconstructionMismatch {
                what: super::Mismatch::Population,
                index: offset,
            },
        )?;
        Ok(Key {
            domain: Domain::Occurrence,
            digest: *digest,
        })
    }

    pub fn release(self, account: &mut Account) {
        account.release(self.footprint);
    }
}

/// Formation workspace: decoded sort and operation templates, and the vectors that become the formed
/// structure's derived index. Everything here is priced; all of it is released on any exit.
#[derive(Default)]
struct Workspace {
    sorts: Vec<Charged<Template>>,
    operations: Vec<Charged<Template>>,
    law_sorts: Vec<u32>,
    keys: Vec<[u8; DIGEST_BYTES]>,
    reserved: u64,
    owned: u64,
}

/// Reserves a vector of `count` elements, priced from the element layout (W 2, A 2n, L n).
fn priced_vector<T>(
    account: &mut Account,
    event: Event,
    count: usize,
) -> Result<(Vec<T>, u64), CompositionError> {
    let bytes = (count as u64).saturating_mul(size_of::<T>() as u64);
    account.reserve(event, bytes)?;
    let mut items = Vec::new();
    if !storage::reserve_exact(&mut items, count) {
        account.release(bytes);
        return Err(CompositionError::AllocationFailed { bytes });
    }
    Ok((items, bytes))
}

/// Prices one element written into a reserved vector (W 1, O `size_of::<T>()`), then writes it.
fn priced_push<T>(
    account: &mut Account,
    event: Event,
    items: &mut Vec<T>,
    item: T,
) -> Result<(), CompositionError> {
    account.charge(
        event,
        Debit {
            work: 1,
            output: size_of::<T>() as u64,
            ..Debit::NONE
        },
    )?;
    items.push(item);
    Ok(())
}

impl Workspace {
    fn release(self, account: &mut Account) {
        for template in self.sorts {
            template.release(account);
        }
        for template in self.operations {
            template.release(account);
        }
        account.release(self.reserved);
        account.release(self.owned);
    }
}

fn fetch(
    pool: &ContentPool,
    key: Key,
    expected: Domain,
    account: &mut Account,
) -> Result<Charged<Template>, CompositionError> {
    if key.domain != expected {
        return Err(CompositionError::InvalidTag {
            field: TagField::ReferenceDomain,
            value: u64::from(key.domain.code()),
        });
    }
    let bytes = pool.get(key, account)?;
    decode_template(bytes, account)
}

/// Pushes a decoded template into the workspace; on a refused push the template is released.
fn keep(
    account: &mut Account,
    items: &mut Vec<Charged<Template>>,
    template: Charged<Template>,
) -> Result<(), CompositionError> {
    let write = Debit {
        work: 1,
        output: size_of::<Charged<Template>>() as u64,
        ..Debit::NONE
    };
    if let Err(refusal) = account.charge(Event::FormationPush, write) {
        template.release(account);
        return Err(refusal.into());
    }
    items.push(template);
    Ok(())
}

fn as_sort(template: &Template) -> Result<&SortTemplate, CompositionError> {
    match template {
        Template::Sort(t) => Ok(t),
        other => Err(CompositionError::UnexpectedDomain {
            found: other.domain(),
        }),
    }
}

fn as_operation(template: &Template) -> Result<&OperationTemplate, CompositionError> {
    match template {
        Template::Operation(t) => Ok(t),
        other => Err(CompositionError::UnexpectedDomain {
            found: other.domain(),
        }),
    }
}

fn as_law(template: &Template) -> Result<&LawTemplate, CompositionError> {
    match template {
        Template::Law(t) => Ok(t),
        other => Err(CompositionError::UnexpectedDomain {
            found: other.domain(),
        }),
    }
}

fn check_count(
    account: &mut Account,
    at: SlotRef,
    binding: Binding,
    expected: u64,
    found: usize,
) -> Result<(), CompositionError> {
    account.charge(Event::FormationBindingCount, Debit::work(1))?;
    if expected == found as u64 {
        Ok(())
    } else {
        Err(CompositionError::BindingCountMismatch {
            at,
            binding,
            expected,
            found: found as u64,
        })
    }
}

fn check_slots(
    account: &mut Account,
    at: SlotRef,
    reference: Reference,
    slots: &[u32],
    bound: usize,
) -> Result<(), CompositionError> {
    account.charge(Event::FormationSlotRange, Debit::work(slots.len() as u64))?;
    for &slot in slots {
        if slot as usize >= bound {
            return Err(CompositionError::OutOfScope {
                at: Some(at),
                reference,
                index: u64::from(slot),
                bound: bound as u64,
            });
        }
    }
    Ok(())
}

fn check_actuals(
    account: &mut Account,
    at: SlotRef,
    actuals: &[Universe],
    scope: u32,
) -> Result<(), CompositionError> {
    for actual in actuals {
        check_universe(
            account,
            Event::FormationActualNode,
            actual,
            scope,
            Some(at),
            &mut [],
            1,
        )?;
    }
    Ok(())
}

/// Exact equality of two universes after substituting each side's template parameters by its
/// actuals (which are closed in the structure's scope). Node by node; nothing is normalized.
fn same_universe(
    account: &mut Account,
    left: &Universe,
    left_actuals: Option<&[Universe]>,
    right: &Universe,
    right_actuals: Option<&[Universe]>,
) -> Result<bool, CompositionError> {
    if let (Universe::Param(index), Some(actuals)) = (left, left_actuals) {
        let actual = resolve(actuals, *index)?;
        return same_universe(account, actual, None, right, right_actuals);
    }
    if let (Universe::Param(index), Some(actuals)) = (right, right_actuals) {
        let actual = resolve(actuals, *index)?;
        return same_universe(account, left, left_actuals, actual, None);
    }
    account.charge(Event::FormationUniverseCompare, Debit::work(1))?;
    Ok(match (left, right) {
        (Universe::Zero, Universe::Zero) => true,
        (Universe::Succ(l), Universe::Succ(r)) => {
            same_universe(account, l, left_actuals, r, right_actuals)?
        }
        (Universe::Param(l), Universe::Param(r)) => l == r,
        (Universe::Max(l1, l2), Universe::Max(r1, r2))
        | (Universe::IMax(l1, l2), Universe::IMax(r1, r2)) => {
            same_universe(account, l1, left_actuals, r1, right_actuals)?
                && same_universe(account, l2, left_actuals, r2, right_actuals)?
        }
        _ => false,
    })
}

fn resolve(actuals: &[Universe], index: u32) -> Result<&Universe, CompositionError> {
    actuals
        .get(index as usize)
        .ok_or(CompositionError::OutOfScope {
            at: None,
            reference: Reference::UniverseParameter,
            index: u64::from(index),
            bound: actuals.len() as u64,
        })
}

/// Compares a law's expected formal signature (mapped through the law's sort binding) with the bound
/// operation's signature (mapped through the operation's own sort binding): arity, every argument
/// slot, result slot and application convention.
fn same_signature(
    account: &mut Account,
    expected: &Signature,
    expected_sorts: &[u32],
    actual: &Signature,
    actual_sorts: &[u32],
) -> Result<bool, CompositionError> {
    account.charge(
        Event::FormationSignatureCompare,
        Debit::work(1 + expected.arguments.len() as u64),
    )?;
    if expected.arguments.len() != actual.arguments.len()
        || expected.convention != actual.convention
    {
        return Ok(false);
    }
    let slot = |sorts: &[u32], formal: u32| sorts.get(formal as usize).copied();
    for (left, right) in expected.arguments.iter().zip(&actual.arguments) {
        if slot(expected_sorts, *left) != slot(actual_sorts, *right) {
            return Ok(false);
        }
    }
    Ok(slot(expected_sorts, expected.result) == slot(actual_sorts, actual.result))
}

const INDEX_SPACE: u64 = 1 << 32;

/// Forms one structure from typed input and pools its canonical bytes.
///
/// Order: sort, then operation, then law occurrences in slot order; then encoding and the content
/// key; then the derived occurrence keys; then the pool insertion, last. A refusal before the
/// insertion leaves the pool unchanged.
pub fn form_structure(
    pool: &mut ContentPool,
    structure: &Structure,
    account: &mut Account,
) -> Result<FormedStructure, CompositionError> {
    let mut work = Workspace::default();
    let result = form(pool, structure, account, &mut work);
    work.release(account);
    result
}

fn form(
    pool: &mut ContentPool,
    structure: &Structure,
    account: &mut Account,
    work: &mut Workspace,
) -> Result<FormedStructure, CompositionError> {
    let populations = [
        structure.sorts.len(),
        structure.operations.len(),
        structure.laws.len(),
    ];
    for count in populations {
        if count as u64 > INDEX_SPACE {
            return Err(CompositionError::PopulationExceedsIndexSpace {
                count: count as u64,
            });
        }
    }
    let [sort_count, operation_count, law_count] = populations;
    let scope = structure.universe_parameters;

    let (sorts, bytes) = priced_vector(account, Event::FormationReserve, sort_count)?;
    work.sorts = sorts;
    work.reserved += bytes;
    for (slot, occurrence) in structure.sorts.iter().enumerate() {
        let at = SlotRef {
            kind: OccurrenceKind::Sort,
            slot: slot as u32,
        };
        let template = fetch(pool, occurrence.template, Domain::SortTemplate, account)?;
        keep(account, &mut work.sorts, template)?;
        let template = work.sorts[slot].value();
        validate_template(template, account)?;
        let template = as_sort(template)?;
        check_count(
            account,
            at,
            Binding::Universe,
            u64::from(template.universe_parameters),
            occurrence.universes.len(),
        )?;
        check_actuals(account, at, &occurrence.universes, scope)?;
    }

    let (operations, bytes) = priced_vector(account, Event::FormationReserve, operation_count)?;
    work.operations = operations;
    work.reserved += bytes;
    for (slot, occurrence) in structure.operations.iter().enumerate() {
        let at = SlotRef {
            kind: OccurrenceKind::Operation,
            slot: slot as u32,
        };
        let template = fetch(
            pool,
            occurrence.template,
            Domain::OperationTemplate,
            account,
        )?;
        keep(account, &mut work.operations, template)?;
        let template = work.operations[slot].value();
        validate_template(template, account)?;
        let template = as_operation(template)?;
        check_count(
            account,
            at,
            Binding::Universe,
            u64::from(template.universe_parameters),
            occurrence.universes.len(),
        )?;
        check_actuals(account, at, &occurrence.universes, scope)?;
        check_count(
            account,
            at,
            Binding::Sort,
            template.sorts.len() as u64,
            occurrence.sorts.len(),
        )?;
        check_slots(
            account,
            at,
            Reference::SortSlot,
            &occurrence.sorts,
            sort_count,
        )?;
        for (formal, universe) in template.sorts.iter().enumerate() {
            let target = occurrence.sorts[formal] as usize;
            let bound = as_sort(work.sorts[target].value())?;
            if !same_universe(
                account,
                universe,
                Some(occurrence.universes.as_slice()),
                &bound.universe,
                Some(structure.sorts[target].universes.as_slice()),
            )? {
                return Err(CompositionError::UniverseMismatch {
                    at,
                    formal_sort: formal as u32,
                });
            }
        }
    }

    let (law_sorts, bytes) = priced_vector(account, Event::FormationReserve, law_count)?;
    work.law_sorts = law_sorts;
    work.owned += bytes;
    for (slot, occurrence) in structure.laws.iter().enumerate() {
        let at = SlotRef {
            kind: OccurrenceKind::Law,
            slot: slot as u32,
        };
        let template = fetch(pool, occurrence.template, Domain::LawTemplate, account)?;
        let checked = check_law(account, structure, work, at, slot, template.value());
        template.release(account);
        let equation_slot = checked?;
        priced_push(
            account,
            Event::FormationLawSortWrite,
            &mut work.law_sorts,
            equation_slot,
        )?;
    }

    let encoded = wire::encode_object(account, Domain::Structure, structure)?;
    let keys = match occurrence_index(account, encoded.key(), populations) {
        Ok(keys) => keys,
        Err(error) => {
            encoded.release(account);
            return Err(error);
        }
    };
    // The index reservation moves into `work.owned`, which the formed structure then carries.
    let (keys, reservation) = keys.into_parts();
    work.keys = keys;
    work.owned += reservation.bytes();
    let key = pool.insert(encoded, account)?;
    let footprint = work.owned;
    work.owned = 0;
    Ok(FormedStructure {
        key,
        populations: [sort_count as u64, operation_count as u64, law_count as u64],
        occurrence_keys: std::mem::take(&mut work.keys),
        law_sorts: std::mem::take(&mut work.law_sorts),
        footprint,
    })
}

/// Checks one law occurrence and returns its equation sort as a structure sort slot.
fn check_law(
    account: &mut Account,
    structure: &Structure,
    work: &Workspace,
    at: SlotRef,
    slot: usize,
    template: &Template,
) -> Result<u32, CompositionError> {
    let occurrence = &structure.laws[slot];
    let equation = validate_template(template, account)?;
    let template = as_law(template)?;
    let equation = equation.unwrap_or(0);
    check_count(
        account,
        at,
        Binding::Universe,
        u64::from(template.universe_parameters),
        occurrence.universes.len(),
    )?;
    check_actuals(
        account,
        at,
        &occurrence.universes,
        structure.universe_parameters,
    )?;
    check_count(
        account,
        at,
        Binding::Sort,
        template.sorts.len() as u64,
        occurrence.sorts.len(),
    )?;
    check_count(
        account,
        at,
        Binding::Operation,
        template.operations.len() as u64,
        occurrence.operations.len(),
    )?;
    check_slots(
        account,
        at,
        Reference::SortSlot,
        &occurrence.sorts,
        structure.sorts.len(),
    )?;
    check_slots(
        account,
        at,
        Reference::OperationSlot,
        &occurrence.operations,
        structure.operations.len(),
    )?;
    for (formal, universe) in template.sorts.iter().enumerate() {
        let target = occurrence.sorts[formal] as usize;
        let bound = as_sort(work.sorts[target].value())?;
        if !same_universe(
            account,
            universe,
            Some(occurrence.universes.as_slice()),
            &bound.universe,
            Some(structure.sorts[target].universes.as_slice()),
        )? {
            return Err(CompositionError::UniverseMismatch {
                at,
                formal_sort: formal as u32,
            });
        }
    }
    for (formal, expected) in template.operations.iter().enumerate() {
        let target = occurrence.operations[formal] as usize;
        let bound = as_operation(work.operations[target].value())?;
        if !same_signature(
            account,
            expected,
            &occurrence.sorts,
            &bound.signature,
            &structure.operations[target].sorts,
        )? {
            return Err(CompositionError::SignatureMismatch {
                at,
                formal_operation: formal as u32,
            });
        }
    }
    Ok(occurrence.sorts[equation as usize])
}

/// Derives every occurrence key from the structure-content key into one exact table of 32-byte
/// digests: the table is reserved (`IndexReserve`), then each key is hashed (`IndexOccurrenceKey`,
/// H 94) and written (`IndexKeyWrite`, O 32). On any refusal the table is released.
pub(crate) fn occurrence_index(
    account: &mut Account,
    key: Key,
    populations: [usize; 3],
) -> Result<Charged<Vec<[u8; DIGEST_BYTES]>>, CompositionError> {
    let total = populations.iter().sum::<usize>();
    let (mut keys, bytes) = priced_vector(account, Event::IndexReserve, total)?;
    let filled = fill_index(account, key, populations, &mut keys);
    match filled {
        Ok(()) => Ok(Charged::new(keys, bytes)),
        Err(error) => {
            account.release(bytes);
            Err(error)
        }
    }
}

fn fill_index(
    account: &mut Account,
    key: Key,
    populations: [usize; 3],
    keys: &mut Vec<[u8; DIGEST_BYTES]>,
) -> Result<(), CompositionError> {
    for (kind, count) in OccurrenceKind::ALL.into_iter().zip(populations) {
        for slot in 0..count {
            let occurrence =
                wire::occurrence_key(account, Event::IndexOccurrenceKey, key, kind, slot as u32)?;
            priced_push(account, Event::IndexKeyWrite, keys, occurrence.digest)?;
        }
    }
    Ok(())
}

/// Checks the declared structure is present, then encodes and pools the declaration.
pub fn declare(
    pool: &mut ContentPool,
    declaration: &Declaration,
    account: &mut Account,
) -> Result<Key, CompositionError> {
    if declaration.structure.domain != Domain::Structure {
        return Err(CompositionError::InvalidTag {
            field: TagField::ReferenceDomain,
            value: u64::from(declaration.structure.domain.code()),
        });
    }
    pool.get(declaration.structure, account)?;
    let encoded = wire::encode_object(account, Domain::Declaration, declaration)?;
    pool.insert(encoded, account)
}

fn formal_reference(binding: Binding) -> Reference {
    match binding {
        Binding::Universe => Reference::UniverseParameter,
        Binding::Sort => Reference::FormalSort,
        Binding::Operation => Reference::FormalOperation,
    }
}

/// Converts indexed binding input `(formal index, actual)` into the positional vector the grammar
/// stores. A duplicate or missing formal index is refused; there is no default actual.
///
/// Events: two `BindingReserve` regions (values, 4n; flags, n); `BindingInit` zero-fills both
/// (W 2n, O 5n); `BindingFill` writes each entry and scans for a missing index (W k + n, O 5k).
/// The flags are released on return; the values stay reserved in the returned `Charged`.
pub fn positional_bindings(
    indexed: &[(u32, u32)],
    formal_count: u32,
    binding: Binding,
    account: &mut Account,
) -> Result<Charged<Vec<u32>>, CompositionError> {
    let count = formal_count as usize;
    let (mut values, bytes) = priced_vector::<u32>(account, Event::BindingReserve, count)?;
    let mut seen = match Marks::reserve(account, Event::BindingReserve, u64::from(formal_count)) {
        Ok(seen) => seen,
        Err(error) => {
            account.release(bytes);
            return Err(error);
        }
    };
    let result =
        initialize_bindings(account, formal_count, &mut values, &mut seen.flags).and_then(|()| {
            fill_bindings(
                indexed,
                formal_count,
                binding,
                &mut values,
                &mut seen.flags,
                account,
            )
        });
    seen.release(account);
    match result {
        Ok(()) => Ok(Charged::new(values, bytes)),
        Err(error) => {
            account.release(bytes);
            Err(error)
        }
    }
}

fn initialize_bindings(
    account: &mut Account,
    formal_count: u32,
    values: &mut Vec<u32>,
    seen: &mut Vec<u8>,
) -> Result<(), CompositionError> {
    let count = u64::from(formal_count);
    account.charge(
        Event::BindingInit,
        Debit {
            work: 2 * count,
            output: (size_of::<u32>() as u64 + 1) * count,
            ..Debit::NONE
        },
    )?;
    values.resize(formal_count as usize, 0);
    seen.resize(formal_count as usize, 0);
    Ok(())
}

fn fill_bindings(
    indexed: &[(u32, u32)],
    formal_count: u32,
    binding: Binding,
    values: &mut [u32],
    seen: &mut [u8],
    account: &mut Account,
) -> Result<(), CompositionError> {
    let entries = indexed.len() as u64;
    account.charge(
        Event::BindingFill,
        Debit {
            work: entries + u64::from(formal_count),
            output: (size_of::<u32>() as u64 + 1) * entries,
            ..Debit::NONE
        },
    )?;
    for &(index, actual) in indexed {
        if index >= formal_count {
            return Err(CompositionError::OutOfScope {
                at: None,
                reference: formal_reference(binding),
                index: u64::from(index),
                bound: u64::from(formal_count),
            });
        }
        if seen[index as usize] != 0 {
            return Err(CompositionError::DuplicateBindingIndex { index });
        }
        seen[index as usize] = 1;
        values[index as usize] = actual;
    }
    match seen.iter().position(|flag| *flag == 0) {
        Some(index) => Err(CompositionError::MissingBindingIndex {
            index: index as u32,
        }),
        None => Ok(()),
    }
}
