//! EI42's private consuming boundary. No production caller or EA-1 entrance.
use super::*;

#[path = "i3a_meter.rs"]
mod meter;
pub(in super::super) use meter::Error as I3aResourceErrorV1;
use meter::*;

#[path = "i3a_graph.rs"]
mod graph;

#[path = "i3a_view.rs"]
mod view;

#[path = "i3a_records.rs"]
mod records;

#[path = "i3a_check.rs"]
mod check;
#[path = "i3a_entry.rs"]
mod entry;
#[path = "i3a_legacy.rs"]
mod legacy;

#[path = "i3b_inputs.rs"]
mod inputs;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    Entry,
    GroupingAndGraph,
    LocalRecords,
    Aggregate,
    IndependentCheck,
    Publish,
}

#[derive(Debug)]
struct Prepared {
    candidate: PrivateCallableMaterializedV5CandidateV1,
    source_binding: records::Identity,
    operational: records::Product,
    envelope: records::Identity,
    accounting: Accounting,
}
#[derive(Debug)]
struct Failure {
    candidate: PrivateCallableMaterializedV5CandidateV1,
    stage: Stage,
    error: Error,
    accounting: Accounting,
}

fn prepare_private_i3a_v3(
    candidate: PrivateCallableMaterializedV5CandidateV1,
    limits: Limits,
) -> std::result::Result<Prepared, Failure> {
    prepare(candidate, limits, |_| Ok(()))
}

// The hook is private and only the local tests supply rejection controls. It
// cannot introduce authority or bypass a check, and never receives the candidate.
fn prepare(
    candidate: PrivateCallableMaterializedV5CandidateV1,
    limits: Limits,
    checkpoint: impl FnMut(Stage) -> Result<()>,
) -> std::result::Result<Prepared, Failure> {
    #[cfg(not(test))]
    let result = prepare_core(candidate, limits, checkpoint);
    #[cfg(test)]
    let result = prepare_core(candidate, limits, checkpoint, None);
    result
}

// Test builds only add `substitute`, the K4-L2 origin discriminator (R2-2): it
// replaces just the borrowed six-container descriptor at its extraction, after
// the default descriptor is formed. `None` is the production behavior.
fn prepare_core<'f>(
    candidate: PrivateCallableMaterializedV5CandidateV1,
    limits: Limits,
    mut checkpoint: impl FnMut(Stage) -> Result<()>,
    #[cfg(test)] substitute: Option<view::CoreBehavior<'f>>,
) -> std::result::Result<Prepared, Failure> {
    let scope = match Scope::new(limits) {
        Ok(s) => s,
        Err(error) => {
            return Err(Failure {
                candidate,
                stage: Stage::Entry,
                error,
                accounting: Accounting::default(),
            });
        }
    };
    let mut stage = Stage::Entry;
    let result = (|| {
        checkpoint(stage)?;
        // Independent entry work and expected encodings all use the same I
        // lane as final checking. Historical P/D meters are never reinstated.
        let independent = scope.independent();
        entry::check(&independent, &candidate)?;
        let retained = view::View::retained(&scope, &candidate.behavior_witness)?;
        stage = Stage::GroupingAndGraph;
        checkpoint(stage)?;
        let bound = view::bind(&scope, &retained)?;
        let graph = graph::make_graph(&scope, retained.owners.len(), &bound.pairs)?;
        let partition = graph::components_a(&scope, &graph)?;
        stage = Stage::LocalRecords;
        checkpoint(stage)?;
        let operational = records::build_with_checkpoint(
            &scope,
            &retained,
            &bound,
            &partition,
            candidate.behavior_witness.identity.canonical_bytes(),
            &mut stage,
            || checkpoint(Stage::LocalRecords),
        )?;
        drop(partition);
        drop(graph);
        drop(bound);
        stage = Stage::Aggregate;
        checkpoint(stage)?;
        let source_binding = records::source_v4(
            &scope,
            candidate.source_behavior_binding.identity.canonical_bytes(),
        )?;
        let envelope = records::v3(&scope, records::ENVELOPE, |out| {
            out.framed(&source_binding.bytes)?;
            out.framed(&operational.authority.bytes)
        })?;
        {
            let mut identities = Owned::new(&scope);
            identities.push(&operational.profile)?;
            identities.push(&operational.authority)?;
            identities.push(&source_binding)?;
            identities.push(&envelope)?;
            for record in operational.records.iter() {
                identities.push(&record.slice)?;
                identities.push(&record.record)?;
            }
            records::check_collisions(&scope, &identities)?;
        }
        stage = Stage::IndependentCheck;
        checkpoint(stage)?;
        // The provenance boundary: the checker's projection borrows only this
        // candidate's own core, field by field.
        let core = &candidate.callable_source.core;
        let behavior = view::CoreBehavior {
            owners: &core.predecessor.shadow.owners,
            occurrences: &core.occurrences,
            direct: &core.direct_edges,
            candidates: &core.candidate_edges,
            open: &core.open_dependencies,
            iterations: &core.iterations,
        };
        #[cfg(test)]
        let behavior = match substitute {
            Some(foreign) => foreign,
            None => behavior,
        };
        let projected = check::project(&independent, behavior)?;
        view::equal(&independent, projected.view(), &retained)?;
        let checked = projected.finish(&independent)?;
        let old = legacy::reconstruct(
            &independent,
            checked.view(),
            checked.bound(),
            checked.partition(),
            &candidate.behavior_witness,
        )?;
        entry::indexes(
            &independent,
            &candidate,
            checked.view(),
            checked.bound(),
            &old,
        )?;
        check::verify(&independent, &checked, &old.behavior.bytes, &operational)?;
        let expected_source = records::source_v4(
            &independent,
            candidate.source_behavior_binding.identity.canonical_bytes(),
        )?;
        let expected_envelope = records::v3(&independent, records::ENVELOPE, |out| {
            out.framed(&expected_source.bytes)?;
            out.framed(&operational.authority.bytes)
        })?;
        check::check_identity(&independent, &expected_source, &source_binding)?;
        check::check_identity(&independent, &expected_envelope, &envelope)?;
        Ok((operational, source_binding, envelope))
    })();
    match result {
        Ok((operational, source_binding, envelope)) => {
            // All fallible work and temporary destruction precede publication.
            let accounting = scope.snapshot();
            Ok(Prepared {
                candidate,
                source_binding,
                operational,
                envelope,
                accounting,
            })
        }
        Err(error) => {
            let mut accounting = scope.snapshot();
            debug_assert_eq!(accounting.live, METER_PAYLOAD);
            // The last shared meter reference is the final temporary to drop.
            accounting.live -= METER_PAYLOAD;
            drop(scope);
            Err(Failure {
                candidate,
                stage,
                error,
                accounting,
            })
        }
    }
}

#[cfg(test)]
#[path = "i3a_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "i3a_model_tests.rs"]
mod model_tests;
