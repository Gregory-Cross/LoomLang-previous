use crate::compiler::representation_classifier::MaterializedSumLayout;
use std::fs::File;
use std::io::Write;

pub(crate) const FATAL_EVIDENCE_MAGIC: [u8; 8] = *b"LOOMFATL";
pub(crate) const FATAL_EVIDENCE_VERSION: u32 = 1;
pub(crate) const FATAL_EVIDENCE_RECORD_LENGTH: usize = 52;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FatalEvidenceEventKind {
    FatalAbortInvoked = 1,
    UnexpectedCleanupInvoked = 2,
    NativeCallReturned = 3,
    ChildRustPanic = 4,
}

impl FatalEvidenceEventKind {
    fn protocol_tag(self) -> u32 {
        match self {
            Self::FatalAbortInvoked => 1,
            Self::UnexpectedCleanupInvoked => 2,
            Self::NativeCallReturned => 3,
            Self::ChildRustPanic => 4,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FatalCallbackMode {
    ProductionAbort = 1,
    ReturningAbortStub = 2,
}

impl FatalCallbackMode {
    fn protocol_tag(self) -> u32 {
        match self {
            Self::ProductionAbort => 1,
            Self::ReturningAbortStub => 2,
        }
    }
}

/// Pre-opened, invocation-local evidence authority. The callback writes one
/// fixed stack record directly to this file and never opens or names a path.
pub(crate) struct NativeFatalEvidenceSink {
    file: File,
    callback_mode: FatalCallbackMode,
    backend_function_identity: u32,
    canonical_layout_fingerprint: u64,
    sequence: u32,
    write_failure: bool,
}

impl NativeFatalEvidenceSink {
    #[cfg(test)]
    pub(crate) fn new(
        file: File,
        callback_mode: FatalCallbackMode,
        backend_function_identity: u32,
        canonical_layout_fingerprint: u64,
    ) -> Self {
        Self {
            file,
            callback_mode,
            backend_function_identity,
            canonical_layout_fingerprint,
            sequence: 0,
            write_failure: false,
        }
    }

    pub(crate) fn record(&mut self, event: FatalEvidenceEventKind, layout: u32, tag: u32) {
        let record = encode_record(
            event,
            self.callback_mode,
            self.sequence,
            self.backend_function_identity,
            layout,
            self.canonical_layout_fingerprint,
            tag,
        );
        self.sequence = match self.sequence.checked_add(1) {
            Some(sequence) => sequence,
            None => {
                self.write_failure = true;
                return;
            }
        };
        let mut written = 0usize;
        for _ in 0..FATAL_EVIDENCE_RECORD_LENGTH {
            if written == record.len() {
                break;
            }
            match self.file.write(&record[written..]) {
                Ok(0) | Err(_) => {
                    self.write_failure = true;
                    return;
                }
                Ok(count) => written += count,
            }
        }
        if written != record.len() || self.file.sync_data().is_err() {
            self.write_failure = true;
        }
    }
}

fn encode_record(
    event: FatalEvidenceEventKind,
    callback_mode: FatalCallbackMode,
    sequence: u32,
    backend_function_identity: u32,
    layout: u32,
    canonical_layout_fingerprint: u64,
    observed_tag: u32,
) -> [u8; FATAL_EVIDENCE_RECORD_LENGTH] {
    let mut bytes = [0u8; FATAL_EVIDENCE_RECORD_LENGTH];
    bytes[0..8].copy_from_slice(&FATAL_EVIDENCE_MAGIC);
    bytes[8..12].copy_from_slice(&FATAL_EVIDENCE_VERSION.to_le_bytes());
    bytes[12..16].copy_from_slice(&(FATAL_EVIDENCE_RECORD_LENGTH as u32).to_le_bytes());
    bytes[16..20].copy_from_slice(&event.protocol_tag().to_le_bytes());
    bytes[20..24].copy_from_slice(&callback_mode.protocol_tag().to_le_bytes());
    bytes[24..28].copy_from_slice(&sequence.to_le_bytes());
    bytes[28..32].copy_from_slice(&0u32.to_le_bytes());
    bytes[32..36].copy_from_slice(&backend_function_identity.to_le_bytes());
    bytes[36..40].copy_from_slice(&layout.to_le_bytes());
    bytes[40..48].copy_from_slice(&canonical_layout_fingerprint.to_le_bytes());
    bytes[48..52].copy_from_slice(&observed_tag.to_le_bytes());
    bytes
}

pub(crate) fn canonical_layout_fingerprint(layout: &MaterializedSumLayout) -> u64 {
    const OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
    const PRIME: u64 = 0x0000_0100_0000_01b3;
    fn mix(mut state: u64, bytes: &[u8]) -> u64 {
        for byte in bytes {
            state ^= u64::from(*byte);
            state = state.wrapping_mul(PRIME);
        }
        state
    }
    fn type_tag(ty: crate::lir::types::LirType) -> u8 {
        match ty {
            crate::lir::types::LirType::I64 => 1,
            crate::lir::types::LirType::F64 => 2,
            crate::lir::types::LirType::Ptr => 3,
            crate::lir::types::LirType::I32 => 4,
            crate::lir::types::LirType::I16 => 5,
            crate::lir::types::LirType::I8 => 6,
            crate::lir::types::LirType::Bool => 7,
            crate::lir::types::LirType::FunctionRef => 8,
            crate::lir::types::LirType::EnvironmentRef => 9,
            crate::lir::types::LirType::DroppingEnvironmentRef => 10,
        }
    }
    let mut state = mix(OFFSET, b"loom.native.materialized-sum-layout.v1");
    state = mix(state, &layout.size.to_le_bytes());
    state = mix(state, &layout.alignment.to_le_bytes());
    state = mix(state, &layout.tag.offset.to_le_bytes());
    state = mix(state, &[layout.tag.left, layout.tag.right]);
    for region in &layout.variant_regions {
        state = mix(state, &region.base_offset.to_le_bytes());
        state = mix(state, &region.size.to_le_bytes());
        state = mix(state, &region.alignment.to_le_bytes());
        state = mix(state, &(region.component_range.start as u64).to_le_bytes());
        state = mix(state, &(region.component_range.end as u64).to_le_bytes());
        state = mix(state, &(region.memory.len() as u64).to_le_bytes());
        for field in &region.memory {
            state = mix(state, &(field.path.len() as u64).to_le_bytes());
            for component in &field.path {
                state = mix(state, &component.to_le_bytes());
            }
            state = mix(state, &[type_tag(field.ty)]);
            state = mix(state, &field.offset.to_le_bytes());
            state = mix(state, &field.alignment.to_le_bytes());
        }
        state = mix(state, &(region.owned_components.len() as u64).to_le_bytes());
        for component in &region.owned_components {
            state = mix(state, &component.to_le_bytes());
        }
    }
    state
}

#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct DecodedFatalEvidence {
    pub(crate) event: FatalEvidenceEventKind,
    pub(crate) callback_mode: FatalCallbackMode,
    pub(crate) sequence: u32,
    pub(crate) backend_function_identity: u32,
    pub(crate) layout: u32,
    pub(crate) canonical_layout_fingerprint: u64,
    pub(crate) observed_tag: u32,
}

#[cfg(test)]
#[derive(Clone, Copy)]
pub(crate) struct ExpectedFatalEvidence {
    pub(crate) callback_mode: FatalCallbackMode,
    pub(crate) backend_function_identity: u32,
    pub(crate) layout: u32,
    pub(crate) canonical_layout_fingerprint: u64,
    pub(crate) observed_tag: u32,
}

#[cfg(test)]
pub(crate) fn validate_fatal_proof(
    bytes: &[u8],
    expected: ExpectedFatalEvidence,
) -> Result<DecodedFatalEvidence, String> {
    let records = decode_fatal_evidence(bytes)?;
    let [record] = records.as_slice() else {
        return Err("fatal proof must contain exactly one record".into());
    };
    if record.event != FatalEvidenceEventKind::FatalAbortInvoked {
        return Err("fatal proof contains a non-fatal event".into());
    }
    if record.sequence != 0 {
        return Err("fatal proof sequence does not begin at zero".into());
    }
    if record.callback_mode != expected.callback_mode {
        return Err("fatal proof callback mode is wrong".into());
    }
    if record.backend_function_identity != expected.backend_function_identity {
        return Err("fatal proof function identity is wrong".into());
    }
    if record.layout != expected.layout {
        return Err("fatal proof layout identity is wrong".into());
    }
    if record.canonical_layout_fingerprint != expected.canonical_layout_fingerprint {
        return Err("fatal proof layout fingerprint is wrong".into());
    }
    if record.observed_tag != expected.observed_tag {
        return Err("fatal proof observed tag is wrong".into());
    }
    Ok(*record)
}

#[cfg(test)]
pub(crate) fn decode_fatal_evidence(bytes: &[u8]) -> Result<Vec<DecodedFatalEvidence>, String> {
    if bytes.is_empty() {
        return Err("fatal evidence is empty".into());
    }
    if bytes.len() % FATAL_EVIDENCE_RECORD_LENGTH != 0 {
        return Err("fatal evidence has a partial record or trailing bytes".into());
    }
    let mut records = Vec::with_capacity(bytes.len() / FATAL_EVIDENCE_RECORD_LENGTH);
    for record in bytes.chunks_exact(FATAL_EVIDENCE_RECORD_LENGTH) {
        if record[0..8] != FATAL_EVIDENCE_MAGIC {
            return Err("fatal evidence magic is invalid".into());
        }
        let read_u32 = |offset: usize| {
            u32::from_le_bytes([
                record[offset],
                record[offset + 1],
                record[offset + 2],
                record[offset + 3],
            ])
        };
        if read_u32(8) != FATAL_EVIDENCE_VERSION {
            return Err("fatal evidence version is unsupported".into());
        }
        if read_u32(12) as usize != FATAL_EVIDENCE_RECORD_LENGTH {
            return Err("fatal evidence record length is invalid".into());
        }
        let event = match read_u32(16) {
            1 => FatalEvidenceEventKind::FatalAbortInvoked,
            2 => FatalEvidenceEventKind::UnexpectedCleanupInvoked,
            3 => FatalEvidenceEventKind::NativeCallReturned,
            4 => FatalEvidenceEventKind::ChildRustPanic,
            _ => return Err("fatal evidence event kind is unknown".into()),
        };
        let callback_mode = match read_u32(20) {
            1 => FatalCallbackMode::ProductionAbort,
            2 => FatalCallbackMode::ReturningAbortStub,
            _ => return Err("fatal evidence callback mode is unknown".into()),
        };
        if read_u32(28) != 0 {
            return Err("fatal evidence reserved field is nonzero".into());
        }
        let fingerprint = u64::from_le_bytes([
            record[40], record[41], record[42], record[43], record[44], record[45], record[46],
            record[47],
        ]);
        records.push(DecodedFatalEvidence {
            event,
            callback_mode,
            sequence: read_u32(24),
            backend_function_identity: read_u32(32),
            layout: read_u32(36),
            canonical_layout_fingerprint: fingerprint,
            observed_tag: read_u32(48),
        });
    }
    Ok(records)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_record_is_little_endian_and_pointer_free() {
        let bytes = encode_record(
            FatalEvidenceEventKind::FatalAbortInvoked,
            FatalCallbackMode::ReturningAbortStub,
            0,
            0x1122_3344,
            0x5566_7788,
            0x0102_0304_0506_0708,
            0xf123_4567,
        );
        assert_eq!(&bytes[0..8], b"LOOMFATL");
        assert_eq!(&bytes[32..36], &[0x44, 0x33, 0x22, 0x11]);
        assert_eq!(&bytes[36..40], &[0x88, 0x77, 0x66, 0x55]);
        assert_eq!(&bytes[40..48], &[8, 7, 6, 5, 4, 3, 2, 1]);
        assert_eq!(&bytes[48..52], &[0x67, 0x45, 0x23, 0xf1]);
    }

    #[test]
    fn malformed_records_fail_closed_without_panicking() {
        let valid = encode_record(
            FatalEvidenceEventKind::FatalAbortInvoked,
            FatalCallbackMode::ProductionAbort,
            0,
            7,
            3,
            11,
            0xf123_4567,
        );
        let mut cases = vec![Vec::new(), valid[..17].to_vec()];
        for (offset, value) in [(0, 0), (8, 2), (12, 0), (16, 99), (20, 99), (28, 1)] {
            let mut bytes = valid;
            bytes[offset..offset + 4].copy_from_slice(&u32::to_le_bytes(value));
            cases.push(bytes.to_vec());
        }
        let mut duplicate = valid.to_vec();
        duplicate.extend_from_slice(&valid);
        assert_eq!(decode_fatal_evidence(&duplicate).unwrap().len(), 2);
        let mut trailing = valid.to_vec();
        trailing.push(0);
        cases.push(trailing);
        for bytes in cases {
            assert!(decode_fatal_evidence(&bytes).is_err());
        }
    }

    #[test]
    fn proof_validation_rejects_duplicates_events_and_identity_mismatches() {
        let expected = ExpectedFatalEvidence {
            callback_mode: FatalCallbackMode::ProductionAbort,
            backend_function_identity: 7,
            layout: 3,
            canonical_layout_fingerprint: 11,
            observed_tag: 0xf1,
        };
        let valid = encode_record(
            FatalEvidenceEventKind::FatalAbortInvoked,
            expected.callback_mode,
            0,
            expected.backend_function_identity,
            expected.layout,
            expected.canonical_layout_fingerprint,
            expected.observed_tag,
        );
        assert!(validate_fatal_proof(&valid, expected).is_ok());
        let mut duplicate = valid.to_vec();
        duplicate.extend_from_slice(&valid);
        assert!(validate_fatal_proof(&duplicate, expected).is_err());
        for event in [
            FatalEvidenceEventKind::UnexpectedCleanupInvoked,
            FatalEvidenceEventKind::NativeCallReturned,
            FatalEvidenceEventKind::ChildRustPanic,
        ] {
            let bytes = encode_record(event, expected.callback_mode, 0, 7, 3, 11, 0xf1);
            assert!(validate_fatal_proof(&bytes, expected).is_err());
        }
        let mutations = [
            ExpectedFatalEvidence {
                callback_mode: FatalCallbackMode::ReturningAbortStub,
                ..expected
            },
            ExpectedFatalEvidence {
                backend_function_identity: 8,
                ..expected
            },
            ExpectedFatalEvidence {
                layout: 4,
                ..expected
            },
            ExpectedFatalEvidence {
                canonical_layout_fingerprint: 12,
                ..expected
            },
            ExpectedFatalEvidence {
                observed_tag: 0xf2,
                ..expected
            },
        ];
        for wrong in mutations {
            assert!(validate_fatal_proof(&valid, wrong).is_err());
        }
        let nonzero_sequence = encode_record(
            FatalEvidenceEventKind::FatalAbortInvoked,
            expected.callback_mode,
            1,
            7,
            3,
            11,
            0xf1,
        );
        assert!(validate_fatal_proof(&nonzero_sequence, expected).is_err());
    }

    #[test]
    fn fatal_callback_authority_is_invocation_local_and_nonconfigurable_in_production() {
        let runtime = include_str!("runtime.rs");
        let emitter = include_str!("emitter.rs");
        let module = include_str!("mod.rs");
        assert!(runtime.contains("fatal_evidence: Option<NonNull<NativeFatalEvidenceSink>>"));
        assert!(runtime.contains("std::process::abort()"));
        assert!(runtime.contains("const _: NativeAbortInvalidSumTag = abort_invalid_sum_tag"));
        assert!(
            runtime.contains("const _: NativeAbortInvalidSumTag = returning_abort_invalid_sum_tag")
        );
        assert!(emitter.contains("FatalCallbackBinding::Production"));
        assert!(emitter.contains("ReturningTestStub"));
        assert!(emitter.contains("builder.ins().trap(TrapCode::unwrap_user(2))"));
        assert!(!module.contains("pub fn compile_with_fatal"));
        for source in [runtime, emitter, include_str!("fatal_evidence.rs")] {
            assert!(!source.contains(concat!("thread_", "local!")));
            assert!(!source.contains(concat!("static", " mut")));
            assert!(!source.contains(concat!("GLOBAL_", "FATAL")));
        }
    }
}
