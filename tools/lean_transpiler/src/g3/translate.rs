//! G3 literal extraction (design §§3–6): the receiver, telescope and universe rule, two independent
//! derivations of every selected law, the two helper paths, and emission through B1a.
//!
//! For each output (`profile::OUTPUTS`) the selected class's constructor telescope is opened with
//! the carrier and an abstract receiver scoped by a token; each earlier field local becomes the
//! receiver's projection. Operation slots come from the profile's dictionary paths; each operation's
//! arity is derived from the dictionary class's own constructor field. Data-field projections must
//! evaluate to exactly their receiver field and advertise exactly its type; theorem projections are
//! inspected syntactically and never unfolded. Each law is derived from the constructor field and,
//! separately, from the projection theorem's declared type, and the two complete law templates must
//! be equal. The helpers must construct their target class from exactly the Monoid receiver's
//! fields, and each target law, instantiated with those arguments, must equal the Monoid law its
//! theorem argument names.
//!
//! Before any output is derived, all six selected classes' complete schemas are checked: each
//! inductive type's exact type `Pi (carrier : Sort (Succ u)), Sort (Succ u)`, its one universe
//! parameter, its declaring block (exactly this type, its single constructor and its single
//! recursor, with their associations, counts and safety), every constructor binder's exact mode
//! (whose name hints and modes are kept with the result) and the profile's schema of each data field
//! no output path checks (NPow's `Nat -> M -> M`). Each retained output field is identified by its
//! own exclusion rule, including each wrapped statement's typed schema, before it is excluded. Every
//! law variable is an ordinary binder. A selected helper must be a safe, non-opaque definition
//! before its body is interpreted.
//!
//! The extraction requires a census derived from this same source (its recorded anchor is compared
//! with the source's). The evaluator types every reduction it performs; laws, helper arguments and
//! the numeral index are typed or checked here too.
//!
//! Translation charges `G3Translate*`; evaluation charges `G3Reduce*`; B1a charges its own events.
//! Every typed vector handed to B1a is reserved first (`G3TranslateReserve`) and released after
//! emission. The result is a private content object: no snapshot is installed.

use std::mem::size_of;

use master_graph_types::composition::{
    Account, ContentPool, Convention, Debit, Declaration, DeclarationReceipt, Event, ExternalBound,
    FormedStructure, Key, LawOccurrence, LawTemplate, Name, NameSegment, OperationOccurrence,
    OperationTemplate, Receipt, Signature, SortOccurrence, SortTemplate, SourceAnchor, Structure,
    Template, Term, Universe, declare, form_structure, intern_template, reconstruct_declaration,
    reconstruct_structure,
};

use super::census::{Census, Population};
pub(super) use super::memo::Law;
use super::memo::{Environment, Lookup, Memo, Mode, Scope};
use super::profile::{
    self, AUTO_PARAM, AUTO_PARAM_TACTIC, CARRIER_MODE, CLASSES, CONSTRUCTOR, Domain, EQUALITY,
    EXPECTED, Exclusion, HELPER_SOURCE, HELPER_TARGETS, HELPERS, LAW_BINDER_MODE, MEMO_SITES, NAT,
    OF_NAT, OF_NAT_INDEX, OUTPUTS, Output, PROFILE_ID, RECURSOR, RECURSOR_UNIVERSES,
    UNFOLD_PLUMBING,
};
use super::reduce::{CtorInfo, EMPTY, Head, Local, Lvl, Machine, Val};
use super::source::{
    Binder, CheckedSource, CtorRec, DeclRec, ExprRec, Hints, NameRec, RecRec, RuleRec, Safety,
    TypeRec,
};
use super::{G3Error, G3Limits, priced_vec};

/// The token of the first output's receiver; each later output takes the next one.
pub const FIRST_TOKEN: u32 = 1;

/// One operation slot: `class#field / dictionary#dictionary_field`, and its derived arity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperationSlot {
    pub class: u32,
    pub field: u64,
    pub dictionary: u32,
    pub dictionary_field: u64,
    pub arity: u32,
}

/// What a helper argument resolved to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Destination {
    /// The Monoid dictionary field, and the output operation slots reached through it.
    Dictionary { source_field: u64 },
    /// The Monoid law field whose projection theorem the argument applies, and its output law slot.
    Law { source_field: u64, slot: u32 },
}

/// One checked foreign extraction path of a helper argument. It is a source fact, never an MG
/// relationship.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HelperPath {
    pub helper: u32,
    pub field: u64,
    pub destination: Destination,
}

/// The extraction context of one output: its class, constructor, universe and locals.
#[derive(Clone, Copy, Debug)]
struct Context {
    token: u32,
    class_index: usize,
    class: u32,
    ctor: CtorInfo,
    /// The constructor's name and the universe parameter the context binds (by name index).
    ctor_name: u32,
    level_param: u32,
    level: u32,
    carrier_level: u32,
    carrier: u32,
    receiver: u32,
    carrier_sort: u32,
    class_application: u32,
}

/// One extracted output before emission.
#[derive(Debug)]
struct Core {
    operations: Vec<OperationSlot>,
    laws: Vec<Law>,
    /// The constructor field types of the class telescope, as values.
    fields: Vec<u32>,
    context: Context,
}

/// The G3-derived telescope evidence of one output (design §8 item 3): the class, its constructor
/// field count, every operation slot with its derived arity and every law field with its derived
/// variable count. It stands beside the unchanged G2 metadata rows, which stay `Absent`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Evidence {
    pub class: u32,
    pub fields: u64,
    pub operations: Vec<OperationSlot>,
    pub laws: Vec<LawEvidence>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LawEvidence {
    pub field: u64,
    pub variables: u32,
}

/// The private content result of the extraction: its pool, the two formed structures with their
/// independent B1a reconstruction receipts, the two declarations, the template keys of each
/// structure (sort, operations, laws, in slot order) and the checked helper paths.
#[derive(Debug)]
pub struct Extraction {
    pool: ContentPool,
    structures: [FormedStructure; 2],
    receipts: [Receipt; 2],
    declarations: [Key; 2],
    declaration_receipts: [DeclarationReceipt; 2],
    templates: [Vec<Key>; 2],
    paths: Vec<HelperPath>,
    evidence: [Evidence; 2],
    binders: [Vec<(u32, Binder)>; 2],
    steps: u64,
    generated: u64,
    peaks: Peaks,
    footprint: u64,
}

/// The largest value each depth-like external bound of the extraction reached.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Peaks {
    pub expression_depth: u64,
    pub delta_depth: u64,
    pub substitution_entries: u64,
    pub telescope_fields: u64,
    pub receiver_path: u64,
    pub generated_depth: u64,
}

impl Extraction {
    pub fn pool(&self) -> &ContentPool {
        &self.pool
    }

    /// `0` is `SG`, `1` is `MON`.
    pub fn structure(&self, output: usize) -> &FormedStructure {
        &self.structures[output]
    }

    pub fn receipt(&self, output: usize) -> Receipt {
        self.receipts[output]
    }

    pub fn declaration(&self, output: usize) -> Key {
        self.declarations[output]
    }

    pub fn declaration_receipt(&self, output: usize) -> DeclarationReceipt {
        self.declaration_receipts[output]
    }

    /// Template keys of one structure: the sort, then each operation, then each law.
    pub fn templates(&self, output: usize) -> &[Key] {
        &self.templates[output]
    }

    pub fn paths(&self) -> &[HelperPath] {
        &self.paths
    }

    /// The derived telescope evidence of one output.
    pub fn evidence(&self, output: usize) -> &Evidence {
        &self.evidence[output]
    }

    /// The constructor binders of one output's class, carrier first: each binder's name hint and
    /// mode, as checked against the profile. They sit beside the G2 metadata, which stays `Absent`.
    pub fn binders(&self, output: usize) -> &[(u32, Binder)] {
        &self.binders[output]
    }

    /// Reduction steps and generated nodes the evaluator spent.
    pub fn evaluation(&self) -> (u64, u64) {
        (self.steps, self.generated)
    }

    /// The peaks of the depth-like external bounds.
    pub fn peaks(&self) -> Peaks {
        self.peaks
    }

    /// Releases the formed structures and the pool, then disposes of the retained key, path,
    /// evidence and binder vectors before releasing their footprint.
    pub fn release(self, account: &mut Account) {
        let Extraction {
            pool,
            structures,
            templates,
            paths,
            evidence,
            binders,
            footprint,
            ..
        } = self;
        let [sg, mon] = structures;
        sg.release(account);
        mon.release(account);
        pool.release(account);
        drop((templates, paths, evidence, binders));
        account.release(footprint);
    }
}

#[cfg(test)]
impl Extraction {
    /// Test only: drops the last law of `output` from its evidence and template keys, a coherent
    /// output change a receipt can be re-encoded from. The pool and structures are unchanged.
    pub(super) fn without_last_law(mut self, output: usize) -> Extraction {
        self.evidence[output].laws.pop();
        self.templates[output].pop();
        self
    }

    /// Test only: another mode for binder `at` of `output`, a coherent output change a receipt can
    /// be re-encoded from.
    pub(super) fn with_binder_mode(mut self, output: usize, at: usize, mode: Binder) -> Extraction {
        self.binders[output][at].1 = mode;
        self
    }
}

/// Extracts `SG` and `MON` from the admitted capture under `account` with a fresh memo for `limits`
/// (a cold run), released before returning. `census` is the capability that the source's complete
/// census was derived and checked against the profile populations (`extract_with`). On any refusal
/// every workspace, typed vector, pool and formed structure created here is released.
pub fn extract(
    source: &CheckedSource<'_>,
    census: &Census,
    limits: &G3Limits,
    account: &mut Account,
) -> Result<Extraction, G3Error> {
    let mut memo = Memo::new(account, MEMO_SITES, limits)?;
    let result = extract_with(source, census, limits, &mut memo, account);
    memo.release(account);
    result
}

/// Extracts with a caller-owned memo for this request. Hits copy the stored law; misses derive it
/// and store it. The memo never holds an evaluator handle, so it may serve a later extraction of
/// the same request, and only of it: the memo must have been made for exactly these `limits`
/// (`MemoLimitsMismatch`, C160-1), so a hit never skips a bound this request enforces. Then
/// `census`'s recorded source anchor must be `source`'s (`CensusSourceMismatch`), and its row count
/// is checked again.
pub fn extract_with(
    source: &CheckedSource<'_>,
    census: &Census,
    limits: &G3Limits,
    memo: &mut Memo,
    account: &mut Account,
) -> Result<Extraction, G3Error> {
    memo.bound_to(account, limits)?;
    // The two anchors, each read and compared complete.
    let anchor = size_of::<SourceAnchor>() as u64;
    account.charge(
        Event::G3TranslateFieldCheck,
        Debit {
            work: 1,
            read: 2 * anchor,
            compare: 2 * anchor,
            ..Debit::NONE
        },
    )?;
    if census.source() != source.anchor() {
        return Err(G3Error::CensusSourceMismatch);
    }
    account.charge(
        Event::G3TranslateFieldCheck,
        Debit {
            work: 1,
            read: 8,
            compare: 16,
            ..Debit::NONE
        },
    )?;
    if census.rows().len() as u64 != EXPECTED[Population::Total.index()] {
        return Err(G3Error::EntranceInvariant);
    }
    let (unfold, unfold_bytes) = unfold_list(source, account)?;
    let machine = Machine::new(source, limits, &unfold, account);
    drop(unfold);
    account.release(unfold_bytes);
    let anchor = source.anchor();
    let mut extractor = Extractor {
        machine: machine?,
        limits: *limits,
        memo,
        export: (anchor.digest, anchor.length),
        held: 0,
        depth: 0,
        classes: [0; 6],
        equality: EMPTY,
        auto_param: EMPTY,
        of_nat: EMPTY,
        nat: EMPTY,
        binders: [Vec::new(), Vec::new()],
        peaks: Peaks::default(),
    };
    let result = extractor.run(account);
    let Extractor {
        machine,
        held,
        binders,
        mut peaks,
        ..
    } = extractor;
    let (steps, generated) = (machine.steps(), machine.generated());
    let evaluator = machine.peaks();
    peaks.expression_depth = evaluator.expression_depth;
    peaks.delta_depth = evaluator.delta_depth;
    peaks.substitution_entries = evaluator.substitution_entries;
    machine.release(account);
    // Binders a refusal left behind are disposed of before their hold is released (B115-5).
    drop(binders);
    account.release(held);
    result.map(|mut extraction| {
        extraction.steps = steps;
        extraction.generated = generated;
        extraction.peaks = peaks;
        extraction
    })
}

/// The sorted unfold list: the plumbing definitions and every non-proof, non-retained field
/// projection of the selected classes.
fn unfold_list(
    source: &CheckedSource<'_>,
    account: &mut Account,
) -> Result<(Vec<u32>, u64), G3Error> {
    let count = UNFOLD_PLUMBING.len()
        + CLASSES
            .iter()
            .map(|class| {
                class
                    .fields
                    .iter()
                    .filter(|field| unfoldable(field))
                    .count()
            })
            .sum::<usize>();
    let (mut names, bytes) = priced_vec::<u32>(account, Event::G3TranslateReserve, count)?;
    match collect_unfold(source, &mut names, account) {
        Ok(()) => Ok((names, bytes)),
        Err(error) => {
            drop(names);
            account.release(bytes);
            Err(error)
        }
    }
}

fn collect_unfold(
    source: &CheckedSource<'_>,
    names: &mut Vec<u32>,
    account: &mut Account,
) -> Result<(), G3Error> {
    for (index, path) in UNFOLD_PLUMBING.iter().enumerate() {
        let name = source
            .find_path(account, path)?
            .ok_or(G3Error::ProfileNameMissing {
                item: 0x2000 | index as u32,
            })?;
        insert_sorted(names, name, account)?;
    }
    for (class_index, class) in CLASSES.iter().enumerate() {
        let owner = source
            .find_path(account, class.name)?
            .ok_or(G3Error::ProfileNameMissing {
                item: profile::item(class_index, 0xFF),
            })?;
        for (field_index, field) in class.fields.iter().enumerate() {
            if !unfoldable(field) {
                continue;
            }
            let name = source.find_str(account, owner, field.segment)?.ok_or(
                G3Error::ProfileNameMissing {
                    item: profile::item(class_index, field_index as u64),
                },
            )?;
            insert_sorted(names, name, account)?;
        }
    }
    Ok(())
}

/// Inserts a name into an exact sorted vector, pricing the probes and the read and rewrite of every
/// shifted entry.
fn insert_sorted(names: &mut Vec<u32>, name: u32, account: &mut Account) -> Result<(), G3Error> {
    let at = sorted_position(names, name, account)?;
    let moved = (names.len() - at) as u64;
    account.charge(
        Event::G3TranslateWrite,
        Debit {
            work: 1 + moved,
            read: 4 * moved,
            output: 4 * (1 + moved),
            ..Debit::NONE
        },
    )?;
    if names.len() == names.capacity() {
        return Err(G3Error::EntranceInvariant);
    }
    names.insert(at, name);
    Ok(())
}

fn unfoldable(field: &profile::Field) -> bool {
    !field.proof && field.disposition != super::census::Disposition::RetainedUnsupported
}

fn sorted_position(names: &[u32], name: u32, account: &mut Account) -> Result<usize, G3Error> {
    let (mut low, mut high) = (0, names.len());
    while low < high {
        let middle = low + (high - low) / 2;
        account.charge(
            Event::G3TranslateFieldCheck,
            Debit {
                work: 1,
                read: 4,
                compare: 8,
                ..Debit::NONE
            },
        )?;
        match names[middle].cmp(&name) {
            std::cmp::Ordering::Equal => return Err(G3Error::EntranceInvariant),
            std::cmp::Ordering::Less => low = middle + 1,
            std::cmp::Ordering::Greater => high = middle,
        }
    }
    Ok(low)
}

struct Extractor<'s, 'a, 'm> {
    machine: Machine<'s, 'a>,
    limits: G3Limits,
    memo: &'m mut Memo,
    /// The anchor digest and length every memo key binds.
    export: ([u8; 32], u64),
    /// Bytes of typed vectors reserved here and released after emission.
    held: u64,
    depth: u64,
    classes: [u32; 6],
    /// The equality every law ends in.
    equality: u32,
    /// The `autoParam` wrapper, the `OfNat.ofNat` plumbing and `Nat`, or `EMPTY`.
    auto_param: u32,
    of_nat: u32,
    nat: u32,
    /// The checked constructor binders of each output's class.
    binders: [Vec<(u32, Binder)>; 2],
    peaks: Peaks,
}

/// Reserves `bytes` of typed storage (`G3TranslateReserve`), counts them in `held` and charges their
/// write as one bulk write (`G3TranslateWrite`: W 1, O bytes): a vector filled at once after it.
fn hold_bytes(account: &mut Account, held: &mut u64, bytes: u64) -> Result<(), G3Error> {
    account.reserve(Event::G3TranslateReserve, bytes)?;
    *held += bytes;
    account.charge(
        Event::G3TranslateWrite,
        Debit {
            work: 1,
            output: bytes,
            ..Debit::NONE
        },
    )?;
    Ok(())
}

impl<'s, 'a> Extractor<'s, 'a, '_> {
    fn source(&self) -> &'s CheckedSource<'a> {
        self.machine.source()
    }

    /// Reserves `bytes` of typed input storage and charges its write (`hold_bytes`).
    fn hold(&mut self, account: &mut Account, bytes: u64) -> Result<(), G3Error> {
        hold_bytes(account, &mut self.held, bytes)
    }

    /// Reserves `bytes` of capacity only (`G3TranslateReserve`); each entry's write is charged
    /// where it is pushed (B125-2).
    fn capacity(&mut self, account: &mut Account, bytes: u64) -> Result<(), G3Error> {
        account.reserve(Event::G3TranslateReserve, bytes)?;
        self.held += bytes;
        Ok(())
    }

    /// A typed vector of exactly `items`, reserved before it is allocated.
    fn vector<T: Clone>(&mut self, account: &mut Account, items: &[T]) -> Result<Vec<T>, G3Error> {
        let bytes = (items.len() * size_of::<T>()) as u64;
        self.hold(account, bytes)?;
        let mut vector = Vec::new();
        if vector.try_reserve_exact(items.len()).is_err() {
            return Err(G3Error::AllocationFailed { bytes });
        }
        vector.extend_from_slice(items);
        Ok(vector)
    }

    /// The memo scope of one law derivation in `ctx`.
    #[allow(clippy::too_many_arguments)]
    fn scope(
        &self,
        ctx: &Context,
        mode: Mode,
        declaration: u32,
        field: u32,
        environment: Environment,
        parameter: u32,
    ) -> Scope {
        Scope {
            export: self.export.0,
            length: self.export.1,
            profile: PROFILE_ID.as_bytes(),
            mode,
            declaration,
            field,
            selected: ctx.class,
            receiver: ctx.token,
            environment,
            universe: (parameter, ctx.level_param),
        }
    }

    /// A law derivation through the memo: a hit copies the stored law (its copy is held with the
    /// extraction's typed vectors); a miss derives it and stores a copy.
    fn memoized(
        &mut self,
        account: &mut Account,
        scope: &Scope,
        item: u32,
        derive: impl FnOnce(&mut Self, &mut Account) -> Result<Law, G3Error>,
    ) -> Result<Law, G3Error> {
        match self.memo.find(account, scope, item)? {
            Lookup::Hit { law, bytes } => {
                self.held += bytes;
                Ok(law)
            }
            Lookup::Miss(pending) => {
                let law = match derive(self, account) {
                    Ok(law) => law,
                    Err(error) => {
                        pending.release(account);
                        return Err(error);
                    }
                };
                let limits = self.limits;
                self.memo.insert(account, pending, &law, &limits)?;
                Ok(law)
            }
        }
    }

    fn run(&mut self, account: &mut Account) -> Result<Extraction, G3Error> {
        for (index, class) in CLASSES.iter().enumerate() {
            self.classes[index] = self.source().find_path(account, class.name)?.ok_or(
                G3Error::ProfileNameMissing {
                    item: profile::item(index, 0xFF),
                },
            )?;
        }
        let equality = self
            .source()
            .find_path(account, EQUALITY)?
            .ok_or(G3Error::ProfileNameMissing { item: 0x2100 })?;
        self.equality = equality;
        self.auto_param = self
            .source()
            .find_path(account, AUTO_PARAM)?
            .unwrap_or(EMPTY);
        self.of_nat = self.source().find_path(account, OF_NAT)?.unwrap_or(EMPTY);
        self.nat = self.source().find_path(account, NAT)?.unwrap_or(EMPTY);
        for index in 0..CLASSES.len() {
            self.schema(account, index)?;
        }
        let sg = self.core(account, &OUTPUTS[0], FIRST_TOKEN, equality)?;
        let mon = self.core(account, &OUTPUTS[1], FIRST_TOKEN + 1, equality)?;
        let paths = self.helpers(account, &mon, equality)?;
        self.emit(account, [sg, mon], paths)
    }

    // ---- contexts and telescopes ----------------------------------------------------------------

    fn context(
        &mut self,
        account: &mut Account,
        class_index: usize,
        token: u32,
    ) -> Result<Context, G3Error> {
        let class = self.classes[class_index];
        let item = profile::item(class_index, 0xFF);
        let ctor_name = self
            .source()
            .find_str(account, class, CONSTRUCTOR)?
            .ok_or(G3Error::ProfileNameMissing { item })?;
        let ctor = self
            .machine
            .ctor(ctor_name, account)?
            .ok_or(G3Error::TelescopeMismatch { item })?;
        if ctor.induct != class || ctor.num_params != 1 {
            return Err(G3Error::TelescopeMismatch { item });
        }
        if ctor.level_count != 1 {
            return Err(G3Error::UniverseMismatch { item });
        }
        let parameter = first_child(self.source(), account, ctor.level_params)?;
        let m = &mut self.machine;
        let level = m.new_level(account, Lvl::Param(parameter))?;
        let carrier_level = m.new_level(account, Lvl::Succ(level))?;
        let carrier_sort = m.make(account, Val::Sort(carrier_level))?;
        let carrier = m.local(account, Local::Carrier(token), carrier_sort)?;
        let class_application = application(m, account, class, level, carrier)?;
        let receiver = m.local(account, Local::Receiver(token), class_application)?;
        Ok(Context {
            token,
            class_index,
            class,
            ctor,
            ctor_name,
            level_param: parameter,
            level,
            carrier_level,
            carrier,
            receiver,
            carrier_sort,
            class_application,
        })
    }

    /// One selected class's complete schema (C149-4, C159-3), before any output:
    /// - its inductive type is declared with exactly one universe parameter and the single
    ///   constructor `<class>.mk`, which belongs to it, has one parameter, the profile's field count
    ///   and one universe parameter, and is safe;
    /// - its declaring block is exactly this type, that constructor and its recursor (`block`), the
    ///   block's actual constructor member being the selected constructor (C162-1);
    /// - the type is exactly `Pi (carrier : Sort (Succ u)), Sort (Succ u)` for its own parameter `u`;
    /// - every constructor binder has the profile's exact mode (an output class keeps its binders);
    /// - every data field with a profile shape has exactly that schema (`shapes`).
    fn schema(&mut self, account: &mut Account, index: usize) -> Result<(), G3Error> {
        let class = self.classes[index];
        let item = profile::item(index, 0xFF);
        let ctor_name = self
            .source()
            .find_str(account, class, CONSTRUCTOR)?
            .ok_or(G3Error::ProfileNameMissing { item })?;
        let info = self
            .machine
            .type_info(class, account)?
            .ok_or(G3Error::ProfileSchemaMismatch { item })?;
        let ctor = self
            .machine
            .ctor(ctor_name, account)?
            .ok_or(G3Error::ProfileSchemaMismatch { item })?;
        let fields = CLASSES[index].fields;
        if info.level_params.len != 1
            || info.ctor != ctor_name
            || ctor.induct != class
            || ctor.num_params != 1
            || ctor.num_fields != fields.len() as u64
            || ctor.level_count != 1
            || ctor.is_unsafe
        {
            return Err(G3Error::ProfileSchemaMismatch { item });
        }
        self.block(account, index, info.record, ctor)?;
        let parameter = first_child(self.source(), account, info.level_params)?;
        let m = &mut self.machine;
        let level = m.new_level(account, Lvl::Param(parameter))?;
        let successor = m.new_level(account, Lvl::Succ(level))?;
        let sort = m.make(account, Val::Sort(successor))?;
        let ty = m.eval(account, info.ty, EMPTY, EMPTY)?;
        let ty = m.whnf(account, ty)?;
        if !matches!(m.value(account, ty)?, Val::Pi { .. }) {
            return Err(G3Error::ProfileSchemaMismatch { item });
        }
        let domain = m.domain(account, ty)?;
        if !m.same(account, domain, sort)? {
            return Err(G3Error::ProfileSchemaMismatch { item });
        }
        let carrier = m.fresh(account, domain)?;
        let result = m.instantiate(account, ty, carrier)?;
        if !m.same(account, result, sort)? {
            return Err(G3Error::ProfileSchemaMismatch { item });
        }
        // The constructor's source binders, carrier first. An output keeps them in a vector whose
        // capacity is reserved here and whose entries are each written once (B125-2).
        let output = OUTPUTS.iter().position(|output| output.class == index);
        let count = 1 + fields.len();
        let mut modes = [(CARRIER_MODE, item); 9];
        if count > modes.len() {
            return Err(G3Error::EntranceInvariant);
        }
        for (at, field) in fields.iter().enumerate() {
            modes[1 + at] = (field.mode, profile::item(index, at as u64));
        }
        let mut binders = Vec::new();
        if output.is_some() {
            let bytes = (count * size_of::<(u32, Binder)>()) as u64;
            self.capacity(account, bytes)?;
            if binders.try_reserve_exact(count).is_err() {
                return Err(G3Error::AllocationFailed { bytes });
            }
        }
        constructor_binders(
            self.source(),
            account,
            ctor.ty,
            &modes[..count],
            output.is_some().then_some(&mut binders),
        )?;
        if let Some(output) = output {
            self.binders[output] = binders;
        }
        if fields.iter().any(|field| field.shape.is_some()) {
            self.shapes(account, index, ctor)?;
        }
        Ok(())
    }

    /// The class's declaring block (C159-3, design §3.1): exactly this one type, its single
    /// constructor and its single recursor `<class>.rec`. The type has one parameter, no index, no
    /// nesting, a one-member group and the one constructor, and is neither recursive, reflexive nor
    /// unsafe. The block's actual constructor member is the selected constructor `ctor`, the one
    /// whose schema was checked (C162-1, `block_member`). The recursor belongs to the class alone,
    /// has one parameter, no index, one motive, one minor premise, the class's and the motive's
    /// universe parameters, no K rule and is safe; its single rule is the constructor's with the
    /// profile's field count. Each record is read with its layout, and its compared fields are
    /// priced complete on both sides, before they are compared.
    fn block(
        &mut self,
        account: &mut Account,
        index: usize,
        record: u32,
        ctor: CtorInfo,
    ) -> Result<(), G3Error> {
        let class = self.classes[index];
        let item = profile::item(index, 0xFF);
        let schema = move || G3Error::ProfileSchemaMismatch { item };
        let source = self.source();
        let recursor = source
            .find_str(account, class, RECURSOR)?
            .ok_or(G3Error::ProfileNameMissing { item })?;
        // The block record and its three part counts (4 + 4 each).
        account.charge(
            Event::G3TranslateFieldCheck,
            Debit {
                work: 1,
                read: size_of::<DeclRec>() as u64,
                compare: 3 * 8,
                ..Debit::NONE
            },
        )?;
        let DeclRec::Inductive { types, ctors, recs } = source.decls()[record as usize] else {
            return Err(schema());
        };
        if types.len != 1 || ctors.len != 1 || recs.len != 1 {
            return Err(schema());
        }
        // The type record: its name (4 + 4); parameter, index and nesting counts (8 + 8 each);
        // three flags (1 + 1 each); its group and constructor-list lengths (4 + 4 each).
        account.charge(
            Event::G3TranslateFieldCheck,
            Debit {
                work: 1,
                read: size_of::<TypeRec>() as u64,
                compare: 8 + 3 * 16 + 3 * 2 + 2 * 8,
                ..Debit::NONE
            },
        )?;
        let t = source.types()[types.start as usize];
        if t.name != class
            || t.num_params != 1
            || t.num_indices != 0
            || t.num_nested != 0
            || t.is_rec
            || t.is_reflexive
            || t.is_unsafe
            || t.all.len != 1
            || t.ctors.len != 1
        {
            return Err(schema());
        }
        // Its group's member and its constructor-list entry (R 4, C 4 + 4 each).
        account.charge(
            Event::G3TranslateFieldCheck,
            Debit {
                work: 2,
                read: 8,
                compare: 16,
                ..Debit::NONE
            },
        )?;
        if source.children(t.all)[0] != class || source.children(t.ctors)[0] != ctor.name {
            return Err(schema());
        }
        // The block's own constructor member (C162-1).
        block_member(source, account, ctors, &ctor, item)?;
        // The recursor record: its name (4 + 4); parameter, index, motive and minor counts (8 + 8
        // each); its universe, group and rule-list lengths (4 + 4 each); two flags (1 + 1 each).
        account.charge(
            Event::G3TranslateFieldCheck,
            Debit {
                work: 1,
                read: size_of::<RecRec>() as u64,
                compare: 8 + 4 * 16 + 3 * 8 + 2 * 2,
                ..Debit::NONE
            },
        )?;
        let r = source.recs()[recs.start as usize];
        if r.name != recursor
            || r.num_params != 1
            || r.num_indices != 0
            || r.num_motives != 1
            || r.num_minors != 1
            || r.level_params.len != RECURSOR_UNIVERSES
            || r.all.len != 1
            || r.rules.len != 1
            || r.k
            || r.is_unsafe
        {
            return Err(schema());
        }
        // Its group's member (R 4, C 4 + 4).
        account.charge(
            Event::G3TranslateFieldCheck,
            Debit {
                work: 1,
                read: 4,
                compare: 8,
                ..Debit::NONE
            },
        )?;
        if source.children(r.all)[0] != class {
            return Err(schema());
        }
        // The rule: its constructor (4 + 4) and field count (8 + 8).
        account.charge(
            Event::G3TranslateFieldCheck,
            Debit {
                work: 1,
                read: size_of::<RuleRec>() as u64,
                compare: 8 + 16,
                ..Debit::NONE
            },
        )?;
        let rule = source.rules()[r.rules.start as usize];
        if rule.ctor != ctor.name || rule.nfields != CLASSES[index].fields.len() as u64 {
            return Err(schema());
        }
        Ok(())
    }

    /// The constructor of a class with a shaped data field, which no output telescope opens
    /// (C159-3): its telescope is opened at the constructor's own universe `u` with fresh locals.
    /// The carrier binder's type must be `Sort (Succ u)`, each shaped field's type must be ordinary
    /// binders of exactly its domains ending in the carrier, and the result must be the class
    /// applied to the carrier at `u`.
    fn shapes(
        &mut self,
        account: &mut Account,
        index: usize,
        ctor: CtorInfo,
    ) -> Result<(), G3Error> {
        let fields = CLASSES[index].fields;
        let class = self.classes[index];
        let class_item = profile::item(index, 0xFF);
        let parameter = first_child(self.source(), account, ctor.level_params)?;
        let nat = self.nat;
        let m = &mut self.machine;
        let nat = constant(m, account, nat)?;
        let level = m.new_level(account, Lvl::Param(parameter))?;
        let successor = m.new_level(account, Lvl::Succ(level))?;
        let sort = m.make(account, Val::Sort(successor))?;
        let mut telescope = m.eval(account, ctor.ty, EMPTY, EMPTY)?;
        telescope = pi(m, account, telescope, class_item)?;
        let domain = m.domain(account, telescope)?;
        if !m.same(account, domain, sort)? {
            return Err(G3Error::ProfileSchemaMismatch { item: class_item });
        }
        let carrier = m.fresh(account, domain)?;
        telescope = m.instantiate(account, telescope, carrier)?;
        for (at, field) in fields.iter().enumerate() {
            let item = profile::item(index, at as u64);
            telescope = pi(m, account, telescope, item)?;
            let domain = m.domain(account, telescope)?;
            if let Some(shape) = field.shape {
                let result = binders_of(m, account, domain, shape, carrier, nat, item)?;
                if !m.same(account, result, carrier)? {
                    return Err(G3Error::ProfileSchemaMismatch { item });
                }
            }
            let local = m.fresh(account, domain)?;
            telescope = m.instantiate(account, telescope, local)?;
        }
        let expected = application(m, account, class, level, carrier)?;
        if !m.same(account, telescope, expected)? {
            return Err(G3Error::ProfileSchemaMismatch { item: class_item });
        }
        Ok(())
    }

    /// Identifies a retained output field by its exclusion rule before it is excluded (C149-4,
    /// C159-3): an instance field must have exactly its selected class type at this universe and
    /// carrier; an `autoParam` field must be that wrapper (never unfolded) at universe 0, with its
    /// own tactic constant, around a typed statement of the profile's schema that mentions the
    /// receiver's named field.
    fn exclusion(
        &mut self,
        account: &mut Account,
        ctx: &Context,
        field: usize,
        field_type: u32,
        item: u32,
    ) -> Result<(), G3Error> {
        let retained = CLASSES[ctx.class_index].fields[field];
        // The wrapped field's own tactic constant, `<class>.<segment>._autoParam`.
        let tactic = match retained.exclusion {
            Exclusion::AutoParamOn { .. } => {
                let projection = self
                    .source()
                    .find_str(account, ctx.class, retained.segment)?
                    .ok_or(G3Error::ProfileNameMissing { item })?;
                self.source()
                    .find_str(account, projection, AUTO_PARAM_TACTIC)?
                    .ok_or(G3Error::ProfileNameMissing { item })?
            }
            _ => EMPTY,
        };
        let (equality, nat) = (self.equality, self.nat);
        let m = &mut self.machine;
        let normal = m.whnf(account, field_type)?;
        let Val::Neutral {
            head: Head::Const { name, levels },
            args,
        } = m.value(account, normal)?
        else {
            return Err(G3Error::ProfileSchemaMismatch { item });
        };
        // The head's name, universe count and argument count (4 + 4 each).
        account.charge(
            Event::G3TranslateFieldCheck,
            Debit {
                work: 1,
                compare: 3 * 8,
                ..Debit::NONE
            },
        )?;
        let holds = match retained.exclusion {
            Exclusion::Dictionary { class } => {
                name == self.classes[class]
                    && args.len == 1
                    && levels.len == 1
                    && {
                        let carrier = m.arg(account, args, 0)?;
                        m.same(account, carrier, ctx.carrier)?
                    }
                    && {
                        let level = m.level_at(account, levels, 0)?;
                        m.same_level(account, level, ctx.level)?
                    }
            }
            Exclusion::AutoParamOn {
                field: dependency,
                statement,
            } => {
                if self.auto_param == EMPTY
                    || name != self.auto_param
                    || levels.len != 1
                    || args.len != 2
                {
                    return Err(G3Error::ProfileSchemaMismatch { item });
                }
                // A proposition: the wrapper's universe is zero.
                let level = m.level_at(account, levels, 0)?;
                let zero = m.new_level(account, Lvl::Zero)?;
                if !m.same_level(account, level, zero)? {
                    return Err(G3Error::ProfileSchemaMismatch { item });
                }
                // The tactic argument is exactly the field's own constant, with no universe or
                // argument (its name and two counts, 4 + 4 each).
                let argument = m.arg(account, args, 1)?;
                let tactic_value = m.value(account, argument)?;
                account.charge(
                    Event::G3TranslateFieldCheck,
                    Debit {
                        work: 1,
                        compare: 3 * 8,
                        ..Debit::NONE
                    },
                )?;
                let exact = matches!(
                    tactic_value,
                    Val::Neutral {
                        head: Head::Const { name, levels },
                        args,
                    } if name == tactic && levels.len == 0 && args.len == 0
                );
                if !exact {
                    return Err(G3Error::ProfileSchemaMismatch { item });
                }
                let statement_value = m.arg(account, args, 0)?;
                let mentioned = m.mentions(
                    account,
                    statement_value,
                    ctx.class,
                    dependency,
                    Local::Receiver(ctx.token),
                )?;
                if !mentioned {
                    return Err(G3Error::ProfileSchemaMismatch { item });
                }
                // The statement's own schema: ordinary binders of the profile's domains ending in
                // the carrier's checked equality, both sides typed at the carrier.
                let nat = constant(m, account, nat)?;
                let body = binders_of(
                    m,
                    account,
                    statement_value,
                    statement,
                    ctx.carrier,
                    nat,
                    item,
                )?;
                equation(m, account, body, equality, ctx, item)?;
                true
            }
            Exclusion::None => false,
        };
        if !holds {
            return Err(G3Error::ProfileSchemaMismatch { item });
        }
        Ok(())
    }

    /// Opens `ctor`'s telescope under `ctx`'s carrier, with its universe parameter bound to `level`.
    /// Field `j` is instantiated with `fields[j]` when given, otherwise with the projection of
    /// `structure` (the receiver). Returns every field type and checks the result type.
    #[allow(clippy::too_many_arguments)]
    fn telescope(
        &mut self,
        account: &mut Account,
        ctx: &Context,
        ctor: CtorInfo,
        class: u32,
        level: u32,
        structure: u32,
        fields: Option<&[u32]>,
        item: u32,
    ) -> Result<Vec<u32>, G3Error> {
        if ctor.induct != class || ctor.num_params != 1 || ctor.level_count != 1 {
            return Err(G3Error::TelescopeMismatch { item });
        }
        let count = ctor.num_fields as usize;
        account.charge_external(
            Event::G3TranslateTelescope,
            Debit::work(1),
            &[(
                ExternalBound::TelescopeFields,
                ctor.num_fields,
                self.limits.telescope_fields,
            )],
        )?;
        self.peaks.telescope_fields = self.peaks.telescope_fields.max(ctor.num_fields);
        if fields.is_some_and(|fields| fields.len() != count) {
            return Err(G3Error::TelescopeMismatch { item });
        }
        let bytes = (count * size_of::<u32>()) as u64;
        self.hold(account, bytes)?;
        let mut types = Vec::new();
        if types.try_reserve_exact(count).is_err() {
            return Err(G3Error::AllocationFailed { bytes });
        }
        let parameter = first_child(self.source(), account, ctor.level_params)?;
        let m = &mut self.machine;
        let substitution = m.bind_level(account, EMPTY, parameter, level)?;
        let mut telescope = m.eval(account, ctor.ty, EMPTY, substitution)?;
        let carrier_level = m.new_level(account, Lvl::Succ(level))?;
        let carrier_sort = m.make(account, Val::Sort(carrier_level))?;
        telescope = pi(m, account, telescope, item)?;
        let domain = m.domain(account, telescope)?;
        if !m.same(account, domain, carrier_sort)? {
            return Err(G3Error::UniverseMismatch { item });
        }
        telescope = m.instantiate(account, telescope, ctx.carrier)?;
        for field in 0..count {
            account.charge(
                Event::G3TranslateTelescope,
                Debit {
                    work: 1,
                    read: size_of::<Val>() as u64,
                    ..Debit::NONE
                },
            )?;
            telescope = pi(m, account, telescope, item)?;
            let domain = m.domain(account, telescope)?;
            types.push(domain);
            let argument = match fields {
                Some(fields) => fields[field],
                None => m.project(account, class, field as u64, structure)?,
            };
            telescope = m.instantiate(account, telescope, argument)?;
        }
        let expected = application(m, account, class, level, ctx.carrier)?;
        if !m.same(account, telescope, expected)? {
            return Err(G3Error::TelescopeMismatch { item });
        }
        Ok(types)
    }

    // ---- one output ----------------------------------------------------------------------------

    fn core(
        &mut self,
        account: &mut Account,
        output: &Output,
        token: u32,
        equality: u32,
    ) -> Result<Core, G3Error> {
        let ctx = self.context(account, output.class, token)?;
        let fields = self.telescope(
            account,
            &ctx,
            ctx.ctor,
            ctx.class,
            ctx.level,
            ctx.receiver,
            None,
            profile::item(output.class, 0xFF),
        )?;
        let class = CLASSES[output.class];
        if fields.len() != class.fields.len() {
            return Err(G3Error::TelescopeMismatch {
                item: profile::item(output.class, 0xFF),
            });
        }
        // Operations, in output order.
        let mut slots = [OperationSlot {
            class: 0,
            field: 0,
            dictionary: 0,
            dictionary_field: 0,
            arity: 0,
        }; 8];
        if output.operations.len() > slots.len() {
            return Err(G3Error::EntranceInvariant);
        }
        for (slot, path) in output.operations.iter().enumerate() {
            slots[slot] =
                self.operation(account, &ctx, &fields, path.field, path.dictionary_field)?;
        }
        let operations = self.vector(account, &slots[..output.operations.len()])?;
        // Every selected projection, before any law is derived from a projection theorem.
        for (index, field) in class.fields.iter().enumerate() {
            if field.disposition == super::census::Disposition::RetainedUnsupported {
                continue;
            }
            let item = profile::item(output.class, index as u64);
            if field.proof {
                self.theorem_shape(account, &ctx, index as u64, field.segment, item)?;
            } else {
                let receiver = ctx.receiver;
                let value = *entry(account, &fields, index, G3Error::EntranceInvariant)?;
                self.definition_projection(
                    account,
                    &ctx,
                    ctx.class,
                    index as u64,
                    field.segment,
                    receiver,
                    value,
                    item,
                )?;
            }
        }
        // Every retained field, identified by its own rule before it is excluded.
        for &field in output.retained {
            let item = profile::item(output.class, field);
            let field_type = *entry(account, &fields, field as usize, G3Error::EntranceInvariant)?;
            self.exclusion(account, &ctx, field as usize, field_type, item)?;
        }
        // Laws, in output order, each derived twice.
        let bytes = (output.laws.len() * size_of::<Law>()) as u64;
        self.hold(account, bytes)?;
        let mut laws = Vec::new();
        if laws.try_reserve_exact(output.laws.len()).is_err() {
            return Err(G3Error::AllocationFailed { bytes });
        }
        for &field in output.laws {
            let item = profile::item(output.class, field);
            let value = *entry(account, &fields, field as usize, G3Error::EntranceInvariant)?;
            let scope = self.scope(
                &ctx,
                Mode::ConstructorField,
                ctx.ctor_name,
                field as u32,
                Environment::ReceiverFields {
                    count: fields.len() as u32,
                },
                ctx.level_param,
            );
            let from_field = self.memoized(account, &scope, item, |this, account| {
                this.law(account, &ctx, value, &operations, equality, item)
            })?;
            let segment = class.fields[field as usize].segment;
            let from_theorem = self.theorem_law(
                account,
                &ctx,
                segment,
                fields.len() as u32,
                &operations,
                equality,
                item,
            )?;
            compare_laws(account, &from_field, &from_theorem)?;
            if from_field.template != from_theorem.template
                || from_field.slots != from_theorem.slots
            {
                return Err(G3Error::LawMismatch { item });
            }
            laws.push(from_field);
        }
        Ok(Core {
            operations,
            laws,
            fields,
            context: ctx,
        })
    }

    /// The operation slot `class#field / D#dictionary_field`: the field's type must be the class
    /// application `D.{u} carrier` of a selected class `D`; the arity is that of `D`'s constructor
    /// field, a total sequence of carrier binders ending in the carrier. `D`'s own projection for
    /// that field is checked too.
    fn operation(
        &mut self,
        account: &mut Account,
        ctx: &Context,
        fields: &[u32],
        field: u64,
        dictionary_field: u64,
    ) -> Result<OperationSlot, G3Error> {
        let item = profile::item(ctx.class_index, field);
        let field_type = *entry(
            account,
            fields,
            field as usize,
            G3Error::FieldOperationMismatch { item },
        )?;
        let m = &mut self.machine;
        let dictionary_type = m.whnf(account, field_type)?;
        let Val::Neutral {
            head: Head::Const { name, levels },
            args,
        } = m.value(account, dictionary_type)?
        else {
            return Err(G3Error::FieldOperationMismatch { item });
        };
        if args.len != 1 {
            return Err(G3Error::FieldOperationMismatch { item });
        }
        let carrier = m.arg(account, args, 0)?;
        if !m.same(account, carrier, ctx.carrier)? {
            return Err(G3Error::FieldOperationMismatch { item });
        }
        if levels.len != 1 {
            return Err(G3Error::UniverseMismatch { item });
        }
        let level = m.level_at(account, levels, 0)?;
        if !m.same_level(account, level, ctx.level)? {
            return Err(G3Error::UniverseMismatch { item });
        }
        account.charge(
            Event::G3TranslateFieldCheck,
            Debit {
                work: 6,
                read: 24,
                compare: 48,
                ..Debit::NONE
            },
        )?;
        let dictionary_index = self
            .classes
            .iter()
            .position(|&class| class == name)
            .ok_or(G3Error::FieldOperationMismatch { item })?;
        let dictionary_class = CLASSES[dictionary_index];
        let operation_field = dictionary_class
            .fields
            .get(dictionary_field as usize)
            .ok_or(G3Error::FieldOperationMismatch { item })?;
        if operation_field.proof {
            return Err(G3Error::FieldOperationMismatch { item });
        }
        let ctor_name = self
            .source()
            .find_str(account, name, CONSTRUCTOR)?
            .ok_or(G3Error::ProfileNameMissing { item })?;
        let ctor = self
            .machine
            .ctor(ctor_name, account)?
            .ok_or(G3Error::TelescopeMismatch { item })?;
        let dictionary = self
            .machine
            .project(account, ctx.class, field, ctx.receiver)?;
        let dictionary_fields =
            self.telescope(account, ctx, ctor, name, ctx.level, dictionary, None, item)?;
        let operation_type = *entry(
            account,
            &dictionary_fields,
            dictionary_field as usize,
            G3Error::FieldOperationMismatch { item },
        )?;
        let arity = self.arity(account, ctx, operation_type, item)?;
        self.definition_projection(
            account,
            ctx,
            name,
            dictionary_field,
            operation_field.segment,
            dictionary,
            operation_type,
            item,
        )?;
        Ok(OperationSlot {
            class: ctx.class,
            field,
            dictionary: name,
            dictionary_field,
            arity,
        })
    }

    /// The number of carrier binders of an operation field type that ends in the carrier.
    fn arity(
        &mut self,
        account: &mut Account,
        ctx: &Context,
        operation_type: u32,
        item: u32,
    ) -> Result<u32, G3Error> {
        let m = &mut self.machine;
        let mut value = operation_type;
        let mut arity = 0_u32;
        loop {
            let normal = m.whnf(account, value)?;
            if !matches!(m.value(account, normal)?, Val::Pi { .. }) {
                if !m.same(account, normal, ctx.carrier)? {
                    return Err(G3Error::ArityMismatch { item });
                }
                return Ok(arity);
            }
            account.charge(
                Event::G3TranslateLawBinder,
                Debit {
                    work: 1,
                    read: size_of::<Val>() as u64,
                    ..Debit::NONE
                },
            )?;
            let domain = m.domain(account, normal)?;
            if !m.same(account, domain, ctx.carrier)? {
                return Err(G3Error::ArityMismatch { item });
            }
            let local = m.fresh(account, domain)?;
            value = m.instantiate(account, normal, local)?;
            arity += 1;
        }
    }

    /// A data-field projection `owner.segment`: a safe definition whose value, applied to the carrier
    /// and `structure`, is exactly `structure`'s field `field`, and whose type, after the same two
    /// binders, is exactly `field_type`.
    #[allow(clippy::too_many_arguments)]
    fn definition_projection(
        &mut self,
        account: &mut Account,
        ctx: &Context,
        owner: u32,
        field: u64,
        segment: &[u8],
        structure: u32,
        field_type: u32,
        item: u32,
    ) -> Result<(), G3Error> {
        let name = self
            .source()
            .find_str(account, owner, segment)?
            .ok_or(G3Error::ProfileNameMissing { item })?;
        let Some(DeclRec::Def {
            ty,
            value,
            level_params,
            ..
        }) = self.machine.record(name, account)?
        else {
            return Err(G3Error::ProjectionMismatch { item });
        };
        if level_params.len != 1 {
            return Err(G3Error::UniverseMismatch { item });
        }
        account.charge(
            Event::G3TranslateFieldCheck,
            Debit {
                work: 1,
                read: size_of::<DeclRec>() as u64,
                ..Debit::NONE
            },
        )?;
        let parameter = first_child(self.source(), account, level_params)?;
        let m = &mut self.machine;
        let substitution = m.bind_level(account, EMPTY, parameter, ctx.level)?;
        let body = m.eval(account, value, EMPTY, substitution)?;
        let body = m.apply(account, body, ctx.carrier)?;
        let body = m.apply(account, body, structure)?;
        let body = m.whnf(account, body)?;
        let expected = m.project(account, owner, field, structure)?;
        let is_field = matches!(
            m.value(account, body)?,
            Val::Neutral {
                head: Head::Proj { type_name, field: f, .. },
                args,
            } if type_name == owner && f == field && args.len == 0
        );
        if !is_field || !m.same(account, body, expected)? {
            return Err(G3Error::ProjectionMismatch { item });
        }
        let advertised = m.eval(account, ty, EMPTY, substitution)?;
        let advertised = pi(m, account, advertised, item)?;
        let domain = m.domain(account, advertised)?;
        if !m.same(account, domain, ctx.carrier_sort)? {
            return Err(G3Error::ProjectionTypeMismatch { item });
        }
        let advertised = m.instantiate(account, advertised, ctx.carrier)?;
        let advertised = pi(m, account, advertised, item)?;
        let domain = m.domain(account, advertised)?;
        let owner_application = application(m, account, owner, ctx.level, ctx.carrier)?;
        if !m.same(account, domain, owner_application)? {
            return Err(G3Error::ProjectionTypeMismatch { item });
        }
        let result = m.instantiate(account, advertised, structure)?;
        if !m.same(account, result, field_type)? {
            return Err(G3Error::ProjectionTypeMismatch { item });
        }
        Ok(())
    }

    /// A theorem projection's proof body is inspected as syntax only: exactly
    /// `fun carrier self => self.field` on this class. It is never evaluated or unfolded.
    fn theorem_shape(
        &mut self,
        account: &mut Account,
        ctx: &Context,
        field: u64,
        segment: &[u8],
        item: u32,
    ) -> Result<(), G3Error> {
        let name = self
            .source()
            .find_str(account, ctx.class, segment)?
            .ok_or(G3Error::ProfileNameMissing { item })?;
        let Some(DeclRec::Thm { value, .. }) = self.machine.record(name, account)? else {
            return Err(G3Error::ProjectionMismatch { item });
        };
        account.charge(
            Event::G3TranslateFieldCheck,
            Debit {
                work: 4,
                read: 4 * size_of::<ExprRec>() as u64,
                ..Debit::NONE
            },
        )?;
        let exprs = self.source().exprs();
        let shape = match exprs[value as usize] {
            ExprRec::Lam { body, .. } => match exprs[body as usize] {
                ExprRec::Lam { body, .. } => match exprs[body as usize] {
                    ExprRec::Proj {
                        type_name,
                        field: f,
                        structure,
                    } => {
                        type_name == ctx.class
                            && f == field
                            && exprs[structure as usize] == ExprRec::BVar(0)
                    }
                    _ => false,
                },
                _ => false,
            },
            _ => false,
        };
        if !shape {
            return Err(G3Error::ProjectionMismatch { item });
        }
        Ok(())
    }

    /// A law from the projection theorem `class.segment`'s declared type: carrier, then the class
    /// receiver, then the law telescope.
    #[allow(clippy::too_many_arguments)]
    fn theorem_law(
        &mut self,
        account: &mut Account,
        ctx: &Context,
        segment: &[u8],
        fields: u32,
        operations: &[OperationSlot],
        equality: u32,
        item: u32,
    ) -> Result<Law, G3Error> {
        let name = self
            .source()
            .find_str(account, ctx.class, segment)?
            .ok_or(G3Error::ProfileNameMissing { item })?;
        let Some(DeclRec::Thm {
            ty, level_params, ..
        }) = self.machine.record(name, account)?
        else {
            return Err(G3Error::ProjectionMismatch { item });
        };
        if level_params.len != 1 {
            return Err(G3Error::UniverseMismatch { item });
        }
        let parameter = first_child(self.source(), account, level_params)?;
        let scope = self.scope(
            ctx,
            Mode::ProjectionTheorem,
            name,
            u32::MAX,
            Environment::ReceiverFields { count: fields },
            parameter,
        );
        self.memoized(account, &scope, item, |this, account| {
            this.theorem_type_law(account, ctx, ty, parameter, operations, equality, item)
        })
    }

    /// The law of a projection theorem's declared type `ty`, its universe parameter bound to the
    /// context's.
    #[allow(clippy::too_many_arguments)]
    fn theorem_type_law(
        &mut self,
        account: &mut Account,
        ctx: &Context,
        ty: u32,
        parameter: u32,
        operations: &[OperationSlot],
        equality: u32,
        item: u32,
    ) -> Result<Law, G3Error> {
        let m = &mut self.machine;
        let substitution = m.bind_level(account, EMPTY, parameter, ctx.level)?;
        let advertised = m.eval(account, ty, EMPTY, substitution)?;
        let advertised = pi(m, account, advertised, item)?;
        let domain = m.domain(account, advertised)?;
        if !m.same(account, domain, ctx.carrier_sort)? {
            return Err(G3Error::UniverseMismatch { item });
        }
        let advertised = m.instantiate(account, advertised, ctx.carrier)?;
        let advertised = pi(m, account, advertised, item)?;
        let domain = m.domain(account, advertised)?;
        if !m.same(account, domain, ctx.class_application)? {
            return Err(G3Error::ReceiverMismatch { item });
        }
        let law = m.instantiate(account, advertised, ctx.receiver)?;
        self.law(account, ctx, law, operations, equality, item)
    }

    // ---- laws and terms ------------------------------------------------------------------------

    /// A law field type: a telescope of carrier variables ending in `Eq.{Succ u} carrier lhs rhs`.
    fn law(
        &mut self,
        account: &mut Account,
        ctx: &Context,
        value: u32,
        operations: &[OperationSlot],
        equality: u32,
        item: u32,
    ) -> Result<Law, G3Error> {
        let mut value = value;
        let mut variables = 0_u32;
        let body = loop {
            let normal = self.machine.whnf(account, value)?;
            if !matches!(self.machine.value(account, normal)?, Val::Pi { .. }) {
                break normal;
            }
            account.charge_external(
                Event::G3TranslateLawBinder,
                Debit {
                    work: 1,
                    read: size_of::<Val>() as u64,
                    ..Debit::NONE
                },
                &[(
                    ExternalBound::TelescopeFields,
                    u64::from(variables) + 1,
                    self.limits.telescope_fields,
                )],
            )?;
            self.peaks.telescope_fields = self.peaks.telescope_fields.max(u64::from(variables) + 1);
            let m = &mut self.machine;
            // Every law variable is an ordinary binder (C159-3): its source mode, read with the Pi,
            // is compared before its domain is opened.
            let mode = m.binder_mode(account, normal)?;
            account.charge(
                Event::G3TranslateLawBinder,
                Debit {
                    work: 1,
                    compare: 2 * size_of::<Binder>() as u64,
                    ..Debit::NONE
                },
            )?;
            if mode != LAW_BINDER_MODE {
                return Err(G3Error::LawShape { item });
            }
            let domain = m.domain(account, normal)?;
            if !m.same(account, domain, ctx.carrier)? {
                return Err(G3Error::LawShape { item });
            }
            let local = m.local(account, Local::Var(variables), ctx.carrier)?;
            value = m.instantiate(account, normal, local)?;
            variables += 1;
        };
        let m = &mut self.machine;
        let Val::Neutral {
            head: Head::Const { name, levels },
            args,
        } = m.value(account, body)?
        else {
            return Err(G3Error::LawShape { item });
        };
        if name != equality || args.len != 3 {
            return Err(G3Error::LawShape { item });
        }
        if levels.len != 1 {
            return Err(G3Error::UniverseMismatch { item });
        }
        let level = m.level_at(account, levels, 0)?;
        if !m.same_level(account, level, ctx.carrier_level)? {
            return Err(G3Error::UniverseMismatch { item });
        }
        let sort = m.arg(account, args, 0)?;
        let left = m.arg(account, args, 1)?;
        let right = m.arg(account, args, 2)?;
        if !m.same(account, sort, ctx.carrier)? {
            return Err(G3Error::LawShape { item });
        }
        // Both sides are typed at the carrier: every application on them is checked against its
        // instantiated argument types, and a definition first unfolded here is body-checked here.
        for side in [left, right] {
            m.check(account, side, ctx.carrier)?;
        }
        self.depth = 0;
        let left = self.term(account, ctx, left, variables, operations, item)?;
        let right = self.term(account, ctx, right, variables, operations, item)?;
        // The template's formal operations are the used slots in ascending slot order.
        let mut used = [false; 8];
        mark(account, &left, &mut used)?;
        mark(account, &right, &mut used)?;
        let mut slots_buffer = [0_u32; 8];
        let mut count = 0;
        for (slot, &is_used) in used.iter().enumerate().take(operations.len()) {
            if is_used {
                slots_buffer[count] = slot as u32;
                count += 1;
            }
        }
        let slots = self.vector(account, &slots_buffer[..count])?;
        let left = renumber(account, &mut self.held, left, &slots)?;
        let right = renumber(account, &mut self.held, right, &slots)?;
        let mut signatures = Vec::new();
        let bytes = (count * size_of::<Signature>()) as u64;
        self.hold(account, bytes)?;
        if signatures.try_reserve_exact(count).is_err() {
            return Err(G3Error::AllocationFailed { bytes });
        }
        for at in 0..slots.len() {
            let slot = *entry(account, &slots, at, G3Error::EntranceInvariant)?;
            let arity = entry(
                account,
                operations,
                slot as usize,
                G3Error::EntranceInvariant,
            )?
            .arity;
            let signature = self.signature(account, arity, item)?;
            signatures.push(signature);
        }
        let template = LawTemplate {
            universe_parameters: 1,
            sorts: self.vector(account, &[Universe::Param(0)])?,
            operations: signatures,
            variables: self.vector(account, zeros(variables, item)?)?,
            left,
            right,
        };
        Ok(Law { template, slots })
    }

    fn signature(
        &mut self,
        account: &mut Account,
        arity: u32,
        item: u32,
    ) -> Result<Signature, G3Error> {
        Ok(Signature {
            arguments: self.vector(account, zeros(arity, item)?)?,
            result: 0,
            convention: Convention::Curried,
        })
    }

    /// Translates a law side: a law variable, or an operation path applied to exactly its arity of
    /// translated arguments. Terms use output slot numbers until `renumber`.
    fn term(
        &mut self,
        account: &mut Account,
        ctx: &Context,
        value: u32,
        variables: u32,
        operations: &[OperationSlot],
        item: u32,
    ) -> Result<Term, G3Error> {
        self.depth += 1;
        let result = account
            .charge_external(
                Event::G3TranslateTerm,
                Debit {
                    work: 1,
                    read: size_of::<Val>() as u64,
                    ..Debit::NONE
                },
                &[(
                    ExternalBound::GeneratedDepth,
                    self.depth,
                    self.limits.generated_depth,
                )],
            )
            .map_err(G3Error::from)
            .and_then(|()| {
                self.peaks.generated_depth = self.peaks.generated_depth.max(self.depth);
                self.term_node(account, ctx, value, variables, operations, item)
            });
        self.depth -= 1;
        result
    }

    fn term_node(
        &mut self,
        account: &mut Account,
        ctx: &Context,
        value: u32,
        variables: u32,
        operations: &[OperationSlot],
        item: u32,
    ) -> Result<Term, G3Error> {
        self.numeral(account, value, item)?;
        let normal = self.machine.whnf(account, value)?;
        match self.machine.value(account, normal)? {
            Val::Neutral {
                head: Head::Local(Local::Var(index)),
                args,
            } if args.len == 0 && index < variables => Ok(Term::Var(index)),
            Val::Neutral {
                head: Head::Proj { .. },
                args,
            } => {
                let slot = self.path(account, ctx, normal, operations, item)?;
                let arity = entry(
                    account,
                    operations,
                    slot as usize,
                    G3Error::EntranceInvariant,
                )?
                .arity;
                if args.len != arity {
                    return Err(G3Error::ArityMismatch { item });
                }
                let bytes = (args.len as usize * size_of::<Term>()) as u64;
                self.hold(account, bytes)?;
                let mut arguments = Vec::new();
                if arguments.try_reserve_exact(args.len as usize).is_err() {
                    return Err(G3Error::AllocationFailed { bytes });
                }
                for offset in 0..args.len {
                    let argument = self.machine.arg(account, args, offset)?;
                    arguments.push(self.term(account, ctx, argument, variables, operations, item)?);
                }
                Ok(Term::App(slot, arguments))
            }
            _ => Err(G3Error::UnsupportedTerm { value: normal }),
        }
    }

    /// Before a side is reduced: an `OfNat.ofNat` application must have exactly its three arguments,
    /// and its numeral index must be exactly the literal `1` (each read charged before it).
    fn numeral(&mut self, account: &mut Account, value: u32, item: u32) -> Result<(), G3Error> {
        let m = &mut self.machine;
        let Val::Neutral {
            head: Head::Const { name, .. },
            args,
        } = m.value(account, value)?
        else {
            return Ok(());
        };
        if name != self.of_nat || self.of_nat == EMPTY {
            return Ok(());
        }
        if args.len != 3 {
            return Err(G3Error::LawShape { item });
        }
        let index = m.arg(account, args, 1)?;
        let index = m.whnf(account, index)?;
        let Val::Nat(text) = m.value(account, index)? else {
            return Err(G3Error::LawShape { item });
        };
        account.charge(
            Event::G3TranslateFieldCheck,
            Debit {
                work: 1,
                read: u64::from(text.len),
                compare: u64::from(text.len) + OF_NAT_INDEX.len() as u64,
                ..Debit::NONE
            },
        )?;
        if self.source().text(text) != OF_NAT_INDEX {
            return Err(G3Error::LawShape { item });
        }
        Ok(())
    }

    /// The output slot of a stuck operation path `receiver.field.dictionary_field`, rooted at this
    /// context's receiver (`receiver_path`, then `slot_of`); a path with no slot is `UnsupportedTerm`.
    fn path(
        &mut self,
        account: &mut Account,
        ctx: &Context,
        value: u32,
        operations: &[OperationSlot],
        item: u32,
    ) -> Result<u32, G3Error> {
        let path = receiver_path(
            &self.machine,
            account,
            self.limits.receiver_path,
            &mut self.peaks.receiver_path,
            value,
            Local::Receiver(ctx.token),
            item,
        )?;
        slot_of(account, operations, path)?.ok_or(G3Error::UnsupportedTerm { value })
    }

    // ---- helpers -------------------------------------------------------------------------------

    fn helpers(
        &mut self,
        account: &mut Account,
        source_core: &Core,
        equality: u32,
    ) -> Result<Vec<HelperPath>, G3Error> {
        let mut total = 0;
        for &target in &HELPER_TARGETS {
            total += CLASSES[target].fields.len();
        }
        // Each path is written under its own charge in `helper`, so only the capacity is reserved
        // here (B128-5).
        let bytes = (total * size_of::<HelperPath>()) as u64;
        self.capacity(account, bytes)?;
        let mut paths = Vec::new();
        if paths.try_reserve_exact(total).is_err() {
            return Err(G3Error::AllocationFailed { bytes });
        }
        for (helper, path) in HELPERS.iter().enumerate() {
            self.helper(
                account,
                source_core,
                helper,
                path,
                HELPER_TARGETS[helper],
                equality,
                &mut paths,
            )?;
        }
        if paths.len() != total {
            return Err(G3Error::EntranceInvariant);
        }
        Ok(paths)
    }

    #[allow(clippy::too_many_arguments)]
    fn helper(
        &mut self,
        account: &mut Account,
        source_core: &Core,
        helper: usize,
        path: &[&[u8]],
        target: usize,
        equality: u32,
        paths: &mut Vec<HelperPath>,
    ) -> Result<(), G3Error> {
        account.charge(
            Event::G3TranslateFieldCheck,
            Debit {
                work: 1,
                read: size_of::<Context>() as u64,
                ..Debit::NONE
            },
        )?;
        let ctx = source_core.context;
        let item = profile::helper_item(helper, 0xFF);
        let name = self
            .source()
            .find_path(account, path)?
            .ok_or(G3Error::ProfileNameMissing { item })?;
        let Some(DeclRec::Def {
            ty,
            value,
            level_params,
            safety,
            hints,
            ..
        }) = self.machine.record(name, account)?
        else {
            return Err(G3Error::HelperMismatch { item });
        };
        // A selected helper's body is interpreted only as a safe, non-opaque definition (C159-1):
        // its safety and reducibility hints, compared complete on both sides, before any use.
        account.charge(
            Event::G3TranslateHelperCheck,
            Debit {
                work: 1,
                compare: 2 * (size_of::<Safety>() + size_of::<Hints>()) as u64,
                ..Debit::NONE
            },
        )?;
        if safety != Safety::Safe || hints == Hints::Opaque {
            return Err(G3Error::HelperMismatch { item });
        }
        if level_params.len != 1 {
            return Err(G3Error::UniverseMismatch { item });
        }
        let target_class = self.classes[target];
        let target_ctor_name = self
            .source()
            .find_str(account, target_class, CONSTRUCTOR)?
            .ok_or(G3Error::ProfileNameMissing { item })?;
        let target_ctor = self
            .machine
            .ctor(target_ctor_name, account)?
            .ok_or(G3Error::HelperMismatch { item })?;
        account.charge(
            Event::G3TranslateHelperCheck,
            Debit {
                work: 1,
                read: size_of::<DeclRec>() as u64,
                ..Debit::NONE
            },
        )?;
        let parameter = first_child(self.source(), account, level_params)?;
        // Type: forall carrier, forall self : Monoid carrier, Target carrier.
        let m = &mut self.machine;
        let substitution = m.bind_level(account, EMPTY, parameter, ctx.level)?;
        let advertised = m.eval(account, ty, EMPTY, substitution)?;
        let advertised = pi(m, account, advertised, item)?;
        let domain = m.domain(account, advertised)?;
        if !m.same(account, domain, ctx.carrier_sort)? {
            return Err(G3Error::HelperMismatch { item });
        }
        let advertised = m.instantiate(account, advertised, ctx.carrier)?;
        let advertised = pi(m, account, advertised, item)?;
        let domain = m.domain(account, advertised)?;
        if !m.same(account, domain, ctx.class_application)? {
            return Err(G3Error::ReceiverMismatch { item });
        }
        let result = m.instantiate(account, advertised, ctx.receiver)?;
        let expected = application(m, account, target_class, ctx.level, ctx.carrier)?;
        if !m.same(account, result, expected)? {
            return Err(G3Error::HelperMismatch { item });
        }
        // Value: the target constructor applied to the carrier and every field argument.
        let body = m.eval(account, value, EMPTY, substitution)?;
        let body = m.apply(account, body, ctx.carrier)?;
        let body = m.apply(account, body, ctx.receiver)?;
        let body = m.whnf(account, body)?;
        let Val::Neutral {
            head: Head::Const { name: head, levels },
            args,
        } = m.value(account, body)?
        else {
            return Err(G3Error::HelperMismatch { item });
        };
        let field_count = CLASSES[target].fields.len();
        if head != target_ctor_name
            || u64::from(args.len) != target_ctor.num_params + target_ctor.num_fields
            || target_ctor.num_fields as usize != field_count
        {
            return Err(G3Error::HelperMismatch { item });
        }
        if levels.len != 1 {
            return Err(G3Error::UniverseMismatch { item });
        }
        let level = m.level_at(account, levels, 0)?;
        if !m.same_level(account, level, ctx.level)? {
            return Err(G3Error::UniverseMismatch { item });
        }
        let carrier = m.arg(account, args, 0)?;
        if !m.same(account, carrier, ctx.carrier)? {
            return Err(G3Error::HelperMismatch { item });
        }
        let mut arguments = [0_u32; 8];
        if field_count > arguments.len() {
            return Err(G3Error::EntranceInvariant);
        }
        for (field, argument) in arguments.iter_mut().enumerate().take(field_count) {
            *argument = self.machine.arg(account, args, 1 + field as u32)?;
        }
        let arguments = &arguments[..field_count];
        let target_ctx = Context {
            class_index: target,
            class: target_class,
            ctor: target_ctor,
            ctor_name: target_ctor_name,
            ..ctx
        };
        let target_fields = self.telescope(
            account,
            &target_ctx,
            target_ctor,
            target_class,
            ctx.level,
            ctx.receiver,
            Some(arguments),
            item,
        )?;
        // The telescope checked the target constructor's single universe parameter; the memo scope
        // of its law arguments names it.
        let target_parameter = first_child(self.source(), account, target_ctor.level_params)?;
        let source_output = &OUTPUTS[HELPER_SOURCE];
        let source_class = CLASSES[source_output.class];
        for (field, &argument) in arguments.iter().enumerate() {
            let item = profile::helper_item(helper, field as u64);
            let target_type = *entry(
                account,
                &target_fields,
                field,
                G3Error::TelescopeMismatch { item },
            )?;
            let destination = if !CLASSES[target].fields[field].proof {
                // A dictionary: exactly a field of the Monoid receiver, of the same type.
                let m = &mut self.machine;
                let normal = m.whnf(account, argument)?;
                let Val::Neutral {
                    head:
                        Head::Proj {
                            type_name,
                            field: source_field,
                            structure,
                        },
                    args,
                } = m.value(account, normal)?
                else {
                    return Err(G3Error::ReceiverMismatch { item });
                };
                let root = m.value(account, structure)?;
                // The argument count and owner (4 + 4 each), and the structure value against this
                // context's receiver complete on both sides (2|Val|), before they are compared.
                account.charge(
                    Event::G3TranslateHelperCheck,
                    Debit {
                        work: 1,
                        compare: 16 + 2 * size_of::<Val>() as u64,
                        ..Debit::NONE
                    },
                )?;
                let receiver = Val::Neutral {
                    head: Head::Local(Local::Receiver(ctx.token)),
                    args: super::source::Span::default(),
                };
                if args.len != 0 || type_name != ctx.class || root != receiver {
                    return Err(G3Error::ReceiverMismatch { item });
                }
                account.charge(
                    Event::G3TranslateHelperCheck,
                    Debit {
                        work: 1,
                        read: 4,
                        ..Debit::NONE
                    },
                )?;
                let source_type = *source_core
                    .fields
                    .get(source_field as usize)
                    .ok_or(G3Error::FieldOperationMismatch { item })?;
                if source_class.fields[source_field as usize].proof
                    || !m.same(account, target_type, source_type)?
                {
                    return Err(G3Error::FieldOperationMismatch { item });
                }
                Destination::Dictionary { source_field }
            } else {
                // A proof: the Monoid projection theorem of one output law, on this receiver.
                let m = &mut self.machine;
                let normal = m.whnf(account, argument)?;
                let Val::Neutral {
                    head: Head::Const { name: theorem, .. },
                    args,
                } = m.value(account, normal)?
                else {
                    return Err(G3Error::HelperMismatch { item });
                };
                if args.len != 2 {
                    return Err(G3Error::ReceiverMismatch { item });
                }
                let carrier = m.arg(account, args, 0)?;
                let receiver = m.arg(account, args, 1)?;
                if !m.same(account, carrier, ctx.carrier)?
                    || !m.same(account, receiver, ctx.receiver)?
                {
                    return Err(G3Error::ReceiverMismatch { item });
                }
                let mut found = None;
                for (slot, &law_field) in source_output.laws.iter().enumerate() {
                    let segment = source_class.fields[law_field as usize].segment;
                    let projection = self
                        .source()
                        .find_str(account, ctx.class, segment)?
                        .ok_or(G3Error::ProfileNameMissing { item })?;
                    if projection == theorem {
                        found = Some((law_field, slot as u32));
                    }
                }
                let (source_field, slot) = found.ok_or(G3Error::HelperMismatch { item })?;
                let scope = self.scope(
                    &ctx,
                    Mode::HelperTarget,
                    target_ctor_name,
                    field as u32,
                    Environment::HelperArguments {
                        helper: name,
                        count: field_count as u32,
                    },
                    target_parameter,
                );
                let operations = &source_core.operations;
                let law = self.memoized(account, &scope, item, |this, account| {
                    this.law(account, &ctx, target_type, operations, equality, item)
                })?;
                let expected = entry(
                    account,
                    &source_core.laws,
                    slot as usize,
                    G3Error::EntranceInvariant,
                )?;
                compare_laws(account, &law, expected)?;
                if law.template != expected.template || law.slots != expected.slots {
                    return Err(G3Error::LawBindingMismatch { item });
                }
                Destination::Law { source_field, slot }
            };
            // The argument itself, with its own universe arguments, is typed against the target
            // field: a theorem occurrence's complete instantiated type, a dictionary's class.
            match self.machine.check(account, argument, target_type) {
                Ok(()) => {}
                Err(G3Error::TypeMismatch { .. }) => {
                    return Err(match destination {
                        Destination::Dictionary { .. } => G3Error::FieldOperationMismatch { item },
                        Destination::Law { .. } => G3Error::LawBindingMismatch { item },
                    });
                }
                Err(error) => return Err(error),
            }
            account.charge(
                Event::G3TranslateWrite,
                Debit {
                    work: 1,
                    output: size_of::<HelperPath>() as u64,
                    ..Debit::NONE
                },
            )?;
            if paths.len() == paths.capacity() {
                return Err(G3Error::EntranceInvariant);
            }
            paths.push(HelperPath {
                helper: helper as u32,
                field: field as u64,
                destination,
            });
        }
        Ok(())
    }

    // ---- emission ------------------------------------------------------------------------------

    fn emit(
        &mut self,
        account: &mut Account,
        cores: [Core; 2],
        paths: Vec<HelperPath>,
    ) -> Result<Extraction, G3Error> {
        let bytes = (2 * size_of::<FormedStructure>()) as u64;
        self.hold(account, bytes)?;
        let mut formed: Vec<FormedStructure> = Vec::new();
        if formed.try_reserve_exact(2).is_err() {
            return Err(G3Error::AllocationFailed { bytes });
        }
        let mut pool = ContentPool::with_capacity(account, 10)?;
        match self.emit_into(account, &mut pool, &mut formed, cores) {
            Ok(Emitted {
                receipts,
                declarations,
                declaration_receipts,
                templates,
                evidence,
            }) => {
                let [sg, mon]: [FormedStructure; 2] = match formed.try_into() {
                    Ok(pair) => pair,
                    Err(unpaired) => {
                        for structure in unpaired {
                            structure.release(account);
                        }
                        pool.release(account);
                        return Err(G3Error::EntranceInvariant);
                    }
                };
                // The template-key vectors, the evidence vectors, the helper paths and the binders
                // stay with the result; they were held at exactly their lengths.
                let binders = std::mem::take(&mut self.binders);
                let kept = templates
                    .iter()
                    .map(|keys| (keys.len() * size_of::<Key>()) as u64)
                    .sum::<u64>()
                    + evidence
                        .iter()
                        .map(|evidence| {
                            (evidence.operations.len() * size_of::<OperationSlot>()
                                + evidence.laws.len() * size_of::<LawEvidence>())
                                as u64
                        })
                        .sum::<u64>()
                    + (paths.len() * size_of::<HelperPath>()) as u64
                    + binders
                        .iter()
                        .map(|binders| (binders.len() * size_of::<(u32, Binder)>()) as u64)
                        .sum::<u64>();
                self.held -= kept;
                Ok(Extraction {
                    pool,
                    structures: [sg, mon],
                    receipts,
                    declarations,
                    declaration_receipts,
                    templates,
                    paths,
                    evidence,
                    binders,
                    steps: 0,
                    generated: 0,
                    peaks: Peaks::default(),
                    footprint: kept,
                })
            }
            Err(error) => {
                for structure in formed {
                    structure.release(account);
                }
                pool.release(account);
                Err(error)
            }
        }
    }

    fn emit_into(
        &mut self,
        account: &mut Account,
        pool: &mut ContentPool,
        formed: &mut Vec<FormedStructure>,
        cores: [Core; 2],
    ) -> Result<Emitted, G3Error> {
        let sort = Template::Sort(SortTemplate {
            universe_parameters: 1,
            universe: Universe::Param(0),
        });
        let sort_key = intern_template(pool, &sort, account)?;
        // The four two-entry result vectors, each held at exactly its length before it is filled.
        let mut receipts = Vec::new();
        let mut declarations = Vec::new();
        let mut declaration_receipts = Vec::new();
        let mut templates = Vec::new();
        let mut evidence = Vec::new();
        let bytes = (2
            * (size_of::<Receipt>()
                + size_of::<Key>()
                + size_of::<DeclarationReceipt>()
                + size_of::<Vec<Key>>()
                + size_of::<Evidence>())) as u64;
        self.hold(account, bytes)?;
        if receipts.try_reserve_exact(2).is_err()
            || declarations.try_reserve_exact(2).is_err()
            || declaration_receipts.try_reserve_exact(2).is_err()
            || templates.try_reserve_exact(2).is_err()
            || evidence.try_reserve_exact(2).is_err()
        {
            return Err(G3Error::AllocationFailed { bytes });
        }
        for (output, core) in cores.into_iter().enumerate() {
            let Core {
                operations,
                laws,
                context,
                ..
            } = core;
            // The derived evidence of each law: its profile field and its variable count. Its
            // capacity is reserved without a write; each entry's write is priced at its push.
            let bytes = (laws.len() * size_of::<LawEvidence>()) as u64;
            self.capacity(account, bytes)?;
            let mut law_evidence = Vec::new();
            if law_evidence.try_reserve_exact(laws.len()).is_err() {
                return Err(G3Error::AllocationFailed { bytes });
            }
            for (slot, law) in laws.iter().enumerate() {
                let field = *entry(
                    account,
                    OUTPUTS[output].laws,
                    slot,
                    G3Error::EntranceInvariant,
                )?;
                account.charge(
                    Event::G3TranslateWrite,
                    Debit {
                        work: 1,
                        read: size_of::<Law>() as u64,
                        output: size_of::<LawEvidence>() as u64,
                        ..Debit::NONE
                    },
                )?;
                law_evidence.push(LawEvidence {
                    field,
                    variables: law.template.variables.len() as u32,
                });
            }
            let count = 1 + operations.len() + laws.len();
            let bytes = (count * size_of::<Key>()) as u64;
            self.hold(account, bytes)?;
            let mut keys = Vec::new();
            if keys.try_reserve_exact(count).is_err() {
                return Err(G3Error::AllocationFailed { bytes });
            }
            keys.push(sort_key);
            let mut operation_occurrences = Vec::new();
            let bytes = (operations.len() * size_of::<OperationOccurrence>()) as u64;
            self.hold(account, bytes)?;
            if operation_occurrences
                .try_reserve_exact(operations.len())
                .is_err()
            {
                return Err(G3Error::AllocationFailed { bytes });
            }
            for operation in &operations {
                account.charge(
                    Event::G3TranslateFieldCheck,
                    Debit {
                        work: 1,
                        read: size_of::<OperationSlot>() as u64,
                        ..Debit::NONE
                    },
                )?;
                let template = Template::Operation(OperationTemplate {
                    universe_parameters: 1,
                    sorts: self.vector(account, &[Universe::Param(0)])?,
                    signature: self.signature(
                        account,
                        operation.arity,
                        profile::item(context.class_index, operation.field),
                    )?,
                });
                let key = intern_template(pool, &template, account)?;
                keys.push(key);
                operation_occurrences.push(OperationOccurrence {
                    template: key,
                    universes: self.vector(account, &[Universe::Param(0)])?,
                    sorts: self.vector(account, &[0_u32])?,
                });
            }
            let mut law_occurrences = Vec::new();
            let bytes = (laws.len() * size_of::<LawOccurrence>()) as u64;
            self.hold(account, bytes)?;
            if law_occurrences.try_reserve_exact(laws.len()).is_err() {
                return Err(G3Error::AllocationFailed { bytes });
            }
            // Every law is moved out of its vector: those reads are paid before the first.
            for law in take_laws(account, laws)? {
                let Law { template, slots } = law;
                let key = intern_template(pool, &Template::Law(template), account)?;
                keys.push(key);
                law_occurrences.push(LawOccurrence {
                    template: key,
                    universes: self.vector(account, &[Universe::Param(0)])?,
                    sorts: self.vector(account, &[0_u32])?,
                    operations: slots,
                });
            }
            let sort_occurrence = SortOccurrence {
                template: sort_key,
                universes: self.vector(account, &[Universe::Param(0)])?,
            };
            let bytes = size_of::<SortOccurrence>() as u64;
            self.hold(account, bytes)?;
            let mut sorts = Vec::new();
            if sorts.try_reserve_exact(1).is_err() {
                return Err(G3Error::AllocationFailed { bytes });
            }
            sorts.push(sort_occurrence);
            let structure = Structure {
                universe_parameters: 1,
                sorts,
                operations: operation_occurrences,
                laws: law_occurrences,
            };
            let structure_key = {
                let made = form_structure(pool, &structure, account)?;
                let key = made.key();
                formed.push(made);
                key
            };
            let receipt = reconstruct_structure(pool, &formed[formed.len() - 1], account)?;
            if receipt.key() != structure_key {
                return Err(G3Error::EntranceInvariant);
            }
            let name = self.name(account, context.class)?;
            let declaration = Declaration {
                source: self.source().anchor(),
                name,
                structure: structure_key,
            };
            let key = declare(pool, &declaration, account)?;
            let bytes = self.source().bytes();
            let declaration_receipt = reconstruct_declaration(pool, key, bytes, account)?;
            declaration_receipt.require(key, structure_key)?;
            receipts.push(receipt);
            declarations.push(key);
            declaration_receipts.push(declaration_receipt);
            templates.push(keys);
            evidence.push(Evidence {
                class: context.class,
                fields: context.ctor.num_fields,
                operations,
                laws: law_evidence,
            });
        }
        let receipts: [Receipt; 2] = receipts
            .try_into()
            .map_err(|_| G3Error::EntranceInvariant)?;
        let declarations: [Key; 2] = declarations
            .try_into()
            .map_err(|_| G3Error::EntranceInvariant)?;
        let declaration_receipts: [DeclarationReceipt; 2] = declaration_receipts
            .try_into()
            .map_err(|_| G3Error::EntranceInvariant)?;
        let templates: [Vec<Key>; 2] = templates
            .try_into()
            .map_err(|_| G3Error::EntranceInvariant)?;
        let evidence: [Evidence; 2] = evidence
            .try_into()
            .map_err(|_| G3Error::EntranceInvariant)?;
        Ok(Emitted {
            receipts,
            declarations,
            declaration_receipts,
            templates,
            evidence,
        })
    }

    /// The exact structured name of a declared constant: one segment per name entry, text or number.
    fn name(&mut self, account: &mut Account, name: u32) -> Result<Name, G3Error> {
        let mut count = 0;
        let mut at = name;
        loop {
            account.charge(
                Event::G3TranslateFieldCheck,
                Debit {
                    work: 1,
                    read: size_of::<NameRec>() as u64,
                    ..Debit::NONE
                },
            )?;
            match self.source().names()[at as usize] {
                NameRec::Str { pre, .. } | NameRec::Num { pre, .. } => {
                    count += 1;
                    at = pre;
                }
                NameRec::Anonymous => break,
            }
        }
        let bytes = (count * size_of::<NameSegment>()) as u64;
        self.hold(account, bytes)?;
        let mut segments: Vec<NameSegment> = Vec::new();
        if segments.try_reserve_exact(count).is_err() {
            return Err(G3Error::AllocationFailed { bytes });
        }
        let mut at = name;
        for _ in 0..count {
            account.charge(
                Event::G3TranslateFieldCheck,
                Debit {
                    work: 1,
                    read: size_of::<NameRec>() as u64,
                    ..Debit::NONE
                },
            )?;
            let entry = self.source().names()[at as usize];
            let segment = match entry {
                NameRec::Str { pre, text } => {
                    // The text is validated, then copied: two reads.
                    account.charge(
                        Event::G3TranslateFieldCheck,
                        Debit {
                            work: 1,
                            read: 2 * u64::from(text.len),
                            ..Debit::NONE
                        },
                    )?;
                    self.hold(account, u64::from(text.len))?;
                    let text = self.source().text(text);
                    at = pre;
                    let text = std::str::from_utf8(text).map_err(|_| G3Error::EntranceInvariant)?;
                    NameSegment::Text(text.to_owned())
                }
                NameRec::Num { pre, value } => {
                    at = pre;
                    NameSegment::Number(value)
                }
                NameRec::Anonymous => return Err(G3Error::EntranceInvariant),
            };
            segments.push(segment);
        }
        segments.reverse();
        Ok(Name { segments })
    }
}

/// What emission hands back to `emit`.
struct Emitted {
    receipts: [Receipt; 2],
    declarations: [Key; 2],
    declaration_receipts: [DeclarationReceipt; 2],
    templates: [Vec<Key>; 2],
    evidence: [Evidence; 2],
}

/// The class application `class.{level} carrier`.
fn application(
    machine: &mut Machine<'_, '_>,
    account: &mut Account,
    class: u32,
    level: u32,
    carrier: u32,
) -> Result<u32, G3Error> {
    let levels = machine.level_span(account, &[level])?;
    let head = machine.make(
        account,
        Val::Neutral {
            head: Head::Const {
                name: class,
                levels,
            },
            args: super::source::Span::default(),
        },
    )?;
    machine.apply(account, head, carrier)
}

/// The weak-head normal form of a telescope, which must be a Pi.
fn pi(
    machine: &mut Machine<'_, '_>,
    account: &mut Account,
    value: u32,
    item: u32,
) -> Result<u32, G3Error> {
    let normal = machine.whnf(account, value)?;
    if matches!(machine.value(account, normal)?, Val::Pi { .. }) {
        Ok(normal)
    } else {
        Err(G3Error::TelescopeMismatch { item })
    }
}

/// Reads a constructor type's leading binders, carrier first, and compares each one's mode with
/// `modes[i].0` (each binder `G3TranslateTelescope`: W 1, R |ExprRec|, C 2|Binder|, before it). A
/// missing binder or another mode refuses `ProfileSchemaMismatch` at `modes[i].1`. When `kept` is
/// given, each binder's name hint and mode is written into it (W 1, O |(u32, Binder)|, before the
/// write), within the capacity the caller reserved (B125-2: the reservation writes nothing).
pub(super) fn constructor_binders(
    source: &CheckedSource<'_>,
    account: &mut Account,
    ty: u32,
    modes: &[(Binder, u32)],
    mut kept: Option<&mut Vec<(u32, Binder)>>,
) -> Result<(), G3Error> {
    let mut expr = ty;
    for &(expected, item) in modes {
        account.charge(
            Event::G3TranslateTelescope,
            Debit {
                work: 1,
                read: size_of::<ExprRec>() as u64,
                compare: 2 * size_of::<Binder>() as u64,
                ..Debit::NONE
            },
        )?;
        let ExprRec::Pi {
            name, info, body, ..
        } = source.exprs()[expr as usize]
        else {
            return Err(G3Error::ProfileSchemaMismatch { item });
        };
        if info != expected {
            return Err(G3Error::ProfileSchemaMismatch { item });
        }
        if let Some(kept) = kept.as_mut() {
            if kept.len() == kept.capacity() {
                return Err(G3Error::EntranceInvariant);
            }
            account.charge(
                Event::G3TranslateTelescope,
                Debit {
                    work: 1,
                    output: size_of::<(u32, Binder)>() as u64,
                    ..Debit::NONE
                },
            )?;
            kept.push((name, info));
        }
        expr = body;
    }
    Ok(())
}

/// The single constructor member of a declaring block, `ctors` (C162-1): its record, read with its
/// layout, must be the selected constructor `ctor` field for field, with constructor index 0. Every
/// compared field is priced complete on both sides before the comparison (`G3TranslateFieldCheck`:
/// W 1, R |CtorRec|, C 90: name, inductive and type 4 + 4 each; index, parameter and field counts
/// 8 + 8 each; universe-parameter span 8 + 8; the unsafe flag 1 + 1). A block holding another
/// constructor refuses `ProfileSchemaMismatch` at `item`, so a correct name and payload elsewhere in
/// the export do not stand in for the block's own member.
pub(super) fn block_member(
    source: &CheckedSource<'_>,
    account: &mut Account,
    ctors: super::source::Span,
    ctor: &CtorInfo,
    item: u32,
) -> Result<(), G3Error> {
    if ctors.len != 1 {
        return Err(G3Error::ProfileSchemaMismatch { item });
    }
    account.charge(
        Event::G3TranslateFieldCheck,
        Debit {
            work: 1,
            read: size_of::<CtorRec>() as u64,
            compare: 3 * 8 + 3 * 16 + 16 + 2,
            ..Debit::NONE
        },
    )?;
    let member = source.ctors()[ctors.start as usize];
    if member.name != ctor.name
        || member.induct != ctor.induct
        || member.ty != ctor.ty
        || member.cidx != 0
        || member.num_params != ctor.num_params
        || member.num_fields != ctor.num_fields
        || member.level_params != ctor.level_params
        || member.is_unsafe != ctor.is_unsafe
    {
        return Err(G3Error::ProfileSchemaMismatch { item });
    }
    Ok(())
}

/// A constant with no universe argument, as a value; `EMPTY` (an absent name) stays `EMPTY`.
fn constant(
    machine: &mut Machine<'_, '_>,
    account: &mut Account,
    name: u32,
) -> Result<u32, G3Error> {
    if name == EMPTY {
        return Ok(EMPTY);
    }
    machine.make(
        account,
        Val::Neutral {
            head: Head::Const {
                name,
                levels: super::source::Span::default(),
            },
            args: super::source::Span::default(),
        },
    )
}

/// Opens ordinary binders of exactly `domains` from `value` (the carrier, or `nat`, which refuses
/// when `EMPTY`), each with a fresh local of its domain, and returns the body after them. Each
/// binder's mode is compared with `LAW_BINDER_MODE` under its own charge (`G3TranslateFieldCheck`:
/// W 1, C 2|Binder|) before the comparison. Anything else refuses `ProfileSchemaMismatch` at `item`.
fn binders_of(
    machine: &mut Machine<'_, '_>,
    account: &mut Account,
    value: u32,
    domains: &[Domain],
    carrier: u32,
    nat: u32,
    item: u32,
) -> Result<u32, G3Error> {
    let mut value = value;
    for &domain in domains {
        let normal = machine.whnf(account, value)?;
        if !matches!(machine.value(account, normal)?, Val::Pi { .. }) {
            return Err(G3Error::ProfileSchemaMismatch { item });
        }
        let mode = machine.binder_mode(account, normal)?;
        account.charge(
            Event::G3TranslateFieldCheck,
            Debit {
                work: 1,
                compare: 2 * size_of::<Binder>() as u64,
                ..Debit::NONE
            },
        )?;
        if mode != LAW_BINDER_MODE {
            return Err(G3Error::ProfileSchemaMismatch { item });
        }
        let found = machine.domain(account, normal)?;
        let expected = match domain {
            Domain::Carrier => carrier,
            Domain::Nat => nat,
        };
        if expected == EMPTY || !machine.same(account, found, expected)? {
            return Err(G3Error::ProfileSchemaMismatch { item });
        }
        let local = machine.fresh(account, found)?;
        value = machine.instantiate(account, normal, local)?;
    }
    Ok(value)
}

/// The carrier's checked equality `Eq.{Succ u} carrier lhs rhs`, with both sides typed at the carrier
/// (a type error is the evaluator's `TypeMismatch`); any other shape refuses
/// `ProfileSchemaMismatch` at `item`.
fn equation(
    machine: &mut Machine<'_, '_>,
    account: &mut Account,
    body: u32,
    equality: u32,
    ctx: &Context,
    item: u32,
) -> Result<(), G3Error> {
    let normal = machine.whnf(account, body)?;
    let Val::Neutral {
        head: Head::Const { name, levels },
        args,
    } = machine.value(account, normal)?
    else {
        return Err(G3Error::ProfileSchemaMismatch { item });
    };
    // The head's name, argument count and universe count (4 + 4 each).
    account.charge(
        Event::G3TranslateFieldCheck,
        Debit {
            work: 1,
            compare: 3 * 8,
            ..Debit::NONE
        },
    )?;
    if name != equality || args.len != 3 || levels.len != 1 {
        return Err(G3Error::ProfileSchemaMismatch { item });
    }
    let level = machine.level_at(account, levels, 0)?;
    if !machine.same_level(account, level, ctx.carrier_level)? {
        return Err(G3Error::ProfileSchemaMismatch { item });
    }
    let sort = machine.arg(account, args, 0)?;
    if !machine.same(account, sort, ctx.carrier)? {
        return Err(G3Error::ProfileSchemaMismatch { item });
    }
    for at in [1, 2] {
        let side = machine.arg(account, args, at)?;
        machine.check(account, side, ctx.carrier)?;
    }
    Ok(())
}

/// Classifies a stuck operation path `root.field.dictionary_field` (C159-5, B115-3): each element
/// is read (`G3TranslateTerm`: W 1, R |Val|, bounded by `G3Limits::receiver_path` at `bound`,
/// raising `peak`), the root's local is compared with this context's receiver complete on both
/// sides (`G3TranslateTerm`: W 1, C 2|Local|), and the path must have a profile path's length. A
/// root other than `receiver` is `ReceiverMismatch` at `item`.
#[allow(clippy::too_many_arguments)]
pub(super) fn receiver_path(
    machine: &Machine<'_, '_>,
    account: &mut Account,
    bound: u64,
    peak: &mut u64,
    value: u32,
    receiver: Local,
    item: u32,
) -> Result<[(u32, u64); 2], G3Error> {
    let mut elements = [(0_u32, 0_u64); 2];
    let mut length = 0_u64;
    let mut current = value;
    let root = loop {
        match machine.value(account, current)? {
            Val::Neutral {
                head:
                    Head::Proj {
                        type_name,
                        field,
                        structure,
                    },
                args,
            } if length == 0 || args.len == 0 => {
                length += 1;
                account.charge_external(
                    Event::G3TranslateTerm,
                    Debit {
                        work: 1,
                        read: size_of::<Val>() as u64,
                        ..Debit::NONE
                    },
                    &[(ExternalBound::ReceiverPath, length, bound)],
                )?;
                *peak = (*peak).max(length);
                if length as usize > elements.len() {
                    return Err(G3Error::UnsupportedTerm { value });
                }
                elements[elements.len() - length as usize] = (type_name, field);
                current = structure;
            }
            Val::Neutral {
                head: Head::Local(local),
                args,
            } if args.len == 0 => break local,
            _ => return Err(G3Error::ReceiverMismatch { item }),
        }
    };
    account.charge(
        Event::G3TranslateTerm,
        Debit {
            work: 1,
            compare: 2 * size_of::<Local>() as u64,
            ..Debit::NONE
        },
    )?;
    if root != receiver {
        return Err(G3Error::ReceiverMismatch { item });
    }
    if length as usize != elements.len() {
        return Err(G3Error::UnsupportedTerm { value });
    }
    Ok(elements)
}

/// The output slot of a classified path (B115-3): each candidate is read whole (R |OperationSlot|)
/// and its four key fields (4 + 8 + 4 + 8 bytes) compared with the path's, complete on both sides
/// (C 48), before the comparison (`G3TranslateTerm`: W 1 each); the search stops at the match.
pub(super) fn slot_of(
    account: &mut Account,
    operations: &[OperationSlot],
    path: [(u32, u64); 2],
) -> Result<Option<u32>, G3Error> {
    let [(class, field), (dictionary, dictionary_field)] = path;
    for (slot, candidate) in operations.iter().enumerate() {
        account.charge(
            Event::G3TranslateTerm,
            Debit {
                work: 1,
                read: size_of::<OperationSlot>() as u64,
                compare: 2 * (4 + 8 + 4 + 8),
                ..Debit::NONE
            },
        )?;
        if candidate.class == class
            && candidate.field == field
            && candidate.dictionary == dictionary
            && candidate.dictionary_field == dictionary_field
        {
            return Ok(Some(slot as u32));
        }
    }
    Ok(None)
}

/// Rewrites output slot numbers into the template's formal operation positions (B115-3): each node
/// is read and rewritten (`G3TranslateWrite`: W 1, R and O |Term|). An application finds its slot
/// by probing the slot list in order, each probe reading one entry and comparing it complete with
/// the slot (`G3TranslateFieldCheck`: W 1, R 4, C 8) before the comparison; a slot not found refuses
/// after every probe. It then reserves only the capacity of its rewritten children's vector
/// (`G3TranslateReserve`, counted in `held`; each child's own rewrite writes it, B128-5) and pays the
/// owning move of every child (`G3TranslateWrite`: W n, R n|Term|) before the first.
pub(super) fn renumber(
    account: &mut Account,
    held: &mut u64,
    term: Term,
    slots: &[u32],
) -> Result<Term, G3Error> {
    account.charge(
        Event::G3TranslateWrite,
        Debit {
            work: 1,
            read: size_of::<Term>() as u64,
            output: size_of::<Term>() as u64,
            ..Debit::NONE
        },
    )?;
    match term {
        Term::Var(index) => Ok(Term::Var(index)),
        Term::App(slot, arguments) => {
            let mut position = None;
            for (at, used) in slots.iter().enumerate() {
                account.charge(
                    Event::G3TranslateFieldCheck,
                    Debit {
                        work: 1,
                        read: 4,
                        compare: 8,
                        ..Debit::NONE
                    },
                )?;
                if *used == slot {
                    position = Some(at as u32);
                    break;
                }
            }
            let position = position.ok_or(G3Error::EntranceInvariant)?;
            let bytes = (arguments.len() * size_of::<Term>()) as u64;
            account.reserve(Event::G3TranslateReserve, bytes)?;
            *held += bytes;
            let mut renumbered = Vec::new();
            if renumbered.try_reserve_exact(arguments.len()).is_err() {
                return Err(G3Error::AllocationFailed { bytes });
            }
            // Every child is moved out of its vector: those reads are paid before the first.
            account.charge(
                Event::G3TranslateWrite,
                Debit {
                    work: arguments.len() as u64,
                    read: bytes,
                    ..Debit::NONE
                },
            )?;
            for argument in arguments {
                renumbered.push(renumber(account, held, argument, slots)?);
            }
            Ok(Term::App(position, renumbered))
        }
    }
}

/// Moves every law out of its vector for emission (B115-3): those reads are paid before the first
/// (`G3TranslateFieldCheck`: W n, R n|Law|). On a refusal no law has been moved; the vector is
/// disposed of whole.
pub(super) fn take_laws(
    account: &mut Account,
    laws: Vec<Law>,
) -> Result<std::vec::IntoIter<Law>, G3Error> {
    account.charge(
        Event::G3TranslateFieldCheck,
        Debit {
            work: laws.len() as u64,
            read: (laws.len() * size_of::<Law>()) as u64,
            ..Debit::NONE
        },
    )?;
    Ok(laws.into_iter())
}

/// Marks the operation slots a term uses (`G3TranslateTerm`: W 1, R |Term| per node, before it).
fn mark(account: &mut Account, term: &Term, used: &mut [bool; 8]) -> Result<(), G3Error> {
    account.charge(
        Event::G3TranslateTerm,
        Debit {
            work: 1,
            read: size_of::<Term>() as u64,
            ..Debit::NONE
        },
    )?;
    if let Term::App(slot, arguments) = term {
        if let Some(flag) = used.get_mut(*slot as usize) {
            *flag = true;
        }
        for argument in arguments {
            mark(account, argument, used)?;
        }
    }
    Ok(())
}

/// The first entry of a non-empty source child span (`G3TranslateFieldCheck`: W 1, R 4).
fn first_child(
    source: &CheckedSource<'_>,
    account: &mut Account,
    span: super::source::Span,
) -> Result<u32, G3Error> {
    if span.len == 0 {
        return Err(G3Error::EntranceInvariant);
    }
    account.charge(
        Event::G3TranslateFieldCheck,
        Debit {
            work: 1,
            read: 4,
            ..Debit::NONE
        },
    )?;
    Ok(source.children(span)[0])
}

/// One entry of one of the extractor's own vectors, its read charged before it
/// (`G3TranslateFieldCheck`: W 1, R |T|). An index past the end reads nothing and refuses `missing`.
pub(super) fn entry<'v, T>(
    account: &mut Account,
    items: &'v [T],
    index: usize,
    missing: G3Error,
) -> Result<&'v T, G3Error> {
    if index >= items.len() {
        return Err(missing);
    }
    account.charge(
        Event::G3TranslateFieldCheck,
        Debit {
            work: 1,
            read: size_of::<T>() as u64,
            ..Debit::NONE
        },
    )?;
    Ok(&items[index])
}

/// The bytes of a term tree, each node read once (`G3TranslateFieldCheck`: W 1, R |Term|).
fn term_bytes(account: &mut Account, term: &Term) -> Result<u64, G3Error> {
    account.charge(
        Event::G3TranslateFieldCheck,
        Debit {
            work: 1,
            read: size_of::<Term>() as u64,
            ..Debit::NONE
        },
    )?;
    let mut bytes = size_of::<Term>() as u64;
    if let Term::App(_, arguments) = term {
        for argument in arguments {
            bytes += term_bytes(account, argument)?;
        }
    }
    Ok(bytes)
}

/// The complete compared bytes of a law: its fixed fields, every vector entry and every term node.
/// The law record and each signature record are read with their own charge before they are sized.
pub(super) fn law_bytes(account: &mut Account, law: &Law) -> Result<u64, G3Error> {
    account.charge(
        Event::G3TranslateFieldCheck,
        Debit {
            work: 1,
            read: size_of::<Law>() as u64,
            ..Debit::NONE
        },
    )?;
    let template = &law.template;
    let mut bytes = size_of::<Law>() as u64
        + (template.sorts.len() * size_of::<Universe>()) as u64
        + 4 * (template.variables.len() + law.slots.len()) as u64;
    for signature in &template.operations {
        account.charge(
            Event::G3TranslateFieldCheck,
            Debit {
                work: 1,
                read: size_of::<Signature>() as u64,
                ..Debit::NONE
            },
        )?;
        bytes += (size_of::<Signature>() + 4 * signature.arguments.len()) as u64;
    }
    bytes += term_bytes(account, &template.left)?;
    bytes += term_bytes(account, &template.right)?;
    Ok(bytes)
}

/// Charges the complete comparison of two laws before it (`G3TranslateFieldCheck`: W 1, R and C
/// both complete laws): the comparison rereads every field, vector entry and term node of both,
/// beyond the sizing walk.
pub(super) fn compare_laws(account: &mut Account, left: &Law, right: &Law) -> Result<(), G3Error> {
    let compared = law_bytes(account, left)? + law_bytes(account, right)?;
    account.charge(
        Event::G3TranslateFieldCheck,
        Debit {
            work: 1,
            read: compared,
            compare: compared,
            ..Debit::NONE
        },
    )?;
    Ok(())
}

/// The first `count` of eight zeros: formal sort 0 for each variable or argument.
fn zeros(count: u32, item: u32) -> Result<&'static [u32], G3Error> {
    const ZEROS: [u32; 8] = [0; 8];
    ZEROS
        .get(..count as usize)
        .ok_or(G3Error::ArityMismatch { item })
}
