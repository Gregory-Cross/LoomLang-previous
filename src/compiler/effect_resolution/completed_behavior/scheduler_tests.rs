//! G2 indexed condensation scheduler controls. The frozen predecessor below is
//! the old/new oracle; production builds contain only the indexed scheduler.
use super::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

thread_local! {
    static PREDECESSOR: Cell<bool> = const { Cell::new(false) };
    static TRACE: RefCell<Option<Vec<Event>>> = const { RefCell::new(None) };
}

pub(super) fn predecessor_selected() -> bool {
    PREDECESSOR.with(Cell::get)
}

/// Run `f` with this thread's kernel scheduler set to the frozen predecessor.
pub(crate) fn with_predecessor_scheduler<R>(f: impl FnOnce() -> R) -> R {
    struct Restore(bool);
    impl Drop for Restore {
        fn drop(&mut self) {
            PREDECESSOR.with(|selected| selected.set(self.0));
        }
    }
    let _restore = Restore(PREDECESSOR.with(|selected| selected.replace(true)));
    f()
}

/// The scheduler at 55c23b6 CB:1107-1160, copied unchanged. Its `done`
/// buffer now ends at this function's return.
pub(super) fn predecessor_schedule<S: Source, B: Backend>(
    source: &S,
    order: &[u32],
    raw: &[Raw<B>],
    unique_deps: &[Arc],
    backend: &mut B,
) -> ResultOf<B::Buffer<u32>, B> {
    let mut done = backend.buffer::<bool>(raw.len()).map_err(back)?;
    for _ in 0..raw.len() {
        done.push(false).map_err(back)?;
    }
    let mut schedule = backend.buffer::<u32>(raw.len()).map_err(back)?;
    while schedule.len() < raw.len() {
        backend.charge(Resource::SccWork, 1).map_err(back)?;
        let mut choice: Option<usize> = None;
        for candidate in 0..raw.len() {
            backend.charge(Resource::SccWork, 1).map_err(back)?;
            if done[candidate] {
                continue;
            }
            let mut pending_dependency = false;
            for dependency in unique_deps.iter() {
                backend.charge(Resource::SccWork, 1).map_err(back)?;
                if backend
                    .compare_u32(dependency.from, narrow::<B::Error>(candidate)?)
                    .map_err(back)?
                    == Ordering::Equal
                    && !done[dependency.to as usize]
                {
                    pending_dependency = true;
                    break;
                }
            }
            if pending_dependency {
                continue;
            }
            match choice {
                None => choice = Some(candidate),
                Some(previous) => {
                    let a = vtx(
                        source,
                        order[raw[candidate].members[0] as usize] as usize,
                        backend,
                    )?
                    .coordinate;
                    let b = vtx(
                        source,
                        order[raw[previous].members[0] as usize] as usize,
                        backend,
                    )?
                    .coordinate;
                    if compare_framed(backend, a, b)? == Ordering::Less {
                        choice = Some(candidate);
                    }
                }
            }
        }
        let next = choice.ok_or_else(|| sem(SemanticError::DependencyOrder))?;
        done[next] = true;
        schedule.push(narrow::<B::Error>(next)?).map_err(back)?;
    }
    Ok(schedule)
}

/// One observed operation, in order. Recording charges nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Event {
    Tick(SchedulerEvent),
    Mark,
    Compare(Vec<u8>, Vec<u8>),
    CompareU32(u32, u32),
    Swap(usize, usize),
    Buffer { id: usize, capacity: usize },
    Push(usize),
    Pop(usize),
}

fn tracing() -> bool {
    TRACE.with(|trace| trace.borrow().is_some())
}

fn record(event: Event) {
    TRACE.with(|trace| {
        if let Some(events) = trace.borrow_mut().as_mut() {
            events.push(event);
        }
    });
}

pub(super) fn observe(event: SchedulerEvent) {
    crate::compiler::backend_regression::cap_attrib::scheduler_tick(event as usize);
    record(Event::Tick(event));
}

fn traced<R>(run: impl FnOnce() -> R) -> (R, Vec<Event>) {
    TRACE.with(|trace| *trace.borrow_mut() = Some(Vec::new()));
    let result = run();
    let events = TRACE
        .with(|trace| trace.borrow_mut().take())
        .unwrap_or_default();
    (result, events)
}

/// The events after the setup mark, each with the scheduler event in effect.
fn attributed(events: &[Event]) -> Vec<(Option<SchedulerEvent>, Event)> {
    let start = events
        .iter()
        .position(|event| *event == Event::Mark)
        .map_or(0, |mark| mark + 1);
    let mut current = None;
    let mut out = Vec::new();
    for event in &events[start..] {
        if let Event::Tick(tick) = event {
            current = Some(*tick);
        }
        out.push((current, event.clone()));
    }
    out
}

fn ticks(events: &[Event]) -> Vec<SchedulerEvent> {
    events
        .iter()
        .filter_map(|event| match event {
            Event::Tick(tick) => Some(*tick),
            _ => None,
        })
        .collect()
}

fn tick_count(events: &[Event], wanted: SchedulerEvent) -> usize {
    ticks(events)
        .into_iter()
        .filter(|tick| *tick == wanted)
        .count()
}

/// Swaps made while `phase` was the latest scheduler event, as "ij" pairs.
fn swaps_in(events: &[Event], phases: &[SchedulerEvent]) -> String {
    attributed(events)
        .into_iter()
        .filter_map(|(phase, event)| match (phase, event) {
            (Some(phase), Event::Swap(left, right)) if phases.contains(&phase) => {
                Some(format!("{left}{right}"))
            }
            _ => None,
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn u32_compares_in(events: &[Event], phase: SchedulerEvent) -> Vec<(u32, u32)> {
    attributed(events)
        .into_iter()
        .filter_map(|(at, event)| match (at, event) {
            (Some(at), Event::CompareU32(left, right)) if at == phase => Some((left, right)),
            _ => None,
        })
        .collect()
}

/// Rank comparisons of one-byte keys, as the two key bytes.
fn rank_pairs(events: &[Event]) -> String {
    attributed(events)
        .into_iter()
        .filter_map(|(at, event)| match (at, event) {
            (Some(SchedulerEvent::RankCompare), Event::Compare(left, right))
                if left.len() == 1 && right.len() == 1 =>
            {
                Some(format!("{}{}", left[0] as char, right[0] as char))
            }
            _ => None,
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Buffers constructed after the setup mark, as (id, requested capacity).
fn scheduler_buffers(events: &[Event]) -> Vec<(usize, usize)> {
    attributed(events)
        .into_iter()
        .filter_map(|(_, event)| match event {
            Event::Buffer { id, capacity } => Some((id, capacity)),
            _ => None,
        })
        .collect()
}

fn operations_on(events: &[Event], buffer: usize) -> (usize, usize) {
    let mut pushes = 0;
    let mut pops = 0;
    for (_, event) in attributed(events) {
        match event {
            Event::Push(id) if id == buffer => pushes += 1,
            Event::Pop(id) if id == buffer => pops += 1,
            _ => {}
        }
    }
    (pushes, pops)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TestError {
    Limit(Resource),
    Push,
    Swap,
    Injected,
}

#[derive(Default)]
struct Shared {
    next_buffer: usize,
    pushes: usize,
    deny_push: Option<usize>,
    grown: usize,
}

/// An unmetered test backend with logical limits, recorded operations, an
/// optional refused push or swap, and a census of pushes past a requested
/// capacity.
struct TestBackend {
    shared: Rc<RefCell<Shared>>,
    counts: [usize; 17],
    limits: [usize; 17],
    swaps: usize,
    deny_swap: Option<usize>,
}
impl TestBackend {
    fn new() -> Self {
        Self {
            shared: Rc::default(),
            counts: [0; 17],
            limits: Resource::DEFAULT_LIMITS,
            swaps: 0,
            deny_swap: None,
        }
    }
    fn limited(resource: Resource, limit: usize) -> Self {
        let mut backend = Self::new();
        backend.limits[resource.index()] = limit;
        backend
    }
    fn count(&self, resource: Resource) -> usize {
        self.counts[resource.index()]
    }
    fn grown(&self) -> usize {
        self.shared.borrow().grown
    }
}

struct TestBuf<T> {
    values: Vec<T>,
    id: usize,
    capacity: usize,
    shared: Rc<RefCell<Shared>>,
}
impl<T> Deref for TestBuf<T> {
    type Target = [T];
    fn deref(&self) -> &[T] {
        &self.values
    }
}
impl<T> DerefMut for TestBuf<T> {
    fn deref_mut(&mut self) -> &mut [T] {
        &mut self.values
    }
}
impl<T> Sequence<T> for TestBuf<T> {
    type Error = TestError;
    fn push(&mut self, value: T) -> Result<(), TestError> {
        {
            let mut shared = self.shared.borrow_mut();
            shared.pushes += 1;
            if shared.deny_push == Some(shared.pushes) {
                return Err(TestError::Push);
            }
            if self.values.len() == self.capacity {
                shared.grown += 1;
            }
        }
        record(Event::Push(self.id));
        self.values.push(value);
        Ok(())
    }
    fn pop(&mut self) -> Result<Option<T>, TestError> {
        record(Event::Pop(self.id));
        Ok(self.values.pop())
    }
}

struct TestBytes(Vec<u8>);
impl Deref for TestBytes {
    type Target = [u8];
    fn deref(&self) -> &[u8] {
        &self.0
    }
}
impl Bytes for TestBytes {
    type Error = TestError;
    fn append(&mut self, bytes: &[u8]) -> Result<(), TestError> {
        self.0.extend_from_slice(bytes);
        Ok(())
    }
}

impl Backend for TestBackend {
    type Error = TestError;
    type Buffer<T> = TestBuf<T>;
    type ByteBuffer = TestBytes;
    type Digest = u64;
    fn buffer<T>(&mut self, capacity: usize) -> Result<TestBuf<T>, TestError> {
        let id = {
            let mut shared = self.shared.borrow_mut();
            shared.next_buffer += 1;
            shared.next_buffer
        };
        record(Event::Buffer { id, capacity });
        Ok(TestBuf {
            values: Vec::with_capacity(capacity),
            id,
            capacity,
            shared: self.shared.clone(),
        })
    }
    fn bytes(&mut self, capacity: usize) -> Result<TestBytes, TestError> {
        Ok(TestBytes(Vec::with_capacity(capacity)))
    }
    fn charge(&mut self, resource: Resource, amount: usize) -> Result<(), TestError> {
        let next = self.counts[resource.index()]
            .checked_add(amount)
            .ok_or(TestError::Limit(resource))?;
        if next > self.limits[resource.index()] {
            return Err(TestError::Limit(resource));
        }
        self.counts[resource.index()] = next;
        Ok(())
    }
    fn compare(&mut self, left: &[u8], right: &[u8]) -> Result<Ordering, TestError> {
        if tracing() {
            record(Event::Compare(left.to_vec(), right.to_vec()));
        }
        Ok(left.cmp(right))
    }
    fn compare_u32(&mut self, left: u32, right: u32) -> Result<Ordering, TestError> {
        record(Event::CompareU32(left, right));
        Ok(left.cmp(&right))
    }
    fn compare_digest(&mut self, left: &u64, right: &u64) -> Result<Ordering, TestError> {
        Ok(left.cmp(right))
    }
    fn fingerprint(&mut self, domain: &[u8], bytes: &[u8]) -> Result<u64, TestError> {
        let mut hash = 0xcbf2_9ce4_8422_2325_u64;
        for &byte in domain.iter().chain(bytes) {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x0100_0000_01b3);
        }
        Ok(hash)
    }
    fn visit_source(&mut self, _visits: usize) -> Result<(), TestError> {
        Ok(())
    }
    fn swap<T>(&mut self, items: &mut [T], left: usize, right: usize) -> Result<(), TestError> {
        self.swaps += 1;
        if self.deny_swap == Some(self.swaps) {
            return Err(TestError::Swap);
        }
        record(Event::Swap(left, right));
        items.swap(left, right);
        Ok(())
    }
}

/// A complete all-callable source. Vertex i has coordinate `keys[i]` and
/// definition `def:` + key; each edge is a direct static call, `from` calls
/// (depends on) `to`, and its occurrence bytes keep parallel edges distinct.
struct KeyedSource {
    keys: Vec<Vec<u8>>,
    definitions: Vec<Vec<u8>>,
    edges: Vec<(usize, usize, Vec<u8>)>,
}
impl KeyedSource {
    fn new(keys: &[&[u8]], edges: &[(usize, usize, &[u8])]) -> Self {
        Self {
            keys: keys.iter().map(|key| key.to_vec()).collect(),
            definitions: keys
                .iter()
                .map(|key| [b"def:".as_slice(), *key].concat())
                .collect(),
            edges: edges
                .iter()
                .map(|&(from, to, occurrence)| (from, to, occurrence.to_vec()))
                .collect(),
        }
    }
}
impl Source for KeyedSource {
    fn profile(&self) -> EncodingProfile<'_> {
        EncodingProfile::V4
    }
    fn vertex_count(&self) -> usize {
        self.keys.len()
    }
    fn vertex(&self, index: usize) -> Vertex<'_> {
        Vertex {
            kind: VertexKind::Callable,
            coordinate: self.keys[index].as_slice(),
            definition: Some(self.definitions[index].as_slice()),
            refined_summary: b"summary",
            endpoint_outcome: b"outcome",
            completeness: Completeness::ExactAcyclic,
            may_failure: MayFailure {
                known_cases: &[],
                contains_unknown: false,
            },
        }
    }
    fn edge_count(&self) -> usize {
        self.edges.len()
    }
    fn edge(&self, index: usize) -> Edge<'_> {
        let (from, to, occurrence) = &self.edges[index];
        Edge {
            source: *from,
            target: EdgeTarget::Vertex(*to),
            kind: EdgeKind::DirectStaticCall,
            occurrence: occurrence.as_slice(),
            candidate_arm: None,
            callback_path: &[],
        }
    }
    fn reconstruct_may_failure(&self, _vertex: usize) -> MayFailure<'_> {
        MayFailure {
            known_cases: &[],
            contains_unknown: false,
        }
    }
}

/// Singleton raw components over `keys` (raw ID = vertex = rank) and the
/// given sorted distinct dependency pairs `(from, to)`: from depends on to.
/// A mark separates this setup from `run`.
fn keyed_run<B: Backend, R>(
    keys: &[&[u8]],
    pairs: &[(u32, u32)],
    backend: &mut B,
    run: impl FnOnce(&KeyedSource, &[u32], &[Raw<B>], &[Arc], &mut B) -> R,
) -> ResultOf<R, B> {
    let source = KeyedSource::new(keys, &[]);
    let mut order = backend.buffer::<u32>(keys.len()).map_err(back)?;
    let mut raw = backend.buffer::<Raw<B>>(keys.len()).map_err(back)?;
    for vertex in 0..keys.len() {
        let id = narrow::<B::Error>(vertex)?;
        order.push(id).map_err(back)?;
        let mut members = backend.buffer::<u32>(1).map_err(back)?;
        members.push(id).map_err(back)?;
        raw.push(Raw { members }).map_err(back)?;
    }
    let mut deps = backend.buffer::<Arc>(pairs.len()).map_err(back)?;
    for &(from, to) in pairs {
        deps.push(Arc { from, to }).map_err(back)?;
    }
    record(Event::Mark);
    Ok(run(&source, &order[..], &raw[..], &deps[..], backend))
}

/// The indexed scheduler over singleton components of `keys`. `entry` runs
/// after setup, immediately before the scheduler's entry event.
pub(crate) fn keyed_schedule<B: Backend>(
    keys: &[&[u8]],
    pairs: &[(u32, u32)],
    backend: &mut B,
    entry: impl FnOnce(&mut B),
) -> ResultOf<Vec<u32>, B> {
    keyed_run(keys, pairs, backend, |source, order, raw, deps, backend| {
        entry(backend);
        schedule_components(source, order, raw, deps, backend).map(|schedule| schedule.to_vec())
    })?
}

/// The byte sizes of one raw-component record and one dependency pair of
/// `keyed_schedule`'s setup, for backend `B`. Layout only; no private type
/// leaves this module.
pub(crate) fn keyed_setup_layout<B: Backend>() -> (usize, usize) {
    (std::mem::size_of::<Raw<B>>(), std::mem::size_of::<Arc>())
}

fn keyed_predecessor(
    keys: &[&[u8]],
    pairs: &[(u32, u32)],
    backend: &mut TestBackend,
) -> ResultOf<Vec<u32>, TestBackend> {
    keyed_run(keys, pairs, backend, |source, order, raw, deps, backend| {
        predecessor_schedule(source, order, raw, deps, backend).map(|schedule| schedule.to_vec())
    })?
}

/// The scheduler after its output reservation, returning the output written
/// so far even when it refuses.
fn keyed_into(
    keys: &[&[u8]],
    pairs: &[(u32, u32)],
    backend: &mut TestBackend,
) -> (ResultOf<(), TestBackend>, Vec<u32>) {
    keyed_run(keys, pairs, backend, |source, order, raw, deps, backend| {
        let mut schedule = backend.buffer::<u32>(raw.len()).unwrap();
        let result = schedule_into(source, order, raw, deps, backend, &mut schedule);
        (result, schedule.to_vec())
    })
    .unwrap()
}

fn new_and_old(keys: &[&[u8]], pairs: &[(u32, u32)]) -> Vec<u32> {
    let new = keyed_schedule(keys, pairs, &mut TestBackend::new(), |_| {}).unwrap();
    let old = keyed_predecessor(keys, pairs, &mut TestBackend::new()).unwrap();
    assert_eq!(new, old, "indexed and frozen schedules differ");
    new
}

fn words(values: &[u32]) -> Vec<u8> {
    values
        .iter()
        .flat_map(|value| value.to_le_bytes())
        .collect()
}
fn width(value: usize) -> Vec<u8> {
    words(&[u32::try_from(value).unwrap()])
}
fn target_bytes(target: ReferenceTarget) -> Vec<u8> {
    match target {
        ReferenceTarget::Internal(ordinal) => [vec![1], words(&[ordinal])].concat(),
        ReferenceTarget::External { component, entry } => {
            [vec![2], words(&[component, entry])].concat()
        }
        ReferenceTarget::Open(disposition) => vec![3, disposition],
    }
}

/// Every completion field, in order, including arena indices and digests.
fn exact(completion: &Completion<TestBackend>) -> Vec<Vec<u8>> {
    let mut out = vec![
        completion.schema.to_vec(),
        width(completion.components.len()),
    ];
    for component in completion.components.iter() {
        out.push(component.canonical.to_vec());
        out.push(component.identity.to_vec());
        out.push(component.fingerprint.to_le_bytes().to_vec());
        out.push(words(&component.external_dependencies));
        out.push(width(component.members.len()));
        for member in component.members.iter() {
            out.push(words(&[member.source_vertex, member.ordinal]));
            out.push(member.direct_manifest.to_vec());
            out.push(member.canonical.to_vec());
            out.push(width(member.references.len()));
            for reference in member.references.iter() {
                out.push(words(&[reference.source_edge]));
                out.push(target_bytes(reference.target));
                out.push(reference.canonical.to_vec());
            }
        }
    }
    out.push(width(completion.entry_by_source_vertex.len()));
    for entry in completion.entry_by_source_vertex.iter() {
        out.push(words(&[entry.component, entry.ordinal]));
    }
    out.push(width(completion.definitions.len()));
    for definition in completion.definitions.iter() {
        out.push(words(&[
            definition.source_vertex,
            definition.entry.component,
            definition.entry.ordinal,
        ]));
        out.push(definition.behavior_identity.to_vec());
        out.push(definition.fingerprint.to_le_bytes().to_vec());
        out.push(definition.canonical_summary.to_vec());
    }
    out
}

/// The completion with arena positions replaced by complete coordinates.
fn normalized(source: &KeyedSource, completion: &Completion<TestBackend>) -> Vec<Vec<u8>> {
    let key = |vertex: u32| source.keys[vertex as usize].clone();
    let mut out = vec![
        completion.schema.to_vec(),
        width(completion.components.len()),
    ];
    for component in completion.components.iter() {
        out.push(component.canonical.to_vec());
        out.push(component.identity.to_vec());
        out.push(words(&component.external_dependencies));
        out.push(width(component.members.len()));
        for member in component.members.iter() {
            out.push(key(member.source_vertex));
            out.push(words(&[member.ordinal]));
            out.push(member.direct_manifest.to_vec());
            out.push(member.canonical.to_vec());
            out.push(width(member.references.len()));
            for reference in member.references.iter() {
                out.push(target_bytes(reference.target));
                out.push(reference.canonical.to_vec());
            }
        }
    }
    let mut entries = completion
        .entry_by_source_vertex
        .iter()
        .enumerate()
        .map(|(vertex, entry)| (source.keys[vertex].clone(), entry.component, entry.ordinal))
        .collect::<Vec<_>>();
    entries.sort();
    for (coordinate, component, ordinal) in entries {
        out.push(coordinate);
        out.push(words(&[component, ordinal]));
    }
    for definition in completion.definitions.iter() {
        out.push(key(definition.source_vertex));
        out.push(words(&[
            definition.entry.component,
            definition.entry.ordinal,
        ]));
        out.push(definition.behavior_identity.to_vec());
        out.push(definition.canonical_summary.to_vec());
    }
    out
}

/// Complete `source` with the indexed and the frozen scheduler, each on its
/// own backend; require identical completions and that each run used the
/// scheduler it selected. Returns the exact and normalized new completion.
fn complete_both(source: &KeyedSource) -> (Vec<Vec<u8>>, Vec<Vec<u8>>) {
    let ((new, normal), new_events) = traced(|| {
        let mut backend = TestBackend::new();
        let completion = complete(source, &mut backend).unwrap();
        (exact(&completion), normalized(source, &completion))
    });
    let (old, old_events) = traced(|| {
        with_predecessor_scheduler(|| {
            let mut backend = TestBackend::new();
            exact(&complete(source, &mut backend).unwrap())
        })
    });
    assert!(!predecessor_selected());
    assert_eq!(new, old, "indexed and frozen completions differ");
    assert_eq!(tick_count(&new_events, SchedulerEvent::Entry), 1);
    assert!(ticks(&old_events).is_empty());
    (new, normal)
}

fn letters(count: usize) -> Vec<Vec<u8>> {
    (0..count).map(|i| vec![b'a' + i as u8]).collect()
}
fn slices(keys: &[Vec<u8>]) -> Vec<&[u8]> {
    keys.iter().map(Vec::as_slice).collect()
}

const ONE_KEY: [&[u8]; 1] = [b"x"];
const THREE_KEYS: [&[u8]; 3] = [b"c", b"b", b"a"];
const THREE_PAIRS: [(u32, u32); 1] = [(0, 1)];
const SIX_PAIRS: [(u32, u32); 8] = [
    (0, 1),
    (0, 3),
    (2, 1),
    (4, 1),
    (4, 3),
    (5, 0),
    (5, 2),
    (5, 4),
];

fn census(events: &[Event]) -> [usize; 17] {
    use SchedulerEvent as E;
    [
        E::Entry,
        E::Reserve,
        E::Initialize,
        E::RankCompare,
        E::RankAssign,
        E::CountDependency,
        E::PrefixOffsets,
        E::CursorCopy,
        E::FillUser,
        E::CursorCheck,
        E::ReusePop,
        E::InitialReady,
        E::ScheduleGuard,
        E::HeapOperation,
        E::HeapStep,
        E::HeapCompare,
        E::DrainDependency,
    ]
    .map(|event| tick_count(events, event))
}

// GSI-R0: C = D = 0 charges entry and the empty reservation.
#[test]
fn gsi_r0_empty_schedule_is_two_and_one_short_refuses_before_reservation() {
    let mut exact = TestBackend::limited(Resource::SccWork, 2);
    assert_eq!(
        keyed_schedule(&[], &[], &mut exact, |_| {}).unwrap(),
        Vec::<u32>::new()
    );
    assert_eq!(exact.count(Resource::SccWork), 2);
    let ((result, used), events) = traced(|| {
        let mut short = TestBackend::limited(Resource::SccWork, 1);
        let result = keyed_schedule(&[], &[], &mut short, |_| {});
        (result, short.count(Resource::SccWork))
    });
    assert!(matches!(
        result,
        Err(Error::Backend(TestError::Limit(Resource::SccWork)))
    ));
    assert_eq!(used, 1);
    assert_eq!(ticks(&events), [SchedulerEvent::Entry]);
    assert!(scheduler_buffers(&events).is_empty());
}

// GSI-R1: one component, no dependency.
#[test]
fn gsi_r1_single_component_is_twenty_three_and_one_short_refuses_the_final_guard() {
    let mut exact = TestBackend::limited(Resource::SccWork, 23);
    assert_eq!(
        keyed_schedule(&ONE_KEY, &[], &mut exact, |_| {}).unwrap(),
        [0]
    );
    assert_eq!(exact.count(Resource::SccWork), 23);
    let ((result, used), events) = traced(|| {
        let mut short = TestBackend::limited(Resource::SccWork, 22);
        let result = keyed_schedule(&ONE_KEY, &[], &mut short, |_| {});
        (result, short.count(Resource::SccWork))
    });
    assert!(matches!(
        result,
        Err(Error::Backend(TestError::Limit(Resource::SccWork)))
    ));
    assert_eq!(used, 22);
    // The output was appended; the refused charge is the next guard.
    let schedule_buffer = scheduler_buffers(&events)[0].0;
    assert_eq!(events.last(), Some(&Event::Push(schedule_buffer)));
    assert_eq!(ticks(&events).last(), Some(&SchedulerEvent::HeapOperation));
    assert_eq!(tick_count(&events, SchedulerEvent::ScheduleGuard), 1);
}

// GSI-R2 and the ACCOUNTING.md hand ledger for keys [c,b,a], pair (0,1).
#[test]
fn gsi_r2_three_node_ledger_is_sixty_one_and_one_short_refuses_the_final_guard() {
    let ((schedule, used, grown), events) = traced(|| {
        let mut exact = TestBackend::limited(Resource::SccWork, 61);
        let schedule = keyed_schedule(&THREE_KEYS, &THREE_PAIRS, &mut exact, |_| {}).unwrap();
        (schedule, exact.count(Resource::SccWork), exact.grown())
    });
    assert_eq!(schedule, [2, 1, 0]);
    assert_eq!(used, 61);
    assert_eq!(grown, 0);
    assert_eq!(
        census(&events),
        [1, 6, 14, 3, 3, 1, 3, 3, 1, 3, 3, 3, 4, 6, 5, 1, 1]
    );
    use SchedulerEvent as E;
    assert_eq!(rank_pairs(&events), "ba cb ab");
    assert_eq!(swaps_in(&events, &[E::RankCompare]), "02 01 01");
    assert_eq!(
        swaps_in(&events, &[E::HeapOperation, E::HeapCompare]),
        "10 01"
    );
    assert_eq!(u32_compares_in(&events, E::HeapCompare), [(0, 1)]);
    assert_eq!(new_and_old(&THREE_KEYS, &THREE_PAIRS), [2, 1, 0]);
    let mut short = TestBackend::limited(Resource::SccWork, 60);
    assert!(matches!(
        keyed_schedule(&THREE_KEYS, &THREE_PAIRS, &mut short, |_| {}),
        Err(Error::Backend(TestError::Limit(Resource::SccWork)))
    ));
    assert_eq!(short.count(Resource::SccWork), 60);
}

// C119-1: branching fixture traces, ascending user rows and one reservation
// reused for sorted IDs, cursors and the ready heap.
#[test]
fn c119_1_branching_trace_ascending_rows_and_work_buffer_reuse() {
    let keys = letters(6);
    let keys = slices(&keys);
    let ((schedule, grown), events) = traced(|| {
        let mut backend = TestBackend::new();
        let schedule = keyed_schedule(&keys, &SIX_PAIRS, &mut backend, |_| {}).unwrap();
        (schedule, backend.grown())
    });
    assert_eq!(schedule, [1, 2, 3, 0, 4, 5]);
    assert_eq!(grown, 0);
    assert_eq!(ticks(&events).len(), 148);
    assert_eq!(
        census(&events),
        [1, 6, 33, 16, 6, 8, 6, 6, 8, 6, 6, 6, 7, 12, 10, 3, 8]
    );
    use SchedulerEvent as E;
    assert_eq!(
        rank_pairs(&events),
        "cf de be ef af ac ec ae db ad dc bd ba bc ac ab"
    );
    assert_eq!(
        swaps_in(&events, &[E::RankCompare]),
        "25 14 02 25 05 01 13 04 01 03 02 02 01 01"
    );
    // Reversed user rows would give 11 heap steps and 5 heap swaps.
    assert_eq!(tick_count(&events, E::HeapStep), 10);
    assert_eq!(
        swaps_in(&events, &[E::HeapOperation, E::HeapCompare]),
        "01 10 01 01"
    );
    assert_eq!(
        u32_compares_in(&events, E::HeapCompare),
        [(3, 1), (2, 3), (4, 0)]
    );
    let buffers = scheduler_buffers(&events);
    assert_eq!(
        buffers
            .iter()
            .map(|&(_, capacity)| capacity)
            .collect::<Vec<_>>(),
        [6, 6, 6, 6, 7, 8]
    );
    let (schedule_buffer, work_buffer) = (buffers[0].0, buffers[1].0);
    // Six initial IDs plus six heap entries; six cursor pops plus six extractions.
    assert_eq!(operations_on(&events, work_buffer), (12, 12));
    assert_eq!(operations_on(&events, schedule_buffer), (6, 0));
    assert_eq!(new_and_old(&keys, &SIX_PAIRS), [1, 2, 3, 0, 4, 5]);
}

// GSI-14: a newly ready component outranks a later initially ready one.
#[test]
fn gsi_14_newly_ready_dependent_is_not_batched_behind_the_initial_frontier() {
    let keys: [&[u8]; 3] = [b"A", b"B", b"C"];
    let schedule = new_and_old(&keys, &[(0, 1)]);
    assert_eq!(schedule, [1, 0, 2]);
    assert_ne!(schedule, [1, 2, 0]);
}

// GSI-03: 8-byte little-endian length frames order first.
#[test]
fn gsi_03_framed_length_order_not_numeric_length_or_coordinate_order() {
    let long = [b'z'; 256];
    let longer = [b'a'; 257];
    let keys: [&[u8]; 3] = [b"m", &long, &longer];
    let schedule = new_and_old(&keys, &[]);
    assert_eq!(schedule, [1, 0, 2]);
    assert_ne!(schedule, [0, 1, 2], "numeric length order");
    assert_ne!(schedule, [2, 0, 1], "plain coordinate order");
    let equal: [&[u8]; 3] = [b"bb", b"ab", b"ba"];
    assert_eq!(new_and_old(&equal, &[]), [1, 2, 0]);
    let (_, normal) = complete_both(&KeyedSource::new(&keys, &[]));
    let first_members = [b"z".repeat(256), b"m".to_vec(), b"a".repeat(257)];
    let mut found = Vec::new();
    for value in &normal {
        if first_members.contains(value) && !found.contains(value) {
            found.push(value.clone());
        }
    }
    assert_eq!(found, first_members);
}

// GSI-04: equal representatives in the abstract helper keep raw-ID order;
// a full source with a duplicate coordinate is rejected before scheduling.
#[test]
fn gsi_04_abstract_equal_keys_use_raw_id_and_duplicate_source_rejects_first() {
    let keys: [&[u8]; 3] = [b"q", b"q", b"p"];
    let (schedule, events) =
        traced(|| keyed_schedule(&keys, &[], &mut TestBackend::new(), |_| {}).unwrap());
    assert_eq!(schedule, [2, 0, 1]);
    assert_eq!(new_and_old(&keys, &[]), [2, 0, 1]);
    assert_eq!(
        u32_compares_in(&events, SchedulerEvent::RankCompare),
        [(0, 1)]
    );
    let mut stages = Vec::new();
    let duplicate = KeyedSource::new(&keys, &[]);
    let result = complete_with_checkpoint(&duplicate, &mut TestBackend::new(), &mut |stage| {
        stages.push(stage);
        Ok(())
    });
    assert!(matches!(
        result,
        Err(Error::Semantic(SemanticError::DuplicateCoordinate))
    ));
    assert!(stages.is_empty());
}

// GSI-05: distinct semantic edges between one pair stay distinct and make one
// readiness pair; an exact duplicate edge rejects before scheduling.
#[test]
fn gsi_05_parallel_semantic_edges_keep_records_and_share_one_readiness_pair() {
    let keys: [&[u8]; 3] = [b"a", b"b", b"c"];
    let (x, y) = (b"x".as_slice(), b"y".as_slice());
    let edges = [(0, 1, x), (0, 1, y), (2, 1, x)];
    let source = KeyedSource::new(&keys, &edges);
    complete_both(&source);
    let mut backend = TestBackend::new();
    let completion = complete(&source, &mut backend).unwrap();
    assert_eq!(backend.count(Resource::SemanticEdgeRecords), 3);
    assert_eq!(backend.count(Resource::SccAdjacencyPairs), 2);
    assert_eq!(backend.count(Resource::CondensationEdges), 2);
    let caller = completion
        .components
        .iter()
        .flat_map(|component| component.members.iter())
        .find(|member| member.source_vertex == 0)
        .unwrap();
    assert_eq!(caller.references.len(), 2);
    let duplicate = KeyedSource::new(&keys, &[(0, 1, x), (0, 1, x)]);
    let mut stages = Vec::new();
    let result = complete_with_checkpoint(&duplicate, &mut TestBackend::new(), &mut |stage| {
        stages.push(stage);
        Ok(())
    });
    assert!(matches!(
        result,
        Err(Error::Semantic(SemanticError::DuplicateEdge))
    ));
    assert!(stages.is_empty());
}

// GSI-06: arena and edge order permutations keep each old/new completion
// equal and the coordinate-joined completion unchanged.
#[test]
fn gsi_06_arena_and_edge_permutations_preserve_the_completion() {
    let keys = letters(6);
    let occurrences = (0..SIX_PAIRS.len())
        .map(|i| format!("site-{i}").into_bytes())
        .collect::<Vec<_>>();
    let build = |arena: &[usize], reverse_edges: bool| {
        let mut position = vec![0; arena.len()];
        for (at, &vertex) in arena.iter().enumerate() {
            position[vertex] = at;
        }
        let arena_keys = arena
            .iter()
            .map(|&vertex| keys[vertex].as_slice())
            .collect::<Vec<_>>();
        let mut edges = SIX_PAIRS
            .iter()
            .zip(&occurrences)
            .map(|(&(from, to), occurrence)| {
                (
                    position[from as usize],
                    position[to as usize],
                    occurrence.as_slice(),
                )
            })
            .collect::<Vec<_>>();
        if reverse_edges {
            edges.reverse();
        }
        KeyedSource::new(&arena_keys, &edges)
    };
    let (_, baseline) = complete_both(&build(&[0, 1, 2, 3, 4, 5], false));
    for (arena, reverse_edges) in [
        ([5, 4, 3, 2, 1, 0], false),
        ([2, 0, 5, 1, 4, 3], true),
        ([0, 1, 2, 3, 4, 5], true),
    ] {
        let (_, normal) = complete_both(&build(&arena, reverse_edges));
        assert_eq!(normal, baseline, "{arena:?} {reverse_edges}");
    }
}

// GSI-07: giant SCC, disconnected components, a chain and a mixed graph.
#[test]
fn gsi_07_component_shapes_match_the_frozen_scheduler() {
    let keys = letters(6);
    let keys = slices(&keys);
    let e = b"e".as_slice();
    let cycle = [(0, 1, e), (1, 2, e), (2, 0, e)];
    let chain = [(0, 1, e), (1, 2, e), (2, 3, e), (3, 4, e)];
    let mixed = SIX_PAIRS
        .iter()
        .map(|&(from, to)| (from as usize, to as usize, e))
        .chain([(1, 3, b"f".as_slice()), (3, 1, b"f".as_slice())])
        .collect::<Vec<_>>();
    for (name, source, components) in [
        ("giant", KeyedSource::new(&keys[..3], &cycle), 1),
        ("disconnected", KeyedSource::new(&keys, &[]), 6),
        ("chain", KeyedSource::new(&keys[..5], &chain), 5),
        ("mixed", KeyedSource::new(&keys, &mixed), 5),
        ("empty", KeyedSource::new(&[], &[]), 0),
    ] {
        complete_both(&source);
        let mut backend = TestBackend::new();
        let completion = complete(&source, &mut backend).unwrap();
        assert_eq!(completion.components.len(), components, "{name}");
    }
}

// GSI-08: dense acyclic and fan-in/fan-out subjects count each distinct pair
// once on the way in and once on the way out, with one enqueue per component.
#[test]
fn gsi_08_dense_and_hub_subjects_count_each_pair_once_each_way() {
    let dense = (0..6u32)
        .flat_map(|from| (0..from).map(move |to| (from, to)))
        .collect::<Vec<_>>();
    let hub = (1..7u32)
        .map(|to| (0, to))
        .chain((1..6u32).map(|from| (from, 6)))
        .collect::<Vec<_>>();
    let six = letters(6);
    let seven = (0..7u8).map(|i| vec![b'g' - i]).collect::<Vec<_>>();
    for (keys, pairs, expected) in [
        (slices(&six), dense, vec![0, 1, 2, 3, 4, 5]),
        (slices(&seven), hub, vec![6, 5, 4, 3, 2, 1, 0]),
    ] {
        let (schedule, events) =
            traced(|| keyed_schedule(&keys, &pairs, &mut TestBackend::new(), |_| {}).unwrap());
        assert_eq!(schedule, expected);
        assert_eq!(new_and_old(&keys, &pairs), expected);
        let d = pairs.len();
        assert_eq!(tick_count(&events, SchedulerEvent::CountDependency), d);
        assert_eq!(tick_count(&events, SchedulerEvent::FillUser), d);
        assert_eq!(tick_count(&events, SchedulerEvent::DrainDependency), d);
        let work_buffer = scheduler_buffers(&events)[1].0;
        assert_eq!(
            operations_on(&events, work_buffer),
            (2 * keys.len(), 2 * keys.len())
        );
    }
}

// GSI-09: an abstract cyclic condensation stops at the same prefix with
// DependencyOrder. This is malformed-helper evidence only.
#[test]
fn gsi_09_abstract_cyclic_condensation_keeps_prefix_and_dependency_order() {
    let keys = letters(5);
    let keys = slices(&keys);
    let pairs = [(0, 1), (1, 0), (2, 4)];
    let (result, prefix) = keyed_into(&keys, &pairs, &mut TestBackend::new());
    assert!(matches!(
        result,
        Err(Error::Semantic(SemanticError::DependencyOrder))
    ));
    assert_eq!(prefix, [3, 4, 2]);
    assert!(matches!(
        keyed_schedule(&keys, &pairs, &mut TestBackend::new(), |_| {}),
        Err(Error::Semantic(SemanticError::DependencyOrder))
    ));
    let (old, events) = traced(|| keyed_predecessor(&keys, &pairs, &mut TestBackend::new()));
    assert!(matches!(
        old,
        Err(Error::Semantic(SemanticError::DependencyOrder))
    ));
    // The frozen helper's schedule is its second buffer; it appended three.
    let old_schedule = scheduler_buffers(&events)[1].0;
    assert_eq!(operations_on(&events, old_schedule), (3, 0));
}

// C119-2: the local sort forwards a comparator's combined error unchanged and
// stops; a refused output append leaves the output and earlier work in place.
#[test]
fn c119_2_sort_error_tags_and_refused_append_are_exact() {
    for semantic in [true, false] {
        let mut backend = TestBackend::new();
        let mut items = [0u32, 1, 2, 3, 4];
        let mut calls = 0;
        let mut injected = Some(if semantic {
            Error::Semantic(SemanticError::Overflow)
        } else {
            Error::Backend(TestError::Injected)
        });
        let (result, events) = traced(|| {
            rank_sort(&mut backend, &mut items, |_, left, right| {
                calls += 1;
                if calls == 6 {
                    Err(injected.take().unwrap())
                } else {
                    Ok(left.cmp(&right))
                }
            })
        });
        assert_eq!(calls, 6);
        assert_eq!(items, [4, 0, 2, 3, 1]);
        assert_eq!(
            events,
            [Event::Swap(1, 4), Event::Swap(0, 1)],
            "no swap after the refused comparison"
        );
        match (semantic, result) {
            (true, Err(Error::Semantic(SemanticError::Overflow))) => {}
            (false, Err(Error::Backend(TestError::Injected))) => {}
            (_, other) => panic!("unexpected sort result {other:?}"),
        }
    }
    // Refuse the first output append: setup pushes 10, initialization 14,
    // two initial heap entries, then the append.
    let mut backend = TestBackend::new();
    backend.shared.borrow_mut().deny_push = Some(27);
    let ((result, schedule), events) =
        traced(|| keyed_into(&THREE_KEYS, &THREE_PAIRS, &mut backend));
    assert!(matches!(result, Err(Error::Backend(TestError::Push))));
    assert!(schedule.is_empty());
    assert_eq!(backend.count(Resource::SccWork), 51);
    assert_eq!(ticks(&events).last(), Some(&SchedulerEvent::HeapStep));
    assert_eq!(events.last(), Some(&Event::Tick(SchedulerEvent::HeapStep)));
    // A refused heap swap is likewise the last attempted operation.
    let mut backend = TestBackend::new();
    backend.deny_swap = Some(4);
    let (result, events) =
        traced(|| keyed_schedule(&THREE_KEYS, &THREE_PAIRS, &mut backend, |_| {}));
    assert!(matches!(result, Err(Error::Backend(TestError::Swap))));
    assert_eq!(
        swaps_in(&events, &[SchedulerEvent::RankCompare]),
        "02 01 01"
    );
    assert_eq!(events.last(), Some(&Event::CompareU32(0, 1)));
}

// GSI-R12 and malformed helper inputs: checked arithmetic and indexes.
#[test]
fn gsi_r12_checked_arithmetic_and_malformed_pairs_refuse_structurally() {
    assert!(matches!(
        heap_child::<TestError>(usize::MAX / 2),
        Ok(usize::MAX)
    ));
    assert!(matches!(
        heap_child::<TestError>(usize::MAX / 2 + 1),
        Err(Error::Semantic(SemanticError::Overflow))
    ));
    assert!(matches!(
        checked_increment::<TestError>(u32::MAX - 1),
        Ok(u32::MAX)
    ));
    assert!(matches!(
        checked_increment::<TestError>(u32::MAX),
        Err(Error::Semantic(SemanticError::Overflow))
    ));
    assert!(matches!(
        checked_offset::<TestError>(u32::MAX - 2, 2),
        Ok(u32::MAX)
    ));
    assert!(matches!(
        checked_offset::<TestError>(u32::MAX, 1),
        Err(Error::Semantic(SemanticError::Overflow))
    ));
    assert!(matches!(
        sum::<TestError>(usize::MAX, 1),
        Err(Error::Semantic(SemanticError::Overflow))
    ));
    if let Ok(wide) = usize::try_from(u64::from(u32::MAX) + 1) {
        assert!(matches!(
            narrow::<TestError>(wide),
            Err(Error::Semantic(SemanticError::Overflow))
        ));
    }
    let two: [&[u8]; 2] = [b"a", b"b"];
    for (keys, pairs) in [
        (&two[..0], [(0u32, 0u32)]),
        (&two[..], [(0, 2)]),
        (&two[..], [(2, 0)]),
    ] {
        assert!(matches!(
            keyed_schedule(keys, &pairs, &mut TestBackend::new(), |_| {}),
            Err(Error::Semantic(SemanticError::MalformedEdge))
        ));
    }
}

// GSI-13: the indexed scheduler and its lifecycle on a 512 KiB worker stack:
// an eight-component full-kernel chain; a 2,048-member SCC through every kernel
// stage to its first completed summary, and a complete 256-member SCC; a
// 65,536-component scheduler chain (rank and CSR depth, ready width 1) and a
// 65,536-component broad frontier (every component ready at once, so the heap
// holds them all).
#[test]
fn gsi_13_indexed_scheduler_deep_chain_giant_scc_and_wide_queue_on_512k_stack() {
    std::thread::Builder::new()
        .stack_size(512 * 1024)
        .spawn(|| {
            let keys = (0..2048)
                .map(|i| format!("k{i:05}").into_bytes())
                .collect::<Vec<_>>();
            let keys = slices(&keys);
            // Each external identity is embedded in its dependent's reference,
            // manifest and component bytes, so a full-kernel chain stays short;
            // the keyed runs below carry scheduler depth and width.
            let chain = (0..7)
                .map(|i| (i, i + 1, b"e".as_slice()))
                .collect::<Vec<_>>();
            let mut backend = TestBackend::new();
            let completion = complete(&KeyedSource::new(&keys[..8], &chain), &mut backend).unwrap();
            assert_eq!(completion.components.len(), 8);
            assert_eq!(completion.components[0].members[0].source_vertex, 7);
            drop(completion);
            // Each member's summary frames the whole component identity, once
            // directly and once inside its behavior identity, so an SCC's
            // summary bytes grow with the square of its size: 2,048 members
            // would need 2,983,280,640 against the default 67,108,864. The
            // 2,048-member SCC stops at its first completed summary; 256
            // members (47,196,160) complete under the default limits.
            let cycle = |n: usize| {
                (0..n)
                    .map(|i| (i, (i + 1) % n, b"e".as_slice()))
                    .collect::<Vec<_>>()
            };
            let mut stages = Vec::new();
            let mut backend = TestBackend::new();
            let result = complete_with_checkpoint(
                &KeyedSource::new(&keys, &cycle(2048)),
                &mut backend,
                &mut |stage| {
                    stages.push(stage);
                    if stage == Stage::FirstCompletedSummary {
                        Err(TestError::Injected)
                    } else {
                        Ok(())
                    }
                },
            );
            assert!(matches!(result, Err(Error::Backend(TestError::Injected))));
            assert_eq!(
                stages,
                [
                    Stage::SccDecomposition,
                    Stage::CondensationOrdering,
                    Stage::ComponentReservation,
                    Stage::FirstReference,
                    Stage::FirstComponentCanonicalization,
                    Stage::FirstBehaviorIdentity,
                    Stage::FirstCompletedSummary,
                ]
            );
            assert_eq!(backend.count(Resource::CompletedComponents), 1);
            assert_eq!(backend.count(Resource::ComponentMembers), 2048);
            let mut backend = TestBackend::new();
            let completion =
                complete(&KeyedSource::new(&keys[..256], &cycle(256)), &mut backend).unwrap();
            assert_eq!(completion.components.len(), 1);
            assert_eq!(completion.components[0].members.len(), 256);
            assert_eq!(completion.definitions.len(), 256);
            drop(completion);
            let wide = (0..65_536)
                .map(|i| format!("{i:08}").into_bytes())
                .collect::<Vec<_>>();
            let wide = slices(&wide);
            let pairs = (0..65_535u32).map(|i| (i, i + 1)).collect::<Vec<_>>();
            let mut backend = TestBackend::new();
            let schedule = keyed_schedule(&wide, &pairs, &mut backend, |_| {}).unwrap();
            assert!(schedule.iter().rev().copied().eq(0..65_536u32));
            assert_eq!(backend.grown(), 0);
            drop(schedule);
            let mut backend = TestBackend::new();
            let schedule = keyed_schedule(&wide, &[], &mut backend, |_| {}).unwrap();
            assert!(schedule.iter().copied().eq(0..65_536u32));
            assert_eq!(backend.grown(), 0);
            drop(schedule);
            drop(backend);
        })
        .unwrap()
        .join()
        .unwrap();
}
