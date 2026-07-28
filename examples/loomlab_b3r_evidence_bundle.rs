use Loom::loomlab::atomic_metric::ExecutorBudget;
use Loom::loomlab::experiment::{
    B3rAttemptTerminationV2, B3rEvidenceBundleWriterV2, B3rExecutionAttemptV2,
    B3rPhysicalEvaluationConfig, B3rProgressLog, finalize_b3r_evidence_bundle_v2,
    verify_complete_b3r_evidence_bundle_v2,
};
use Loom::loomlab::metrics::WorkUnits;
use Loom::loomlab::tsp::TspCorpusConfig;
use std::io::Write;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};

fn main() {
    install_panic_hook();
    let args = std::env::args().collect::<Vec<_>>();
    let bundle = PathBuf::from(
        option(&args, "--bundle").unwrap_or_else(|| "target/loomlab-atomic-metric-b3r-v2".into()),
    );
    let config = TspCorpusConfig::structural_extremes_v2();
    if args.iter().any(|arg| arg == "--verify-only") {
        let complete = verify_complete_b3r_evidence_bundle_v2(&bundle, &config)
            .expect("independently verify complete B3r v2 evidence bundle");
        eprintln!(
            "B3R_V2_VERIFIED semantic_root={}",
            complete.semantic_bundle_root.hexadecimal()
        );
        std::io::stderr().flush().ok();
        return;
    }

    let workers = option(&args, "--workers")
        .map(|value| value.parse::<usize>().expect("positive worker count"))
        .and_then(NonZeroUsize::new)
        .unwrap_or_else(|| NonZeroUsize::new(16).unwrap());
    let writer_guard = B3rEvidenceBundleWriterV2::open(&bundle, &config)
        .expect("open or resume B3r v2 evidence bundle");
    let verified_at_start = writer_guard
        .verified_instance_prefix()
        .expect("verify contiguous instance shard prefix")
        .len();
    let attempt_ordinal = writer_guard
        .next_attempt_ordinal()
        .expect("allocate attempt ordinal");
    let progress_path = bundle
        .join("attempts")
        .join(format!("attempt-{attempt_ordinal:04}-progress.ndjson"));
    // The harness owns this process environment before worker creation.
    unsafe {
        std::env::set_var("LOOMLAB_B3R_PROGRESS_PATH", &progress_path);
    }
    let progress = B3rProgressLog::stderr();
    let budget = ExecutorBudget {
        max_states_expanded: 20,
        max_admissible_actions_measured: 10_000_000,
        max_metric_work: WorkUnits(1_000_000_000),
        max_frontier_states: 1,
        wall_clock_timeout: None,
    };
    let started_unix_millis = unix_millis();
    let toolchain = std::env::var("RUSTUP_TOOLCHAIN").unwrap_or_else(|_| "unknown".into());
    let resume_reason = if verified_at_start == 0 {
        "fresh".to_string()
    } else {
        "verified_contiguous_prefix".to_string()
    };
    let started_attempt = B3rExecutionAttemptV2 {
        schema_version: 2,
        attempt_ordinal,
        experiment_hash: writer_guard.manifest.experiment_hash,
        schedule_version: 1,
        requested_workers: u16::try_from(workers.get()).expect("bounded worker count"),
        verified_shards_at_start: u32::try_from(verified_at_start).expect("bounded shard count"),
        new_shards_published: 0,
        retained_shard_count: u32::try_from(verified_at_start).expect("bounded shard count"),
        estimated_retained_evidence_bytes: 0,
        peak_instance_shard_bytes: 0,
        process_id: std::process::id(),
        host: std::env::var("COMPUTERNAME").unwrap_or_else(|_| "unknown".into()),
        target: std::env::consts::ARCH.into(),
        toolchain: toolchain.clone(),
        started_unix_millis,
        finished_unix_millis: None,
        resume_reason: resume_reason.clone(),
        termination: B3rAttemptTerminationV2::Running,
    };
    writer_guard
        .publish_attempt_started(&started_attempt)
        .expect("publish immutable B3r v2 attempt start provenance");
    writer_guard
        .evaluate_missing_instance_shards(
            &config,
            budget,
            B3rPhysicalEvaluationConfig {
                schedule_version: 1,
                workers,
            },
            progress,
        )
        .expect("evaluate and atomically publish missing B3r v2 shards");
    let complete = finalize_b3r_evidence_bundle_v2(&writer_guard, &config, budget, progress)
        .expect("verify, audit, and complete B3r v2 evidence bundle");
    let (retained_shard_count, retained_bytes, peak_shard_bytes) = writer_guard
        .memory_telemetry()
        .expect("collect physical evidence telemetry");
    writer_guard
        .publish_attempt(&B3rExecutionAttemptV2 {
            schema_version: 2,
            attempt_ordinal,
            experiment_hash: writer_guard.manifest.experiment_hash,
            schedule_version: 1,
            requested_workers: u16::try_from(workers.get()).expect("bounded worker count"),
            verified_shards_at_start: u32::try_from(verified_at_start)
                .expect("bounded shard count"),
            new_shards_published: retained_shard_count
                .checked_sub(u32::try_from(verified_at_start).expect("bounded shard count"))
                .expect("verified prefix cannot exceed final shard count"),
            retained_shard_count,
            estimated_retained_evidence_bytes: retained_bytes,
            peak_instance_shard_bytes: peak_shard_bytes,
            process_id: std::process::id(),
            host: std::env::var("COMPUTERNAME").unwrap_or_else(|_| "unknown".into()),
            target: std::env::consts::ARCH.into(),
            toolchain,
            started_unix_millis,
            finished_unix_millis: Some(unix_millis()),
            resume_reason,
            termination: B3rAttemptTerminationV2::Completed,
        })
        .expect("publish physical attempt provenance");
    eprintln!(
        "B3R_V2_COMPLETE bundle={} semantic_root={}",
        absolute_display(&bundle),
        complete.semantic_bundle_root.hexadecimal()
    );
    std::io::stderr().flush().ok();
}

fn install_panic_hook() {
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        eprintln!("[B3R PANIC] {info}");
        let _ = std::io::stderr().flush();
        default(info);
    }));
}

fn absolute_display(path: &Path) -> String {
    path.canonicalize()
        .unwrap_or_else(|_| path.to_path_buf())
        .display()
        .to_string()
}

fn option(args: &[String], name: &str) -> Option<String> {
    args.windows(2)
        .find_map(|pair| (pair[0] == name).then(|| pair[1].clone()))
}

fn unix_millis() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("system clock after Unix epoch")
        .as_millis()
}
