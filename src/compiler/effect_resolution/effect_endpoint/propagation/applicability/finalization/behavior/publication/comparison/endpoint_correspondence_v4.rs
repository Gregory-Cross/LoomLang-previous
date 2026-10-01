//! Selected ProductionV1 representation rules. No endpoint facts are solved here.
use super::*;

#[derive(Clone, Copy, Default)]
pub(super) struct Coverage {
    pub state: u8,
    pub representative: Option<Point>,
    pub emission: Option<usize>,
}

pub(super) fn terminal(
    ledger: &[Coverage],
    emissions: &[f::Record],
    out: &f::Projection,
    start: Point,
    m: &mut c::Meter,
) -> c::Result<bool> {
    let mut current = start;
    // A finite alias walk must reach an emitted record or a checked construction
    // discharge. A cycle, missing terminal, or explicit gap cannot cover a role.
    for _ in 0..=ledger.len() {
        m.charge(c::Resource::Lookups, 1)?;
        m.read::<Coverage>()?;
        let cell = ledger
            .get(current.index())
            .ok_or(c::Error::Missing("alias representative"))?;
        m.charge(c::Resource::ComparedBytes, size_of::<Coverage>())?;
        match cell.state {
            4 => return Ok(true),
            1 => {
                m.charge(c::Resource::Lookups, 1)?;
                m.read::<f::Record>()?;
                let Some(expected) = cell.emission.and_then(|i| emissions.get(i)) else {
                    return Ok(false);
                };
                let mut found = 0usize;
                for actual in &out.records {
                    m.read::<f::Record>()?;
                    m.charge(c::Resource::Lookups, 1)?;
                    if fixed_eq(&actual.channel, &expected.channel, m)?
                        && bytes_eq(&actual.key, &expected.key, m)?
                        && bytes_eq(&actual.value, &expected.value, m)?
                    {
                        found = found.checked_add(1).ok_or(c::Error::Overflow)?;
                    }
                }
                return Ok(found == 1);
            }
            2 => {
                current = cell
                    .representative
                    .ok_or(c::Error::Missing("alias coverage link"))?
            }
            _ => return Ok(false),
        }
    }
    Ok(false)
}

impl View<'_> {
    pub(super) fn cover_emission(
        &mut self,
        point: Point,
        out: &f::Projection,
        m: &mut c::Meter,
    ) -> c::Result<()> {
        m.charge(c::Resource::Lookups, 1)?;
        m.read::<f::Record>()?;
        let record = out
            .records
            .last()
            .ok_or(c::Error::Missing("endpoint emission"))?;
        let mut key = f::Encoder::new();
        key.raw(&record.key, m)?;
        let mut value = f::Encoder::new();
        value.raw(&record.value, m)?;
        let index = self.emissions.len();
        f::push(
            &mut self.emissions,
            f::Record {
                channel: record.channel,
                key: key.into_bytes(),
                value: value.into_bytes(),
            },
            m,
        )?;
        self.mark(point, 1, m)?;
        m.charge(c::Resource::Lookups, 1)?;
        m.charge(c::Resource::Records, size_of::<Option<usize>>())?;
        self.ledger
            .get_mut(point.index())
            .ok_or(c::Error::Missing("endpoint emission coverage"))?
            .emission = Some(index);
        Ok(())
    }
    pub(super) fn covered(
        &self,
        point: Point,
        out: &f::Projection,
        m: &mut c::Meter,
    ) -> c::Result<bool> {
        terminal(&self.ledger, &self.emissions, out, point, m)
    }
    pub(super) fn profile_premise(&self, m: &mut c::Meter) -> c::Result<()> {
        let owner = &self.owner.completed.ea4a.ea3e.propagation;
        if !fixed_eq(
            &owner.profile.kind,
            &ep::EndpointProfileKind::ProductionV1,
            m,
        )? || !fixed_eq(&owner.witnesses.records.len(), &0usize, m)?
            || !fixed_eq(&owner.witnesses.canonical_order.len(), &0usize, m)?
            || !fixed_eq(&owner.proofs.len(), &0usize, m)?
        {
            return Err(c::Error::DifferentUniverse(
                "endpoint correspondence requires witness-free ProductionV1",
            ));
        }
        let mut expected = f::Encoder::new();
        expected.bytes(ep::PROFILE_DOMAIN, m)?;
        expected.raw(&ep::IDENTITY_VERSION.to_le_bytes(), m)?;
        expected.tag(1, m)?;
        for schema in [
            ep::FACT_ALGEBRA_SCHEMA,
            ep::CONCLUSION_KEY_SCHEMA,
            ep::SUPPORT_RULE_SCHEMA,
            ep::PROOF_NORMAL_FORM_SCHEMA,
            ep::PROOF_RANK_SCHEMA,
            ep::OUTCOME_SCHEMA,
        ] {
            expected.bytes(schema, m)?;
        }
        expected.count(0, m)?;
        if !bytes_eq(&owner.profile.canonical_bytes, expected.as_slice(), m)? {
            return Err(c::Error::DifferentUniverse(
                "endpoint correspondence profile bytes",
            ));
        }
        m.charge(
            c::Resource::SourceBytes,
            ep::PROFILE_DOMAIN
                .len()
                .checked_add(expected.as_slice().len())
                .ok_or(c::Error::Overflow)?,
        )?;
        let digest = ep::stable_fingerprint(ep::PROFILE_DOMAIN, expected.as_slice());
        if !fixed_eq(&owner.profile.fingerprint, &digest, m)? {
            return Err(c::Error::DifferentUniverse(
                "endpoint correspondence profile digest",
            ));
        }
        Ok(())
    }

    pub(super) fn coordinate_payload(
        &self,
        point: Point,
        kind: p::PropagatedCoordinateKind,
        tag: u8,
        payload: &[u8],
        m: &mut c::Meter,
    ) -> c::Result<()> {
        let actual = self.coordinate(point, m)?;
        if !fixed_eq(&actual.kind, &kind, m)? {
            return Err(c::Error::DifferentUniverse("endpoint construction role"));
        }
        let mut body = f::Encoder::new();
        body.bytes(p::B_COORDINATE_DOMAIN, m)?;
        body.raw(&ep::IDENTITY_VERSION.to_le_bytes(), m)?;
        body.bytes(
            self.owner
                .completed
                .ea4a
                .ea3e
                .propagation
                .base
                .source_binding
                .identity
                .canonical_bytes(),
            m,
        )?;
        body.tag(tag, m)?;
        body.bytes(payload, m)?;
        let mut atom = f::Encoder::new();
        atom.bytes(ep::SEMANTIC_ATOM_DOMAIN, m)?;
        atom.raw(&ep::IDENTITY_VERSION.to_le_bytes(), m)?;
        atom.tag(3, m)?;
        atom.bytes(body.as_slice(), m)?;
        if !bytes_eq(actual.stable.canonical_bytes(), atom.as_slice(), m)? {
            return Err(c::Error::DifferentUniverse(
                "endpoint construction association",
            ));
        }
        m.charge(
            c::Resource::SourceBytes,
            ep::SEMANTIC_ATOM_DOMAIN
                .len()
                .checked_add(atom.as_slice().len())
                .ok_or(c::Error::Overflow)?,
        )?;
        let digest = ep::stable_fingerprint(ep::SEMANTIC_ATOM_DOMAIN, atom.as_slice());
        if !fixed_eq(&actual.stable.fingerprint(), &digest, m)? {
            return Err(c::Error::DifferentUniverse("endpoint construction digest"));
        }
        Ok(())
    }

    fn no_fact_updates(&self, point: Point, projection: bool, m: &mut c::Meter) -> c::Result<()> {
        let reject = |other: Point, m: &mut c::Meter| -> c::Result<()> {
            if fixed_eq(&point, &other, m)? {
                Err(c::Error::DifferentUniverse(
                    "auxiliary endpoint has fact-update relationship",
                ))
            } else {
                Ok(())
            }
        };
        for relation in &self.topology().predecessors {
            m.read::<p::PredecessorRelation>()?;
            reject(relation.predecessor, m)?;
            reject(relation.successor, m)?;
        }
        for relation in &self.topology().sequences {
            m.read::<p::SequenceRelation>()?;
            reject(relation.sequence, m)?;
            for &other in relation
                .ordered_slots
                .iter()
                .chain(relation.ordered_children.iter())
            {
                m.read::<Point>()?;
                reject(other, m)?;
            }
        }
        for relation in &self.topology().choices {
            m.read::<p::ChoiceRelation>()?;
            reject(relation.expression, m)?;
            reject(relation.region, m)?;
            for &other in relation
                .ordered_arms
                .iter()
                .chain(relation.ordered_bodies.iter())
            {
                m.read::<Point>()?;
                reject(other, m)?;
            }
        }
        for relation in &self.topology().invocations {
            m.read::<p::InvocationRelation>()?;
            reject(relation.expression, m)?;
            reject(relation.invocation, m)?;
            match relation.target {
                p::InvocationTargetRelation::Definition(other)
                | p::InvocationTargetRelation::RecursiveMember(other) => reject(other, m)?,
                p::InvocationTargetRelation::OpenExplicit
                | p::InvocationTargetRelation::MaximalUnknown => (),
            }
        }
        for relation in &self.topology().controls {
            m.read::<p::ControlRelation>()?;
            if let Some(other) = relation.expression {
                reject(other, m)?;
            }
            reject(relation.equation, m)?;
            for &other in &relation.ordered_outcomes {
                m.read::<Point>()?;
                reject(other, m)?;
            }
        }
        for relation in &self.topology().definitions {
            m.read::<p::DefinitionRelation>()?;
            reject(relation.entry, m)?;
            reject(relation.root, m)?;
            if !projection {
                reject(relation.projection, m)?;
            }
        }
        Ok(())
    }

    pub(super) fn auxiliary(&mut self, point: Point, m: &mut c::Meter) -> c::Result<bool> {
        let coordinate = self.coordinate(point, m)?;
        match &coordinate.local {
            Anchor::CallableScc(scc) => {
                let mut found = None;
                for (id, record) in self.owner.full_snapshot().scc_records.iter() {
                    m.read::<CanonicalOperationalSccRecord>()?;
                    if fixed_eq(id, scc, m)? {
                        if found.is_some() {
                            return Err(c::Error::Duplicate("endpoint SCC association"));
                        }
                        found = Some(record);
                    }
                }
                let record = found.ok_or(c::Error::Missing("endpoint SCC association"))?;
                self.coordinate_payload(
                    point,
                    p::PropagatedCoordinateKind::CallableScc,
                    8,
                    &record.canonical_bytes,
                    m,
                )?;
                self.no_fact_updates(point, false, m)?;
                if !self.outcomes(point, m)?.is_empty() {
                    return Err(c::Error::DifferentUniverse("SCC auxiliary outcome payload"));
                }
            }
            Anchor::EndpointOutcomeProjection(definition) => {
                let mut summary = None;
                for (_, candidate) in self.owner.full_snapshot().definition_summaries.iter() {
                    m.read::<DefinitionOperationalSummary>()?;
                    if fixed_eq(&candidate.definition, definition, m)? {
                        if summary.is_some() {
                            return Err(c::Error::Duplicate("endpoint projection owner"));
                        }
                        summary = Some(candidate);
                    }
                }
                let summary = summary.ok_or(c::Error::Missing("endpoint projection owner"))?;
                let mut payload = f::Encoder::new();
                payload.bytes(summary.identity.canonical_bytes(), m)?;
                payload.tag(1, m)?;
                self.coordinate_payload(
                    point,
                    p::PropagatedCoordinateKind::EndpointOutcomeProjection,
                    12,
                    payload.as_slice(),
                    m,
                )?;
                let mut found = false;
                for relation in &self.topology().definitions {
                    m.read::<p::DefinitionRelation>()?;
                    if fixed_eq(&relation.projection, &point, m)? {
                        if found {
                            return Err(c::Error::Duplicate("endpoint projection relation"));
                        }
                        found = true;
                        if !matches!(&self.coordinate(relation.entry,m)?.local, Anchor::Definition(actual) if fixed_eq(actual, definition,m)?)
                        {
                            return Err(c::Error::DifferentUniverse(
                                "endpoint projection relation owner",
                            ));
                        }
                    }
                }
                if !found {
                    return Err(c::Error::Missing("endpoint projection relation"));
                }
                self.no_fact_updates(point, true, m)?;
                // emit_definition_outcomes ran first and compared the entire ordered
                // list, including nonempty failures and the trailing unknown marker.
                // That responsibility remains separate from this fact-pair discharge.
                let _ = self.outcomes(point, m)?;
            }
            _ => return Ok(false),
        }
        if !fixed_eq(&self.fact(point, m)?, &Some([false, false]), m)? {
            return Err(c::Error::DifferentUniverse(
                "auxiliary endpoint is not schema Unknown/Unknown",
            ));
        }
        self.mark(point, 4, m)?;
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn i3d67_alias_requires_an_actual_emitted_terminal() {
        let point = |n| Point::new(n).unwrap();
        let alias = |n| Coverage {
            state: 2,
            representative: Some(point(n)),
            emission: None,
        };
        let covered = |state| Coverage {
            state,
            representative: None,
            emission: Some(0),
        };
        let record = || f::Record {
            channel: f::Channel::Endpoints,
            key: vec![1, 2, 3],
            value: vec![0, 1],
        };
        let emissions = vec![record()];
        let mut out = f::Projection::new();
        out.records.push(record());
        let mut meter = c::Meter::new(c::Limits::default());
        for (ledger, expected) in [
            (vec![alias(1), covered(1)], true),
            (vec![alias(1), alias(2), covered(4)], true),
            (vec![alias(1), covered(0)], false),
            (vec![alias(1), alias(0)], false),
            (vec![alias(1), covered(3)], false),
        ] {
            assert_eq!(
                terminal(&ledger, &emissions, &out, point(0), &mut meter).unwrap(),
                expected
            );
        }
        let chain = [alias(1), alias(2), covered(1)];
        out.records.clear();
        assert!(!terminal(&chain, &emissions, &out, point(0), &mut meter).unwrap());
        out.records.push(record());
        out.records[0].key[2] = 4;
        assert!(!terminal(&chain, &emissions, &out, point(0), &mut meter).unwrap());
        out.records[0] = record();
        out.records[0].value[0] = 1;
        assert!(!terminal(&chain, &emissions, &out, point(0), &mut meter).unwrap());
    }
}
