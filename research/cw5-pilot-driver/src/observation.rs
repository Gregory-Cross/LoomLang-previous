use std::time::Instant;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotObserved {
    MissingCollector,
    PhysicalDrop,
    ProcessTree,
    NativeInstructions,
    DeniedOperand,
    Serialization,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HostSample {
    pub monotonic_ns: u64,
    pub uncertainty_ns: Option<u64>,
    pub cpu_ns: Option<u64>,
    /// Selected collector must report peak committed bytes for the complete
    /// non-breakaway tree, including exited descendants; a sampled own-process
    /// working set is insufficient. No implementation is bundled here.
    pub process_tree_memory_bytes: Option<u64>,
    pub transport_bytes: Option<u64>,
}

/// The selected host implementation and its profile must be independently
/// reviewed. These observations never authenticate a mathematical result.
pub trait Host {
    fn clock_profile(&self) -> &str;
    fn collector_profile(&self) -> &str;
    /// Required only by the explicit external-hard-v1 profile. An on-return
    /// receiving deadline cannot support a physical completion/kill claim.
    /// A true value is a provider assertion requiring independent qualification.
    fn hard_deadlines_enforced(&self) -> bool {
        false
    }
    fn sample(&mut self) -> Result<HostSample, &'static str>;
}

/// Actual monotonic elapsed clock; deliberately makes no CPU/RAM/tree claim.
/// Trace-only profiles retain None as NOT_OBSERVED; full collection refuses it.
/// This provider does not qualify or authorize a Development launch.
pub struct StdHost {
    start: Instant,
}
impl StdHost {
    pub fn new() -> Self {
        Self {
            start: Instant::now(),
        }
    }
}
impl Default for StdHost {
    fn default() -> Self {
        Self::new()
    }
}
impl Host for StdHost {
    fn clock_profile(&self) -> &str {
        "std-instant-v1"
    }
    fn collector_profile(&self) -> &str {
        "NOT_OBSERVED"
    }
    fn sample(&mut self) -> Result<HostSample, &'static str> {
        let monotonic_ns =
            u64::try_from(self.start.elapsed().as_nanos()).map_err(|_| "clock overflow")?;
        Ok(HostSample {
            monotonic_ns,
            uncertainty_ns: None,
            cpu_ns: None,
            process_tree_memory_bytes: None,
            transport_bytes: None,
        })
    }
}
