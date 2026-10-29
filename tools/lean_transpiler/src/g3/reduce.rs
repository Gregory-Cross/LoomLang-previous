//! The G3 bounded evaluator (design §4, RESOURCE_ACCOUNT §2 G3Reduce rows).
//!
//! Source expressions are evaluated under an explicit environment of values for their loose bound
//! variables and an explicit universe substitution, so a source DAG is never copied. The admitted
//! steps are exactly these, each typed before it happens (design §4):
//! - beta, when a closure is applied: the argument is checked against the closure's evaluated
//!   binder type first (`G3ReduceBeta`);
//! - zeta, when a `let` is evaluated: the value is checked against the let's evaluated type first
//!   (`G3ReduceZeta`);
//! - delta of a definition on the caller's unfold list, after its record is checked to be a safe,
//!   non-opaque definition, its universe-argument count is exact, and its complete body has been
//!   checked once against its complete declared type (`G3ReduceDelta`);
//! - projection-iota on an application of the projected inductive's own constructor, after its
//!   universe-argument count, parameter count and complete field arity are checked and the whole
//!   constructor application has been typed: every carrier parameter and field against its
//!   instantiated binder type, with the result the projected inductive (`G3ReduceIota`).
//!
//! Typing is bidirectional over this fragment. A local's type is registered with it; a constant's is
//! its exact declaration's type at its exact universe arguments (every constant, of any kind, is
//! resolved and its universe count checked when it is evaluated); a stuck projection's is the
//! constructor field's type instantiated with the structure's own parameters and earlier
//! projections. A closure is checked, never inferred, against a Pi type; a Pi type is never
//! inferred. A type that does not match is `TypeMismatch`.
//!
//! Nothing else reduces: no recursor, theorem, axiom or opaque unfolding, no eta, no proof
//! irrelevance, no rewriting. Each performed step spends one unit of `G3Limits::reduction_steps`;
//! every materialized value, spine entry, environment link, universe node and universe-list entry
//! is one unit of `G3Limits::generated_nodes`. Every recursive descent (evaluation, universe
//! evaluation and comparison, structural comparison, inference and checking) is bounded by
//! `G3Limits::expression_depth`, checked before it descends; each environment by
//! `G3Limits::substitution_entries`.
//!
//! Every value records its origin: the definition expansion whose body produced it, or `ROOT` for a
//! value the caller built. Evaluating a definition's body attributes its values to that expansion;
//! opening a closure or a Pi (beta, instantiation, its binder type) attributes the values of its
//! body to the closure's own origin, wherever it is opened; extending a neutral spine keeps its
//! head's origin. Each expansion records the origin of the head it unfolded, so expansions form a
//! provenance tree. Unfolding a definition whose head descends from an expansion of the same
//! definition refuses (`RecursiveUnfold`): that head came from the definition's own body, directly
//! or through other definitions. A repeat that came from an argument, including one opened from an
//! argument closure, descends from an earlier, independent expansion and is finite. The length of
//! that provenance chain is bounded by `G3Limits::delta_depth`. Typing work (a beta or zeta
//! argument's check, iota's inference of the constructor application, a definition's body check)
//! reads declared types rather than a body, so the values it makes are attributed to `ROOT`.
//!
//! Every read is charged before it happens. A source expression is `G3ReduceTermVisit` (W 1,
//! R |ExprRec|), a source level or substitution link `G3ReduceUniverseVisit`, an environment walk
//! `G3ReduceEnvLookup`, a generated value `G3ReduceTermVisit` (W 1, R |Val|), a spine, level-list or
//! child entry 4 bytes, a table probe `G3ReduceDeclLookup` (W 1, R 4, C 8) and a found table entry or
//! declaration record its layout. The public accessors take the account for that reason. The one
//! name lookup is a literal's type constant (`Nat` or `String`), found at its first typing through
//! the source's own priced name index (`G3CensusResolve`, as the translator's name lookups).

use std::cmp::Ordering;
use std::mem::size_of;

use master_graph_types::composition::{Account, Debit, Event, ExternalBound};

use super::source::{
    Binder, CheckedSource, CtorRec, DeclRec, ExprRec, Hints, LevelRec, RecRec, Safety, Span,
    TypeRec,
};
use super::{G3Error, G3Limits};

/// The empty environment or universe substitution.
pub const EMPTY: u32 = u32::MAX;

/// A local introduced by the extraction, never a source bound variable. Carrier and receiver are
/// scoped by the extraction context's token.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Local {
    Carrier(u32),
    Receiver(u32),
    /// The law variable with this binder ordinal.
    Var(u32),
    /// A binder opened by a structural comparison.
    Fresh(u32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Head {
    Local(Local),
    /// A constant and its universe arguments (a span of `Machine::level_lists`).
    Const {
        name: u32,
        levels: Span,
    },
    /// A stuck projection of a value that is not a constructor application.
    Proj {
        type_name: u32,
        field: u64,
        structure: u32,
    },
}

/// A value. Closures and Pi values keep their source expression and environment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Val {
    Sort(u32),
    /// A head applied to a spine (a span of `Machine::spines`).
    Neutral {
        head: Head,
        args: Span,
    },
    /// A closure; `domain` is its binder type's source expression.
    Lam {
        domain: u32,
        body: u32,
        env: u32,
        levels: u32,
    },
    /// A Pi type; `binder` is its source binder's mode, kept for the profile's mode rules. It takes
    /// no part in `same`.
    Pi {
        domain: u32,
        body: u32,
        env: u32,
        levels: u32,
        binder: Binder,
    },
    Nat(Span),
    Str(Span),
}

/// A universe node. Nothing is normalized: `Max(a, b)` is not `Max(b, a)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lvl {
    Zero,
    Succ(u32),
    Max(u32, u32),
    IMax(u32, u32),
    /// A universe parameter by name index.
    Param(u32),
}

#[derive(Clone, Copy, Debug)]
pub(super) struct EnvLink {
    value: u32,
    next: u32,
    length: u32,
}

#[derive(Clone, Copy, Debug)]
struct LevelBinding {
    param: u32,
    level: u32,
    next: u32,
}

/// An unfoldable definition, its declared type and whether its body has been checked against that
/// type (`UNCHECKED`, `CHECKING`, `CHECKED`).
#[derive(Clone, Copy, Debug)]
pub(super) struct DefInfo {
    name: u32,
    ty: u32,
    value: u32,
    level_params: Span,
    state: u8,
}

const UNCHECKED: u8 = 0;
const CHECKING: u8 = 1;
const CHECKED: u8 = 2;

/// Every declared constant's type and universe parameters, of any declaration kind. `ctor` is the
/// single constructor of an inductive type that has exactly one, otherwise `u32::MAX`; `record` is
/// the declaration record that declares it (the inductive block of a type, constructor or
/// recursor).
#[derive(Clone, Copy, Debug)]
pub struct TypeInfo {
    pub name: u32,
    pub ty: u32,
    pub level_params: Span,
    pub ctor: u32,
    pub record: u32,
}

/// A typed extraction local (carrier, receiver or law variable) and its type.
#[derive(Clone, Copy, Debug)]
pub(super) struct Typed {
    local: Local,
    ty: u32,
}

/// One definition expansion: the definition and the origin of the head it unfolded (`ROOT` for a
/// head the caller built).
#[derive(Clone, Copy, Debug)]
struct Expansion {
    name: u32,
    parent: u32,
}

/// The origin of a value the caller built, outside every expansion.
pub const ROOT: u32 = u32::MAX;

/// A declaration record outside inductive blocks, by name.
#[derive(Clone, Copy, Debug)]
pub(super) struct PlainInfo {
    name: u32,
    record: u32,
}

/// A constructor and the shape projection-iota checks.
#[derive(Clone, Copy, Debug)]
pub struct CtorInfo {
    pub name: u32,
    pub induct: u32,
    pub num_params: u64,
    pub num_fields: u64,
    pub level_count: u32,
    pub ty: u32,
    pub level_params: Span,
    pub is_unsafe: bool,
}

/// A growable store whose every capacity change is priced: the new region is reserved first, the
/// live prefix copy is charged, and the old region is released after its vector is disposed of.
#[derive(Debug)]
pub struct Store<T> {
    items: Vec<T>,
    /// The priced capacity, in items.
    cap: usize,
    bytes: u64,
}

impl<T: Copy> Store<T> {
    pub fn new() -> Store<T> {
        Store {
            items: Vec::new(),
            cap: 0,
            bytes: 0,
        }
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// An item; the caller has charged its read.
    fn get(&self, index: u32) -> T {
        self.items[index as usize]
    }

    /// One field of an item, borrowed; the caller has charged that field's read.
    fn key(&self, index: usize, key: impl Fn(&T) -> u32) -> u32 {
        key(&self.items[index])
    }

    /// Rewrites one item in place (`G3ReduceNodeWrite`: W 1, O its layout), before the write.
    fn set(&mut self, account: &mut Account, index: u32, item: T) -> Result<(), G3Error> {
        if index as usize >= self.items.len() {
            return Err(G3Error::EntranceInvariant);
        }
        account.charge(
            Event::G3ReduceNodeWrite,
            Debit {
                work: 1,
                output: size_of::<T>() as u64,
                ..Debit::NONE
            },
        )?;
        self.items[index as usize] = item;
        Ok(())
    }

    fn grow(&mut self, account: &mut Account) -> Result<(), G3Error> {
        let live = self.items.len();
        let wanted = (live * 2).max(16);
        let bytes = (wanted as u64).saturating_mul(size_of::<T>() as u64);
        account.reserve(Event::G3ReduceNodeReserve, bytes)?;
        let copied = (live as u64) * size_of::<T>() as u64;
        if let Err(refusal) = account.charge(
            Event::G3ReduceNodeWrite,
            Debit {
                work: live as u64,
                read: copied,
                output: copied,
                ..Debit::NONE
            },
        ) {
            account.release(bytes);
            return Err(refusal.into());
        }
        let mut items = Vec::new();
        if items.try_reserve_exact(wanted).is_err() {
            account.release(bytes);
            return Err(G3Error::AllocationFailed { bytes });
        }
        items.extend_from_slice(&self.items);
        let old = std::mem::replace(&mut self.items, items);
        drop(old);
        account.release(self.bytes);
        self.cap = wanted;
        self.bytes = bytes;
        Ok(())
    }

    /// Appends one item (`G3ReduceNodeWrite`: W 1, O its layout), growing first when the priced
    /// capacity is full, whatever capacity the allocator returned.
    pub fn push(&mut self, account: &mut Account, item: T) -> Result<u32, G3Error> {
        if self.items.len() == self.cap {
            self.grow(account)?;
        }
        account.charge(
            Event::G3ReduceNodeWrite,
            Debit {
                work: 1,
                output: size_of::<T>() as u64,
                ..Debit::NONE
            },
        )?;
        self.items.push(item);
        Ok((self.items.len() - 1) as u32)
    }

    /// Test only: the stored items.
    #[cfg(test)]
    pub(super) fn as_slice(&self) -> &[T] {
        &self.items
    }

    pub fn footprint(&self) -> u64 {
        self.bytes
    }

    /// Disposes of the vector, then releases its live bytes.
    pub fn release(self, account: &mut Account) {
        let bytes = self.bytes;
        drop(self);
        account.release(bytes);
    }
}

impl<T: Copy> Default for Store<T> {
    fn default() -> Store<T> {
        Store::new()
    }
}

/// The largest value each depth-like external bound reached.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Peaks {
    pub expression_depth: u64,
    pub delta_depth: u64,
    pub substitution_entries: u64,
}

/// The evaluator. It borrows the admitted source and owns every generated value.
pub struct Machine<'s, 'a> {
    source: &'s CheckedSource<'a>,
    limits: G3Limits,
    values: Store<Val>,
    /// For each value, its origin: the expansion whose body produced it, or `ROOT`.
    origins: Store<u32>,
    spines: Store<u32>,
    envs: Store<EnvLink>,
    levels: Store<Lvl>,
    level_lists: Store<u32>,
    bindings: Store<LevelBinding>,
    expansions: Store<Expansion>,
    defs: Store<DefInfo>,
    ctors: Store<CtorInfo>,
    plains: Store<PlainInfo>,
    typing: Store<TypeInfo>,
    scoped: Store<Typed>,
    fresh_types: Store<u32>,
    /// The `Nat` and `String` names that type literals: resolved when a literal is first typed
    /// (`EMPTY` when the export has none).
    nat: Option<u32>,
    string: Option<u32>,
    /// The origin new values are attributed to.
    origin: u32,
    generated: u64,
    steps: u64,
    depth: u64,
    fresh: u32,
    peaks: Peaks,
}

/// Charges one read of `bytes` under `event` (W 1, R bytes).
fn read(account: &mut Account, event: Event, bytes: u64) -> Result<(), G3Error> {
    account.charge(
        event,
        Debit {
            work: 1,
            read: bytes,
            ..Debit::NONE
        },
    )?;
    Ok(())
}

fn layout<T>() -> u64 {
    size_of::<T>() as u64
}

impl<'s, 'a> Machine<'s, 'a> {
    /// Builds the evaluator for `source`. `unfold` is a sorted list of the names delta may unfold;
    /// each must be a declared safe, non-opaque definition or the build refuses (`UnfoldRefused`).
    /// Every constructor and every record outside inductive blocks is indexed by name.
    pub fn new(
        source: &'s CheckedSource<'a>,
        limits: &G3Limits,
        unfold: &[u32],
        account: &mut Account,
    ) -> Result<Machine<'s, 'a>, G3Error> {
        let mut machine = Machine {
            source,
            limits: *limits,
            values: Store::new(),
            origins: Store::new(),
            spines: Store::new(),
            envs: Store::new(),
            levels: Store::new(),
            level_lists: Store::new(),
            bindings: Store::new(),
            expansions: Store::new(),
            defs: Store::new(),
            ctors: Store::new(),
            plains: Store::new(),
            typing: Store::new(),
            scoped: Store::new(),
            fresh_types: Store::new(),
            nat: None,
            string: None,
            origin: ROOT,
            generated: 0,
            steps: 0,
            depth: 0,
            fresh: 0,
            peaks: Peaks::default(),
        };
        if let Err(error) = machine.index(unfold, account) {
            machine.release(account);
            return Err(error);
        }
        Ok(machine)
    }

    /// Indexes a constant's declared type and universe parameters.
    fn declare_type(&mut self, account: &mut Account, info: TypeInfo) -> Result<(), G3Error> {
        let at = absent(search(&self.typing, |info| info.name, info.name, account)?)?;
        insert(&mut self.typing, at, info, account)
    }

    /// One pass over the declaration records (each `G3ReduceDeclLookup` R |DeclRec| before its read,
    /// each inductive type, constructor and recursor record R its layout), building the sorted
    /// constructor, record, definition and typing tables.
    fn index(&mut self, unfold: &[u32], account: &mut Account) -> Result<(), G3Error> {
        let source = self.source;
        let mut found = 0_usize;
        for index in 0..source.decls().len() {
            read(account, Event::G3ReduceDeclLookup, layout::<DeclRec>())?;
            let record = source.decls()[index];
            match record {
                DeclRec::Inductive { types, ctors, recs } => {
                    for slot in types.start..types.start + types.len {
                        read(account, Event::G3ReduceDeclLookup, layout::<TypeRec>())?;
                        let t = source.types()[slot as usize];
                        let ctor = if t.ctors.len == 1 {
                            read(account, Event::G3ReduceDeclLookup, 4)?;
                            source.children(t.ctors)[0]
                        } else {
                            u32::MAX
                        };
                        self.declare_type(
                            account,
                            TypeInfo {
                                name: t.name,
                                ty: t.ty,
                                level_params: t.level_params,
                                ctor,
                                record: index as u32,
                            },
                        )?;
                    }
                    for slot in ctors.start..ctors.start + ctors.len {
                        read(account, Event::G3ReduceDeclLookup, layout::<CtorRec>())?;
                        let c = source.ctors()[slot as usize];
                        let info = CtorInfo {
                            name: c.name,
                            induct: c.induct,
                            num_params: c.num_params,
                            num_fields: c.num_fields,
                            level_count: c.level_params.len,
                            ty: c.ty,
                            level_params: c.level_params,
                            is_unsafe: c.is_unsafe,
                        };
                        let at = absent(search(&self.ctors, |info| info.name, c.name, account)?)?;
                        insert(&mut self.ctors, at, info, account)?;
                        self.declare_type(
                            account,
                            TypeInfo {
                                name: c.name,
                                ty: c.ty,
                                level_params: c.level_params,
                                ctor: u32::MAX,
                                record: index as u32,
                            },
                        )?;
                    }
                    for slot in recs.start..recs.start + recs.len {
                        read(account, Event::G3ReduceDeclLookup, layout::<RecRec>())?;
                        let r = source.recs()[slot as usize];
                        self.declare_type(
                            account,
                            TypeInfo {
                                name: r.name,
                                ty: r.ty,
                                level_params: r.level_params,
                                ctor: u32::MAX,
                                record: index as u32,
                            },
                        )?;
                    }
                }
                DeclRec::Axiom {
                    name,
                    ty,
                    level_params,
                    ..
                }
                | DeclRec::Def {
                    name,
                    ty,
                    level_params,
                    ..
                }
                | DeclRec::Thm {
                    name,
                    ty,
                    level_params,
                    ..
                }
                | DeclRec::Opaque {
                    name,
                    ty,
                    level_params,
                    ..
                }
                | DeclRec::Quot {
                    name,
                    ty,
                    level_params,
                    ..
                } => {
                    let at = absent(search(&self.plains, |info| info.name, name, account)?)?;
                    let info = PlainInfo {
                        name,
                        record: index as u32,
                    };
                    insert(&mut self.plains, at, info, account)?;
                    self.declare_type(
                        account,
                        TypeInfo {
                            name,
                            ty,
                            level_params,
                            ctor: u32::MAX,
                            record: index as u32,
                        },
                    )?;
                    if !listed(unfold, name, account)? {
                        continue;
                    }
                    let DeclRec::Def {
                        value,
                        hints,
                        safety,
                        ..
                    } = record
                    else {
                        return Err(G3Error::UnfoldRefused { name });
                    };
                    if safety != Safety::Safe || hints == Hints::Opaque {
                        return Err(G3Error::UnfoldRefused { name });
                    }
                    found += 1;
                    let info = DefInfo {
                        name,
                        ty,
                        value,
                        level_params,
                        state: UNCHECKED,
                    };
                    let at = absent(search(&self.defs, |info| info.name, name, account)?)?;
                    insert(&mut self.defs, at, info, account)?;
                }
            }
        }
        if found != unfold.len() {
            return Err(G3Error::UnfoldRefused { name: u32::MAX });
        }
        Ok(())
    }

    /// The record of a declared constant that is not part of an inductive block (the table entry
    /// and the record are read with their layouts after the probes).
    pub fn record(&self, name: u32, account: &mut Account) -> Result<Option<DeclRec>, G3Error> {
        match search(&self.plains, |info| info.name, name, account)? {
            Ok(at) => {
                read(
                    account,
                    Event::G3ReduceDeclLookup,
                    layout::<PlainInfo>() + layout::<DeclRec>(),
                )?;
                let record = self.plains.get(at as u32).record;
                Ok(Some(self.source.decls()[record as usize]))
            }
            Err(_) => Ok(None),
        }
    }

    fn def(&self, name: u32, account: &mut Account) -> Result<Option<(u32, DefInfo)>, G3Error> {
        match search(&self.defs, |info| info.name, name, account)? {
            Ok(at) => {
                read(account, Event::G3ReduceDeclLookup, layout::<DefInfo>())?;
                Ok(Some((at as u32, self.defs.get(at as u32))))
            }
            Err(_) => Ok(None),
        }
    }

    /// The declared type and universe parameters of any declared constant.
    pub fn type_info(&self, name: u32, account: &mut Account) -> Result<Option<TypeInfo>, G3Error> {
        match search(&self.typing, |info| info.name, name, account)? {
            Ok(at) => {
                read(account, Event::G3ReduceDeclLookup, layout::<TypeInfo>())?;
                Ok(Some(self.typing.get(at as u32)))
            }
            Err(_) => Ok(None),
        }
    }

    /// The constructor named `name`, if any.
    pub fn ctor(&self, name: u32, account: &mut Account) -> Result<Option<CtorInfo>, G3Error> {
        match search(&self.ctors, |info| info.name, name, account)? {
            Ok(at) => {
                read(account, Event::G3ReduceDeclLookup, layout::<CtorInfo>())?;
                Ok(Some(self.ctors.get(at as u32)))
            }
            Err(_) => Ok(None),
        }
    }

    pub fn source(&self) -> &'s CheckedSource<'a> {
        self.source
    }

    /// The reduction steps performed so far.
    pub fn steps(&self) -> u64 {
        self.steps
    }

    /// The generated nodes materialized so far.
    pub fn generated(&self) -> u64 {
        self.generated
    }

    /// The largest depth, active-stack and environment sizes reached so far.
    pub fn peaks(&self) -> Peaks {
        self.peaks
    }

    pub fn footprint(&self) -> u64 {
        self.values.footprint()
            + self.origins.footprint()
            + self.typing.footprint()
            + self.scoped.footprint()
            + self.fresh_types.footprint()
            + self.spines.footprint()
            + self.envs.footprint()
            + self.levels.footprint()
            + self.level_lists.footprint()
            + self.bindings.footprint()
            + self.expansions.footprint()
            + self.defs.footprint()
            + self.ctors.footprint()
            + self.plains.footprint()
    }

    pub fn release(self, account: &mut Account) {
        self.values.release(account);
        self.origins.release(account);
        self.typing.release(account);
        self.scoped.release(account);
        self.fresh_types.release(account);
        self.spines.release(account);
        self.envs.release(account);
        self.levels.release(account);
        self.level_lists.release(account);
        self.bindings.release(account);
        self.expansions.release(account);
        self.defs.release(account);
        self.ctors.release(account);
        self.plains.release(account);
    }

    /// A generated value (`G3ReduceTermVisit`: W 1, R |Val|).
    pub fn value(&self, account: &mut Account, value: u32) -> Result<Val, G3Error> {
        read(account, Event::G3ReduceTermVisit, layout::<Val>())?;
        Ok(self.values.get(value))
    }

    /// One spine entry (`G3ReduceTermVisit`: W 1, R 4).
    pub fn arg(&self, account: &mut Account, args: Span, offset: u32) -> Result<u32, G3Error> {
        if offset >= args.len {
            return Err(G3Error::EntranceInvariant);
        }
        read(account, Event::G3ReduceTermVisit, 4)?;
        Ok(self.spines.get(args.start + offset))
    }

    /// One universe-list entry (`G3ReduceUniverseVisit`: W 1, R 4).
    pub fn level_at(
        &self,
        account: &mut Account,
        levels: Span,
        offset: u32,
    ) -> Result<u32, G3Error> {
        if offset >= levels.len {
            return Err(G3Error::EntranceInvariant);
        }
        read(account, Event::G3ReduceUniverseVisit, 4)?;
        Ok(self.level_lists.get(levels.start + offset))
    }

    // ---- node creation --------------------------------------------------------------------------

    /// Counts one generated node against `G3Limits::generated_nodes` (`G3ReduceShape`).
    fn count(&mut self, account: &mut Account) -> Result<(), G3Error> {
        let next = self.generated + 1;
        account.charge_external(
            Event::G3ReduceShape,
            Debit::work(1),
            &[(
                ExternalBound::GeneratedNodes,
                next,
                self.limits.generated_nodes,
            )],
        )?;
        self.generated = next;
        Ok(())
    }

    /// A value attributed to the current origin.
    pub fn make(&mut self, account: &mut Account, value: Val) -> Result<u32, G3Error> {
        let origin = self.origin;
        self.make_from(account, value, origin)
    }

    /// A value of origin `origin` (its origin entry W 1, O 4).
    fn make_from(
        &mut self,
        account: &mut Account,
        value: Val,
        origin: u32,
    ) -> Result<u32, G3Error> {
        self.count(account)?;
        let index = self.values.push(account, value)?;
        self.origins.push(account, origin)?;
        Ok(index)
    }

    /// The origin of a value (`G3ReduceTermVisit`: W 1, R 4).
    fn origin_of(&self, account: &mut Account, value: u32) -> Result<u32, G3Error> {
        read(account, Event::G3ReduceTermVisit, 4)?;
        Ok(self.origins.get(value))
    }

    /// Runs `run` with the values it makes attributed to `origin`, then restores the caller's.
    fn within<T>(
        &mut self,
        origin: u32,
        run: impl FnOnce(&mut Self) -> Result<T, G3Error>,
    ) -> Result<T, G3Error> {
        let caller = std::mem::replace(&mut self.origin, origin);
        let result = run(self);
        self.origin = caller;
        result
    }

    /// One scoped-local probe: the stored entry is read, and its local is then compared with the
    /// sought one complete on both sides (`G3ReduceEnvLookup`: W 1, R |Typed|, C 2|Local|), before
    /// both.
    fn probe_local(&self, account: &mut Account, at: u32) -> Result<Typed, G3Error> {
        account.charge(
            Event::G3ReduceEnvLookup,
            Debit {
                work: 1,
                read: layout::<Typed>(),
                compare: 2 * layout::<Local>(),
                ..Debit::NONE
            },
        )?;
        Ok(self.scoped.get(at))
    }

    /// A carrier, receiver or law-variable local of type `ty`. Its type is registered first; a law
    /// variable's registration replaces the previous law's (each scan step a priced probe).
    pub fn local(&mut self, account: &mut Account, local: Local, ty: u32) -> Result<u32, G3Error> {
        if matches!(local, Local::Fresh(_)) {
            return Err(G3Error::EntranceInvariant);
        }
        let mut existing = None;
        for at in 0..self.scoped.len() as u32 {
            if self.probe_local(account, at)?.local == local {
                existing = Some(at);
            }
        }
        let typed = Typed { local, ty };
        match existing {
            Some(at) => self.scoped.set(account, at, typed)?,
            None => {
                self.scoped.push(account, typed)?;
            }
        }
        self.make(
            account,
            Val::Neutral {
                head: Head::Local(local),
                args: Span::default(),
            },
        )
    }

    /// A comparison binder never seen before, of type `ty`.
    pub fn fresh(&mut self, account: &mut Account, ty: u32) -> Result<u32, G3Error> {
        self.fresh_types.push(account, ty)?;
        self.fresh += 1;
        self.make(
            account,
            Val::Neutral {
                head: Head::Local(Local::Fresh(self.fresh)),
                args: Span::default(),
            },
        )
    }

    /// A local's registered type.
    fn local_type(&self, account: &mut Account, local: Local) -> Result<u32, G3Error> {
        if let Local::Fresh(number) = local {
            if number == 0 || number as usize > self.fresh_types.len() {
                return Err(G3Error::EntranceInvariant);
            }
            read(account, Event::G3ReduceEnvLookup, 4)?;
            return Ok(self.fresh_types.get(number - 1));
        }
        for at in 0..self.scoped.len() as u32 {
            let typed = self.probe_local(account, at)?;
            if typed.local == local {
                return Ok(typed.ty);
            }
        }
        Err(G3Error::EntranceInvariant)
    }

    /// One recursive descent: `debit` under `event`, with the depth checked against
    /// `G3Limits::expression_depth` before it. The caller decrements `depth` after the descent.
    fn descend(
        &mut self,
        account: &mut Account,
        event: Event,
        debit: Debit,
    ) -> Result<(), G3Error> {
        let depth = self.depth + 1;
        account.charge_external(
            event,
            debit,
            &[(
                ExternalBound::ExpressionDepth,
                depth,
                self.limits.expression_depth,
            )],
        )?;
        self.depth = depth;
        self.peaks.expression_depth = self.peaks.expression_depth.max(depth);
        Ok(())
    }

    /// A level node built by the caller (for example `Param(u)` or its successor).
    pub fn new_level(&mut self, account: &mut Account, level: Lvl) -> Result<u32, G3Error> {
        self.count(account)?;
        self.levels.push(account, level)
    }

    /// A universe list of already built level nodes.
    pub fn level_span(&mut self, account: &mut Account, levels: &[u32]) -> Result<Span, G3Error> {
        let start = self.level_lists.len() as u32;
        for &level in levels {
            self.count(account)?;
            self.level_lists.push(account, level)?;
        }
        Ok(Span {
            start,
            len: levels.len() as u32,
        })
    }

    /// Extends an environment with one value, checking `G3Limits::substitution_entries` after reading
    /// the environment's length (`G3ReduceEnvLookup`: W 1, R |EnvLink|).
    pub fn bind(&mut self, account: &mut Account, env: u32, value: u32) -> Result<u32, G3Error> {
        let length = if env == EMPTY {
            1
        } else {
            read(account, Event::G3ReduceEnvLookup, layout::<EnvLink>())?;
            self.envs.get(env).length + 1
        };
        account.charge_external(
            Event::G3ReduceEnvLookup,
            Debit::work(1),
            &[(
                ExternalBound::SubstitutionEntries,
                u64::from(length),
                self.limits.substitution_entries,
            )],
        )?;
        self.peaks.substitution_entries = self.peaks.substitution_entries.max(u64::from(length));
        self.count(account)?;
        self.envs.push(
            account,
            EnvLink {
                value,
                next: env,
                length,
            },
        )
    }

    /// Binds universe parameter `param` to `level` in a substitution.
    pub fn bind_level(
        &mut self,
        account: &mut Account,
        substitution: u32,
        param: u32,
        level: u32,
    ) -> Result<u32, G3Error> {
        self.count(account)?;
        self.bindings.push(
            account,
            LevelBinding {
                param,
                level,
                next: substitution,
            },
        )
    }

    /// The value of de Bruijn index `index` (`G3ReduceEnvLookup`: W index + 1, R that many links).
    fn lookup(&self, account: &mut Account, env: u32, index: u64) -> Result<u32, G3Error> {
        // Both operands are checked before the event: an index whose count or byte product
        // overflows is a loose variable, and no link is read.
        let links = index
            .checked_add(1)
            .ok_or(G3Error::LooseVariable { index })?;
        let bytes = links
            .checked_mul(layout::<EnvLink>())
            .ok_or(G3Error::LooseVariable { index })?;
        account.charge(
            Event::G3ReduceEnvLookup,
            Debit {
                work: links,
                read: bytes,
                ..Debit::NONE
            },
        )?;
        let mut link = env;
        let mut remaining = index;
        loop {
            if link == EMPTY {
                return Err(G3Error::LooseVariable { index });
            }
            let node = self.envs.get(link);
            if remaining == 0 {
                return Ok(node.value);
            }
            remaining -= 1;
            link = node.next;
        }
    }

    fn step(&mut self, account: &mut Account, event: Event) -> Result<(), G3Error> {
        let next = self.steps + 1;
        account.charge_external(
            event,
            Debit::work(1),
            &[(
                ExternalBound::ReductionSteps,
                next,
                self.limits.reduction_steps,
            )],
        )?;
        self.steps = next;
        Ok(())
    }

    // ---- universes ------------------------------------------------------------------------------

    /// Materializes source level `level` under `substitution` (one `G3ReduceUniverseVisit` per
    /// source node and per substitution link, each before its read).
    pub fn eval_level(
        &mut self,
        account: &mut Account,
        level: u32,
        substitution: u32,
    ) -> Result<u32, G3Error> {
        self.descend(
            account,
            Event::G3ReduceUniverseVisit,
            Debit {
                work: 1,
                read: layout::<LevelRec>(),
                ..Debit::NONE
            },
        )?;
        let result = self.eval_level_node(account, level, substitution);
        self.depth -= 1;
        result
    }

    fn eval_level_node(
        &mut self,
        account: &mut Account,
        level: u32,
        substitution: u32,
    ) -> Result<u32, G3Error> {
        let node = match self.source.levels()[level as usize] {
            LevelRec::Zero => Lvl::Zero,
            LevelRec::Succ(inner) => Lvl::Succ(self.eval_level(account, inner, substitution)?),
            LevelRec::Max(a, b) => Lvl::Max(
                self.eval_level(account, a, substitution)?,
                self.eval_level(account, b, substitution)?,
            ),
            LevelRec::IMax(a, b) => Lvl::IMax(
                self.eval_level(account, a, substitution)?,
                self.eval_level(account, b, substitution)?,
            ),
            LevelRec::Param(name) => {
                let mut link = substitution;
                while link != EMPTY {
                    account.charge(
                        Event::G3ReduceUniverseVisit,
                        Debit {
                            work: 1,
                            read: layout::<LevelBinding>(),
                            compare: 8,
                            ..Debit::NONE
                        },
                    )?;
                    let binding = self.bindings.get(link);
                    if binding.param == name {
                        return Ok(binding.level);
                    }
                    link = binding.next;
                }
                Lvl::Param(name)
            }
        };
        self.new_level(account, node)
    }

    /// Structural universe equality; nothing is normalized.
    pub fn same_level(&mut self, account: &mut Account, a: u32, b: u32) -> Result<bool, G3Error> {
        self.descend(
            account,
            Event::G3ReduceUniverseVisit,
            Debit {
                work: 1,
                read: 2 * layout::<Lvl>(),
                compare: 2 * layout::<Lvl>(),
                ..Debit::NONE
            },
        )?;
        let result = self.same_level_node(account, a, b);
        self.depth -= 1;
        result
    }

    fn same_level_node(&mut self, account: &mut Account, a: u32, b: u32) -> Result<bool, G3Error> {
        Ok(match (self.levels.get(a), self.levels.get(b)) {
            (Lvl::Zero, Lvl::Zero) => true,
            (Lvl::Succ(x), Lvl::Succ(y)) => self.same_level(account, x, y)?,
            (Lvl::Max(x1, x2), Lvl::Max(y1, y2)) | (Lvl::IMax(x1, x2), Lvl::IMax(y1, y2)) => {
                self.same_level(account, x1, y1)? && self.same_level(account, x2, y2)?
            }
            (Lvl::Param(x), Lvl::Param(y)) => x == y,
            _ => false,
        })
    }

    fn same_levels(&mut self, account: &mut Account, a: Span, b: Span) -> Result<bool, G3Error> {
        if a.len != b.len {
            return Ok(false);
        }
        for offset in 0..a.len {
            let x = self.level_at(account, a, offset)?;
            let y = self.level_at(account, b, offset)?;
            if !self.same_level(account, x, y)? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    // ---- evaluation -----------------------------------------------------------------------------

    /// Evaluates source expression `expr` under `env` and universe `substitution`.
    pub fn eval(
        &mut self,
        account: &mut Account,
        expr: u32,
        env: u32,
        substitution: u32,
    ) -> Result<u32, G3Error> {
        self.descend(
            account,
            Event::G3ReduceTermVisit,
            Debit {
                work: 1,
                read: layout::<ExprRec>(),
                ..Debit::NONE
            },
        )?;
        let result = self.eval_node(account, expr, env, substitution);
        self.depth -= 1;
        result
    }

    fn eval_node(
        &mut self,
        account: &mut Account,
        expr: u32,
        env: u32,
        substitution: u32,
    ) -> Result<u32, G3Error> {
        match self.source.exprs()[expr as usize] {
            ExprRec::MData { .. } => {
                return Err(G3Error::Input {
                    line: 0,
                    fault: super::InputFault::UnsupportedExpression,
                });
            }
            ExprRec::BVar(index) => self.lookup(account, env, index),
            ExprRec::Sort(level) => {
                let level = self.eval_level(account, level, substitution)?;
                self.make(account, Val::Sort(level))
            }
            ExprRec::Const { name, levels } => {
                // Every constant names an exact declaration and supplies exactly its universe
                // parameter count (C149-3).
                let info = self
                    .type_info(name, account)?
                    .ok_or(G3Error::MissingDeclarationDependency { name })?;
                if levels.len != info.level_params.len {
                    return Err(G3Error::UniverseArity { name });
                }
                let start = self.level_lists.len() as u32;
                for offset in 0..levels.len {
                    read(account, Event::G3ReduceUniverseVisit, 4)?;
                    let source_level = self.source.children(levels)[offset as usize];
                    let level = self.eval_level(account, source_level, substitution)?;
                    self.count(account)?;
                    self.level_lists.push(account, level)?;
                }
                let levels = Span {
                    start,
                    len: levels.len,
                };
                self.make(
                    account,
                    Val::Neutral {
                        head: Head::Const { name, levels },
                        args: Span::default(),
                    },
                )
            }
            ExprRec::App { function, argument } => {
                let function = self.eval(account, function, env, substitution)?;
                let argument = self.eval(account, argument, env, substitution)?;
                self.apply(account, function, argument)
            }
            ExprRec::Lam {
                binder_type, body, ..
            } => self.make(
                account,
                Val::Lam {
                    domain: binder_type,
                    body,
                    env,
                    levels: substitution,
                },
            ),
            ExprRec::Pi {
                binder_type,
                body,
                info,
                ..
            } => self.make(
                account,
                Val::Pi {
                    domain: binder_type,
                    body,
                    env,
                    levels: substitution,
                    binder: info,
                },
            ),
            ExprRec::Let {
                binder_type,
                value,
                body,
                ..
            } => {
                let declared = self.eval(account, binder_type, env, substitution)?;
                let value = self.eval(account, value, env, substitution)?;
                self.within(ROOT, |m| m.check(account, value, declared))?;
                self.step(account, Event::G3ReduceZeta)?;
                let env = self.bind(account, env, value)?;
                self.eval(account, body, env, substitution)
            }
            ExprRec::Proj {
                type_name,
                field,
                structure,
            } => {
                let structure = self.eval(account, structure, env, substitution)?;
                self.project(account, type_name, field, structure)
            }
            ExprRec::NatVal(text) => self.make(account, Val::Nat(text)),
            ExprRec::StrVal(text) => self.make(account, Val::Str(text)),
        }
    }

    /// Applies a value to one argument: beta for a closure (its binder type and body opened under
    /// the closure's own origin), a longer spine for a neutral (its entries read and rewritten).
    pub fn apply(
        &mut self,
        account: &mut Account,
        function: u32,
        argument: u32,
    ) -> Result<u32, G3Error> {
        match self.value(account, function)? {
            Val::Lam {
                domain,
                body,
                env,
                levels,
            } => {
                let origin = self.origin_of(account, function)?;
                let domain = self.within(origin, |m| m.eval(account, domain, env, levels))?;
                self.within(ROOT, |m| m.check(account, argument, domain))?;
                self.step(account, Event::G3ReduceBeta)?;
                let env = self.bind(account, env, argument)?;
                self.within(origin, |m| m.eval(account, body, env, levels))
            }
            Val::Neutral { head, args } => {
                let origin = self.origin_of(account, function)?;
                let start = self.spines.len() as u32;
                for offset in 0..args.len {
                    let arg = self.arg(account, args, offset)?;
                    self.count(account)?;
                    self.spines.push(account, arg)?;
                }
                self.count(account)?;
                self.spines.push(account, argument)?;
                self.make_from(
                    account,
                    Val::Neutral {
                        head,
                        args: Span {
                            start,
                            len: args.len + 1,
                        },
                    },
                    origin,
                )
            }
            _ => Err(G3Error::UnsupportedTerm { value: function }),
        }
    }

    /// Applies a value to every argument of a spine, in order.
    fn apply_spine(
        &mut self,
        account: &mut Account,
        function: u32,
        args: Span,
    ) -> Result<u32, G3Error> {
        let mut value = function;
        for offset in 0..args.len {
            let arg = self.arg(account, args, offset)?;
            value = self.apply(account, value, arg)?;
        }
        Ok(value)
    }

    /// The body of a Pi or closure value with its bound variable instantiated to `argument`, opened
    /// under the value's own origin.
    pub fn instantiate(
        &mut self,
        account: &mut Account,
        pi: u32,
        argument: u32,
    ) -> Result<u32, G3Error> {
        match self.value(account, pi)? {
            Val::Pi {
                body, env, levels, ..
            }
            | Val::Lam {
                body, env, levels, ..
            } => {
                let origin = self.origin_of(account, pi)?;
                let env = self.bind(account, env, argument)?;
                self.within(origin, |m| m.eval(account, body, env, levels))
            }
            _ => Err(G3Error::UnsupportedTerm { value: pi }),
        }
    }

    /// The domain of a Pi value, evaluated under the value's own origin.
    pub fn domain(&mut self, account: &mut Account, pi: u32) -> Result<u32, G3Error> {
        match self.value(account, pi)? {
            Val::Pi {
                domain,
                env,
                levels,
                ..
            } => {
                let origin = self.origin_of(account, pi)?;
                self.within(origin, |m| m.eval(account, domain, env, levels))
            }
            _ => Err(G3Error::UnsupportedTerm { value: pi }),
        }
    }

    /// The source binder mode of a Pi value.
    pub fn binder_mode(&self, account: &mut Account, pi: u32) -> Result<Binder, G3Error> {
        match self.value(account, pi)? {
            Val::Pi { binder, .. } => Ok(binder),
            _ => Err(G3Error::UnsupportedTerm { value: pi }),
        }
    }

    /// Projection: iota on the projected inductive's own constructor, otherwise a stuck projection
    /// of a neutral value.
    pub fn project(
        &mut self,
        account: &mut Account,
        type_name: u32,
        field: u64,
        structure: u32,
    ) -> Result<u32, G3Error> {
        let structure = self.whnf(account, structure)?;
        let Val::Neutral { head, args } = self.value(account, structure)? else {
            return Err(G3Error::UnsupportedTerm { value: structure });
        };
        if let Head::Const { name, levels } = head {
            if let Some(ctor) = self.ctor(name, account)? {
                // The four shape predicates, complete on both sides: inductive name (4 + 4),
                // universe count (4 + 4), argument count (8 + 8) and field range (8 + 8).
                account.charge(
                    Event::G3ReduceIota,
                    Debit {
                        work: 1,
                        compare: 8 + 8 + 16 + 16,
                        ..Debit::NONE
                    },
                )?;
                if ctor.induct != type_name
                    || levels.len != ctor.level_count
                    || u64::from(args.len) != ctor.num_params + ctor.num_fields
                    || field >= ctor.num_fields
                {
                    return Err(G3Error::IotaMismatch { name });
                }
                // The whole application is typed: every carrier parameter and field against its
                // instantiated binder type, and its result must be the projected inductive.
                let typed = self.within(ROOT, |m| {
                    let typed = m.infer(account, structure)?;
                    m.whnf(account, typed)
                })?;
                let result = match self.value(account, typed)? {
                    Val::Neutral {
                        head: Head::Const { name: result, .. },
                        ..
                    } => Some(result),
                    _ => None,
                };
                // The inferred result's name against the projected inductive's (4 + 4).
                account.charge(
                    Event::G3ReduceIota,
                    Debit {
                        work: 1,
                        compare: 8,
                        ..Debit::NONE
                    },
                )?;
                if result != Some(type_name) {
                    return Err(G3Error::IotaMismatch { name });
                }
                self.step(account, Event::G3ReduceIota)?;
                return self.arg(account, args, (ctor.num_params + field) as u32);
            }
        }
        self.make(
            account,
            Val::Neutral {
                head: Head::Proj {
                    type_name,
                    field,
                    structure,
                },
                args: Span::default(),
            },
        )
    }

    /// Weak-head normal form: delta of unfoldable heads, to a fixed point. Before each unfolding the
    /// head's provenance chain is walked: an expansion of the same definition on it refuses
    /// (`RecursiveUnfold`), and its length plus one is bounded by `G3Limits::delta_depth`. The
    /// definition's body is evaluated as a new expansion whose parent is the head's origin.
    pub fn whnf(&mut self, account: &mut Account, mut value: u32) -> Result<u32, G3Error> {
        loop {
            let Val::Neutral {
                head: Head::Const { name, levels },
                args,
            } = self.value(account, value)?
            else {
                return Ok(value);
            };
            let Some((at, def)) = self.def(name, account)? else {
                return Ok(value);
            };
            let origin = self.origin_of(account, value)?;
            account.charge(Event::G3ReduceActiveCheck, Debit::work(1))?;
            // Each link: the expansion read and its name compared (4 + 4), before it.
            let mut link = origin;
            let mut depth = 0_u64;
            while link != ROOT {
                account.charge(
                    Event::G3ReduceActiveCheck,
                    Debit {
                        work: 1,
                        read: layout::<Expansion>(),
                        compare: 8,
                        ..Debit::NONE
                    },
                )?;
                let expansion = self.expansions.get(link);
                if expansion.name == name {
                    return Err(G3Error::RecursiveUnfold { name });
                }
                depth += 1;
                link = expansion.parent;
            }
            account.charge_external(
                Event::G3ReduceActiveCheck,
                Debit::work(1),
                &[(
                    ExternalBound::DeltaDepth,
                    depth + 1,
                    self.limits.delta_depth,
                )],
            )?;
            self.peaks.delta_depth = self.peaks.delta_depth.max(depth + 1);
            if levels.len != def.level_params.len {
                return Err(G3Error::UniverseArity { name });
            }
            self.checked(account, at, def)?;
            let expansion = self.expansions.push(
                account,
                Expansion {
                    name,
                    parent: origin,
                },
            )?;
            let mut substitution = EMPTY;
            for offset in 0..levels.len {
                read(account, Event::G3ReduceUniverseVisit, 4)?;
                let param = self.source.children(def.level_params)[offset as usize];
                let level = self.level_at(account, levels, offset)?;
                substitution = self.bind_level(account, substitution, param, level)?;
            }
            self.step(account, Event::G3ReduceDelta)?;
            let body = self.within(expansion, |m| {
                m.eval(account, def.value, EMPTY, substitution)
            })?;
            value = self.apply_spine(account, body, args)?;
        }
    }

    /// Structural equality of two values after weak-head normalization, opening each binder with a
    /// fresh local of the first side's binder type.
    pub fn same(&mut self, account: &mut Account, a: u32, b: u32) -> Result<bool, G3Error> {
        self.descend(account, Event::G3ReduceTermVisit, Debit::work(1))?;
        let result = self.same_node(account, a, b);
        self.depth -= 1;
        result
    }

    fn same_node(&mut self, account: &mut Account, a: u32, b: u32) -> Result<bool, G3Error> {
        let a = self.whnf(account, a)?;
        let b = self.whnf(account, b)?;
        let (va, vb) = (self.value(account, a)?, self.value(account, b)?);
        account.charge(
            Event::G3ReduceTermVisit,
            Debit {
                work: 1,
                compare: 2 * layout::<Val>(),
                ..Debit::NONE
            },
        )?;
        match (va, vb) {
            (Val::Sort(x), Val::Sort(y)) => self.same_level(account, x, y),
            (Val::Nat(x), Val::Nat(y)) | (Val::Str(x), Val::Str(y)) => {
                account.charge(
                    Event::G3ReduceTermVisit,
                    Debit {
                        work: 1,
                        read: u64::from(x.len) + u64::from(y.len),
                        compare: u64::from(x.len) + u64::from(y.len),
                        ..Debit::NONE
                    },
                )?;
                let source = self.source;
                Ok(source.text(x) == source.text(y))
            }
            (Val::Neutral { head: h1, args: a1 }, Val::Neutral { head: h2, args: a2 }) => {
                if a1.len != a2.len || !self.same_head(account, h1, h2)? {
                    return Ok(false);
                }
                for offset in 0..a1.len {
                    let x = self.arg(account, a1, offset)?;
                    let y = self.arg(account, a2, offset)?;
                    if !self.same(account, x, y)? {
                        return Ok(false);
                    }
                }
                Ok(true)
            }
            (Val::Pi { .. }, Val::Pi { .. }) => {
                let da = self.domain(account, a)?;
                let db = self.domain(account, b)?;
                if !self.same(account, da, db)? {
                    return Ok(false);
                }
                let local = self.fresh(account, da)?;
                let ba = self.instantiate(account, a, local)?;
                let bb = self.instantiate(account, b, local)?;
                self.same(account, ba, bb)
            }
            (
                Val::Lam {
                    domain: d1,
                    env: e1,
                    levels: l1,
                    ..
                },
                Val::Lam {
                    domain: d2,
                    env: e2,
                    levels: l2,
                    ..
                },
            ) => {
                let oa = self.origin_of(account, a)?;
                let ob = self.origin_of(account, b)?;
                let da = self.within(oa, |m| m.eval(account, d1, e1, l1))?;
                let db = self.within(ob, |m| m.eval(account, d2, e2, l2))?;
                if !self.same(account, da, db)? {
                    return Ok(false);
                }
                let local = self.fresh(account, da)?;
                let ba = self.instantiate(account, a, local)?;
                let bb = self.instantiate(account, b, local)?;
                self.same(account, ba, bb)
            }
            _ => Ok(false),
        }
    }

    // ---- typing -------------------------------------------------------------------------------

    /// Checks a definition's complete body against its complete declared type once, under its own
    /// symbolic universe parameters. A definition reached again while its check runs refuses.
    fn checked(&mut self, account: &mut Account, at: u32, def: DefInfo) -> Result<(), G3Error> {
        match def.state {
            CHECKED => return Ok(()),
            CHECKING => return Err(G3Error::RecursiveUnfold { name: def.name }),
            _ => {}
        }
        self.defs.set(
            account,
            at,
            DefInfo {
                state: CHECKING,
                ..def
            },
        )?;
        self.within(ROOT, |m| {
            let ty = m.eval(account, def.ty, EMPTY, EMPTY)?;
            let body = m.eval(account, def.value, EMPTY, EMPTY)?;
            m.check(account, body, ty)
        })?;
        self.defs.set(
            account,
            at,
            DefInfo {
                state: CHECKED,
                ..def
            },
        )
    }

    /// The type of a value that is not a closure or a Pi (`TypeMismatch` when an argument does not
    /// fit its binder).
    pub fn infer(&mut self, account: &mut Account, value: u32) -> Result<u32, G3Error> {
        self.descend(account, Event::G3ReduceTermVisit, Debit::work(1))?;
        let result = self.infer_node(account, value);
        self.depth -= 1;
        result
    }

    fn infer_node(&mut self, account: &mut Account, value: u32) -> Result<u32, G3Error> {
        match self.value(account, value)? {
            Val::Sort(level) => {
                let above = self.new_level(account, Lvl::Succ(level))?;
                self.make(account, Val::Sort(above))
            }
            Val::Neutral { head, args } => {
                let mut ty = self.head_type(account, head)?;
                for offset in 0..args.len {
                    let argument = self.arg(account, args, offset)?;
                    let pi = self.whnf(account, ty)?;
                    if !matches!(self.value(account, pi)?, Val::Pi { .. }) {
                        return Err(G3Error::TypeMismatch { value });
                    }
                    let domain = self.domain(account, pi)?;
                    self.check(account, argument, domain)?;
                    ty = self.instantiate(account, pi, argument)?;
                }
                Ok(ty)
            }
            Val::Nat(_) => {
                let name = match self.nat {
                    Some(name) => name,
                    None => {
                        let name = self.source.find_path(account, &[b"Nat"])?.unwrap_or(EMPTY);
                        self.nat = Some(name);
                        name
                    }
                };
                self.literal_type(account, name, value)
            }
            Val::Str(_) => {
                let name = match self.string {
                    Some(name) => name,
                    None => {
                        let name = self
                            .source
                            .find_path(account, &[b"String"])?
                            .unwrap_or(EMPTY);
                        self.string = Some(name);
                        name
                    }
                };
                self.literal_type(account, name, value)
            }
            Val::Lam { .. } | Val::Pi { .. } => Err(G3Error::UnsupportedTerm { value }),
        }
    }

    /// Checks `value` against type `ty`: a closure against a Pi type with the same domain, its body
    /// under a fresh local of that domain; anything else by inference and structural equality.
    pub fn check(&mut self, account: &mut Account, value: u32, ty: u32) -> Result<(), G3Error> {
        self.descend(account, Event::G3ReduceTermVisit, Debit::work(1))?;
        let result = self.check_node(account, value, ty);
        self.depth -= 1;
        result
    }

    fn check_node(&mut self, account: &mut Account, value: u32, ty: u32) -> Result<(), G3Error> {
        if let Val::Lam {
            domain,
            env,
            levels,
            ..
        } = self.value(account, value)?
        {
            let pi = self.whnf(account, ty)?;
            if !matches!(self.value(account, pi)?, Val::Pi { .. }) {
                return Err(G3Error::TypeMismatch { value });
            }
            let origin = self.origin_of(account, value)?;
            let own = self.within(origin, |m| m.eval(account, domain, env, levels))?;
            let expected = self.domain(account, pi)?;
            if !self.same(account, own, expected)? {
                return Err(G3Error::TypeMismatch { value });
            }
            let local = self.fresh(account, expected)?;
            let body = self.instantiate(account, value, local)?;
            let codomain = self.instantiate(account, pi, local)?;
            return self.check(account, body, codomain);
        }
        let found = self.infer(account, value)?;
        if !self.same(account, found, ty)? {
            return Err(G3Error::TypeMismatch { value });
        }
        Ok(())
    }

    fn literal_type(
        &mut self,
        account: &mut Account,
        name: u32,
        value: u32,
    ) -> Result<u32, G3Error> {
        if name == EMPTY {
            return Err(G3Error::UnsupportedTerm { value });
        }
        self.make(
            account,
            Val::Neutral {
                head: Head::Const {
                    name,
                    levels: Span::default(),
                },
                args: Span::default(),
            },
        )
    }

    /// The type of a neutral head.
    fn head_type(&mut self, account: &mut Account, head: Head) -> Result<u32, G3Error> {
        match head {
            Head::Local(local) => self.local_type(account, local),
            Head::Const { name, levels } => {
                let info = self
                    .type_info(name, account)?
                    .ok_or(G3Error::MissingDeclarationDependency { name })?;
                if levels.len != info.level_params.len {
                    return Err(G3Error::UniverseArity { name });
                }
                let substitution = self.substitution(account, info.level_params, levels)?;
                self.eval(account, info.ty, EMPTY, substitution)
            }
            Head::Proj {
                type_name,
                field,
                structure,
            } => self.field_type(account, type_name, field, structure),
        }
    }

    /// Binds each universe parameter of `params` to the level at the same position of `levels`.
    fn substitution(
        &mut self,
        account: &mut Account,
        params: Span,
        levels: Span,
    ) -> Result<u32, G3Error> {
        let mut substitution = EMPTY;
        for offset in 0..levels.len {
            read(account, Event::G3ReduceUniverseVisit, 4)?;
            let param = self.source.children(params)[offset as usize];
            let level = self.level_at(account, levels, offset)?;
            substitution = self.bind_level(account, substitution, param, level)?;
        }
        Ok(substitution)
    }

    /// The type of field `field` of `structure`: the structure's type must be `type_name` applied to
    /// its parameters; the inductive's single constructor's telescope is instantiated with those
    /// parameters and with the structure's earlier projections.
    pub fn field_type(
        &mut self,
        account: &mut Account,
        type_name: u32,
        field: u64,
        structure: u32,
    ) -> Result<u32, G3Error> {
        let typed = self.infer(account, structure)?;
        let typed = self.whnf(account, typed)?;
        let Val::Neutral {
            head: Head::Const { name, levels },
            args: params,
        } = self.value(account, typed)?
        else {
            return Err(G3Error::TypeMismatch { value: structure });
        };
        let inductive = self
            .type_info(type_name, account)?
            .ok_or(G3Error::MissingDeclarationDependency { name: type_name })?;
        if name != type_name || inductive.ctor == u32::MAX {
            return Err(G3Error::TypeMismatch { value: structure });
        }
        let ctor = self
            .ctor(inductive.ctor, account)?
            .ok_or(G3Error::TypeMismatch { value: structure })?;
        if levels.len != ctor.level_count
            || u64::from(params.len) != ctor.num_params
            || field >= ctor.num_fields
        {
            return Err(G3Error::TypeMismatch { value: structure });
        }
        let substitution = self.substitution(account, ctor.level_params, levels)?;
        let mut telescope = self.eval(account, ctor.ty, EMPTY, substitution)?;
        for offset in 0..params.len {
            let param = self.arg(account, params, offset)?;
            telescope = self.binder(account, telescope, structure)?;
            telescope = self.instantiate(account, telescope, param)?;
        }
        for earlier in 0..field {
            let projected = self.project(account, type_name, earlier, structure)?;
            telescope = self.binder(account, telescope, structure)?;
            telescope = self.instantiate(account, telescope, projected)?;
        }
        let telescope = self.binder(account, telescope, structure)?;
        self.domain(account, telescope)
    }

    /// The weak-head normal form of a telescope, which must be a Pi.
    fn binder(&mut self, account: &mut Account, value: u32, origin: u32) -> Result<u32, G3Error> {
        let normal = self.whnf(account, value)?;
        if matches!(self.value(account, normal)?, Val::Pi { .. }) {
            Ok(normal)
        } else {
            Err(G3Error::TypeMismatch { value: origin })
        }
    }

    /// Whether `value` mentions the stuck projection `type_name.field` of the local `structure`,
    /// without reducing: through neutral heads, spines and projection structures, and through Pi
    /// and closure domains and bodies opened with fresh locals of their domain. Each node visited is
    /// one descent.
    pub fn mentions(
        &mut self,
        account: &mut Account,
        value: u32,
        type_name: u32,
        field: u64,
        structure: Local,
    ) -> Result<bool, G3Error> {
        self.descend(account, Event::G3ReduceTermVisit, Debit::work(1))?;
        let result = self.mentions_node(account, value, type_name, field, structure);
        self.depth -= 1;
        result
    }

    fn mentions_node(
        &mut self,
        account: &mut Account,
        value: u32,
        type_name: u32,
        field: u64,
        structure: Local,
    ) -> Result<bool, G3Error> {
        match self.value(account, value)? {
            Val::Neutral { head, args } => {
                if let Head::Proj {
                    type_name: projected,
                    field: projected_field,
                    structure: inner,
                } = head
                {
                    let target = Val::Neutral {
                        head: Head::Local(structure),
                        args: Span::default(),
                    };
                    // The projected name (4 + 4) and field (8 + 8), then the structure value against
                    // the target local complete on both sides (2|Val|), each before it.
                    account.charge(
                        Event::G3ReduceTermVisit,
                        Debit {
                            work: 1,
                            compare: 8 + 16,
                            ..Debit::NONE
                        },
                    )?;
                    if projected == type_name && projected_field == field {
                        let inner_value = self.value(account, inner)?;
                        account.charge(
                            Event::G3ReduceTermVisit,
                            Debit {
                                work: 1,
                                compare: 2 * layout::<Val>(),
                                ..Debit::NONE
                            },
                        )?;
                        if inner_value == target {
                            return Ok(true);
                        }
                    }
                    if self.mentions(account, inner, type_name, field, structure)? {
                        return Ok(true);
                    }
                }
                for offset in 0..args.len {
                    let argument = self.arg(account, args, offset)?;
                    if self.mentions(account, argument, type_name, field, structure)? {
                        return Ok(true);
                    }
                }
                Ok(false)
            }
            Val::Pi { .. } => {
                let domain = self.domain(account, value)?;
                if self.mentions(account, domain, type_name, field, structure)? {
                    return Ok(true);
                }
                let local = self.fresh(account, domain)?;
                let body = self.instantiate(account, value, local)?;
                self.mentions(account, body, type_name, field, structure)
            }
            Val::Lam {
                domain,
                env,
                levels,
                ..
            } => {
                let origin = self.origin_of(account, value)?;
                let domain = self.within(origin, |m| m.eval(account, domain, env, levels))?;
                if self.mentions(account, domain, type_name, field, structure)? {
                    return Ok(true);
                }
                let local = self.fresh(account, domain)?;
                let body = self.instantiate(account, value, local)?;
                self.mentions(account, body, type_name, field, structure)
            }
            Val::Sort(_) | Val::Nat(_) | Val::Str(_) => Ok(false),
        }
    }

    fn same_head(&mut self, account: &mut Account, a: Head, b: Head) -> Result<bool, G3Error> {
        match (a, b) {
            (Head::Local(x), Head::Local(y)) => Ok(x == y),
            (
                Head::Const {
                    name: n1,
                    levels: l1,
                },
                Head::Const {
                    name: n2,
                    levels: l2,
                },
            ) => Ok(n1 == n2 && self.same_levels(account, l1, l2)?),
            (
                Head::Proj {
                    type_name: t1,
                    field: f1,
                    structure: s1,
                },
                Head::Proj {
                    type_name: t2,
                    field: f2,
                    structure: s2,
                },
            ) => Ok(t1 == t2 && f1 == f2 && self.same(account, s1, s2)?),
            _ => Ok(false),
        }
    }
}

/// Membership in a sorted name list, by priced binary search.
fn listed(sorted: &[u32], name: u32, account: &mut Account) -> Result<bool, G3Error> {
    let (mut low, mut high) = (0, sorted.len());
    while low < high {
        let middle = low + (high - low) / 2;
        probe(account)?;
        match sorted[middle].cmp(&name) {
            Ordering::Equal => return Ok(true),
            Ordering::Less => low = middle + 1,
            Ordering::Greater => high = middle,
        }
    }
    Ok(false)
}

/// Priced binary search of a store sorted by `key` (each probe W 1, R 4, C 8 before its read). The
/// key is one borrowed u32 field of the stored entry; nothing else of the entry is read.
fn search<T: Copy>(
    store: &Store<T>,
    key: impl Fn(&T) -> u32,
    name: u32,
    account: &mut Account,
) -> Result<Result<usize, usize>, G3Error> {
    let (mut low, mut high) = (0, store.len());
    while low < high {
        let middle = low + (high - low) / 2;
        probe(account)?;
        match store.key(middle, &key).cmp(&name) {
            Ordering::Equal => return Ok(Ok(middle)),
            Ordering::Less => low = middle + 1,
            Ordering::Greater => high = middle,
        }
    }
    Ok(Err(low))
}

/// The insertion point of a name that must not be present yet.
fn absent(found: Result<usize, usize>) -> Result<usize, G3Error> {
    match found {
        Ok(_) => Err(G3Error::EntranceInvariant),
        Err(at) => Ok(at),
    }
}

fn probe(account: &mut Account) -> Result<(), G3Error> {
    account.charge(
        Event::G3ReduceDeclLookup,
        Debit {
            work: 1,
            read: 4,
            compare: 8,
            ..Debit::NONE
        },
    )?;
    Ok(())
}

/// Inserts into a sorted store. At the end it is one push (its write W 1, O |T|). Elsewhere the
/// store first grows if its priced capacity is full; then the direct insertion, which reads and
/// rewrites the m moved entries and writes the new one, is priced before it happens
/// (`G3ReduceDeclLookup`: W 1 + m, R m|T|, O (m + 1)|T|).
pub(super) fn insert<T: Copy>(
    store: &mut Store<T>,
    at: usize,
    item: T,
    account: &mut Account,
) -> Result<(), G3Error> {
    if at > store.len() {
        return Err(G3Error::EntranceInvariant);
    }
    let moved = (store.len() - at) as u64;
    if moved == 0 {
        store.push(account, item)?;
        return Ok(());
    }
    if store.items.len() == store.cap {
        store.grow(account)?;
    }
    account.charge(
        Event::G3ReduceDeclLookup,
        Debit {
            work: 1 + moved,
            read: moved * size_of::<T>() as u64,
            output: (moved + 1) * size_of::<T>() as u64,
            ..Debit::NONE
        },
    )?;
    store.items.insert(at, item);
    Ok(())
}
