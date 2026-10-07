//! Extra actual-owner endpoint provenance mutations. Test-only child of endpoints_v4.rs.
use super::*;

fn detached_invocation_indices(propagation: &p::EndpointPropagationTransaction) -> Vec<usize> {
    let mut detached = Vec::new();
    for relation in propagation.topology.invocations.iter() {
        if relation.root_kind == ep::ExpressionRootKind::DetachedInvocation {
            let index = relation.expression.index();
            assert!(matches!(
                &propagation.topology.coordinates[index].local,
                Anchor::Expression { .. }
            ));
            detached.push(index);
        }
    }
    detached.sort_unstable();
    detached.dedup();
    for &index in &detached {
        assert!(
            propagation
                .topology
                .invocations
                .iter()
                .filter(|relation| relation.expression.index() == index)
                .all(|relation| relation.root_kind == ep::ExpressionRootKind::DetachedInvocation)
        );
    }
    detached
}

#[cfg(test)]
impl EffectAuditedMonoCatProgram {
    pub(crate) fn i3d67_corrupt_scc_component_for_test(&mut self) {
        let propagation = &mut self.completed.ea4a.ea3e.propagation;
        let coordinates = &mut propagation.topology.coordinates;
        let (index, original) = coordinates
            .iter()
            .enumerate()
            .find_map(|(i, coordinate)| match &coordinate.local {
                Anchor::CallableScc(scc) => Some((i, *scc)),
                _ => None,
            })
            .expect("actual callable SCC");
        let (other_index, other) = coordinates
            .iter()
            .enumerate()
            .find_map(|(i, coordinate)| match &coordinate.local {
                Anchor::CallableScc(scc) if *scc != original => Some((i, *scc)),
                _ => None,
            })
            .expect("distinct actual caller SCC");
        assert_eq!(
            propagation.facts.records[index].reachability,
            propagation.facts.records[other_index].reachability
        );
        assert_eq!(
            propagation.facts.records[index].continuation,
            propagation.facts.records[other_index].continuation
        );
        coordinates[index].local = Anchor::CallableScc(other);
    }

    /// Return the two original diagnostic keys. Only their local access paths
    /// are swapped; stable coordinates, facts, outcomes and targets stay put.
    pub(crate) fn i3d67_swap_detached_access_paths_for_test(&mut self) -> [Vec<u8>; 2] {
        let propagation = &mut self.completed.ea4a.ea3e.propagation;
        let detached = detached_invocation_indices(propagation);
        let coordinates = &mut propagation.topology.coordinates;
        let mut meter = c::Meter::new(c::Limits::default());
        let mut selected = None;
        'pairs: for (position, &left) in detached.iter().enumerate() {
            for &right in detached.iter().skip(position + 1) {
                let left_path = match &coordinates[left].local {
                    Anchor::Expression { access_path, .. } => access_path,
                    _ => unreachable!(),
                };
                let right_path = match &coordinates[right].local {
                    Anchor::Expression { access_path, .. } => access_path,
                    _ => unreachable!(),
                };
                if left_path != right_path
                    && propagation.facts.records[left].reachability
                        == propagation.facts.records[right].reachability
                    && propagation.facts.records[left].continuation
                        == propagation.facts.records[right].continuation
                {
                    selected = Some((left, right));
                    break 'pairs;
                }
            }
        }
        let (left, right) = selected.expect("two equal-fact detached call occurrences");
        let keys = [left, right].map(|index| {
            let mut key = f::Encoder::new();
            key.bytes_parts(&coordinates[index].stable.canonical_parts(), &mut meter)
                .unwrap();
            key.into_bytes()
        });
        let (before, after) = coordinates.split_at_mut(right);
        let left_path = match &mut before[left].local {
            Anchor::Expression { access_path, .. } => access_path,
            _ => unreachable!(),
        };
        let right_path = match &mut after[0].local {
            Anchor::Expression { access_path, .. } => access_path,
            _ => unreachable!(),
        };
        std::mem::swap(left_path, right_path);
        keys
    }

    pub(crate) fn ei77_check_detached_pool_excludes_ambiguous_definitions_for_test(&self) {
        let propagation = &self.completed.ea4a.ea3e.propagation;
        let detached = detached_invocation_indices(propagation);
        assert!(
            detached.len() >= 2,
            "real detached population alongside ambiguous definition"
        );
        // Retain the old prefix only as the regression's counterexample oracle.
        // The mutation selector above never reads it.
        let mut meter = c::Meter::new(c::Limits::default());
        let mut old_prefix = f::Encoder::new();
        old_prefix
            .bytes(p::EXPRESSION_ACCESS_DOMAIN, &mut meter)
            .unwrap();
        old_prefix
            .raw(&ep::IDENTITY_VERSION.to_le_bytes(), &mut meter)
            .unwrap();
        old_prefix.tag(2, &mut meter).unwrap();
        let mut excluded = 0;
        for relation in propagation.topology.invocations.iter() {
            let index = relation.expression.index();
            if relation.root_kind == ep::ExpressionRootKind::Definition
                && matches!(&propagation.topology.coordinates[index].local,
                    Anchor::Expression { access_path, .. }
                    if access_path.starts_with(old_prefix.as_slice()))
            {
                assert!(
                    !detached.contains(&index),
                    "structural occurrence entered detached pool"
                );
                excluded += 1;
            }
        }
        assert!(
            excluded > 0,
            "actual invoking definition must exercise the ambiguous prefix"
        );
        println!(
            "EI77_POOL detached={} ambiguous_definitions_excluded={excluded}",
            detached.len()
        );
    }

    /// A test-only profile mismatch; no witness or proof authority is forged.
    pub(crate) fn i3d67_corrupt_endpoint_profile_kind_for_test(&mut self) {
        let propagation = &mut self.completed.ea4a.ea3e.propagation;
        assert_eq!(
            propagation.profile.kind,
            ep::EndpointProfileKind::ProductionV1
        );
        propagation.profile.kind = ep::EndpointProfileKind::FixtureV1;
    }
}
