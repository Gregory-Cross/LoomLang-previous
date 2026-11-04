use super::*;

#[test]
fn capture_preserves_value_and_nested_time_partition() {
    let (value, report) = capture(|| {
        let _outer = Span::family(Family::Validation, Phase::Validation);
        {
            let _child = Span::enter(Phase::Limits);
        }
        17
    });
    assert_eq!(value, 17);
    let report = report.unwrap();
    assert_eq!(report.flags, 0);
    let outer = report.buckets[Family::Validation as usize][Phase::Validation as usize];
    let child = report.buckets[Family::Validation as usize][Phase::Limits as usize];
    assert_eq!(
        (outer.entered, outer.closed, child.entered, child.closed),
        (1, 1, 1, 1)
    );
    assert_eq!(outer.inclusive_ns, outer.self_ns + child.inclusive_ns);
    assert_eq!(report.clock_reads, 6); // invocation parent, validation parent, child
}

#[test]
fn nested_capture_preserves_result_and_marks_attribution_only() {
    let (value, report) = capture(|| capture(|| Err::<(), _>("first status")));
    assert_eq!(value.0, Err("first status"));
    assert!(value.1.is_none());
    assert_eq!(report.unwrap().flags & 16, 16);
}

#[test]
fn repeated_snapshots_remain_cumulative_samples() {
    let (_, report) = capture(|| {
        steps(StepPoint::SourceEnter, 7);
        steps(StepPoint::SourceExit, 11);
        steps(StepPoint::SourceExit, 19);
    });
    let report = report.unwrap();
    assert_eq!(report.steps[StepPoint::SourceEnter as usize].first, Some(7));
    let sample = report.steps[StepPoint::SourceExit as usize];
    assert_eq!(
        (sample.first, sample.last, sample.samples),
        (Some(11), Some(19), 2)
    );
}

#[test]
fn overflow_invalidates_diagnostics_without_changing_return() {
    let (value, report) = capture(|| {
        let spans: [_; DEPTH] = std::array::from_fn(|_| Span::enter(Phase::Limits));
        let extra = Span::enter(Phase::Limits);
        drop(extra);
        // Array elements drop in index order, so close explicitly in reverse.
        for span in IntoIterator::into_iter(spans).rev() {
            drop(span);
        }
        "unchanged"
    });
    assert_eq!(value, "unchanged");
    assert_ne!(report.unwrap().flags & 1, 0);
}

#[test]
fn panic_unwind_resets_collection_without_swallowing_panic() {
    let caught = std::panic::catch_unwind(|| {
        capture(|| {
            let _span = Span::enter(Phase::Limits);
            panic!("original panic")
        })
    });
    assert!(caught.is_err());
    let (value, report) = capture(|| 9);
    assert_eq!(value, 9);
    assert_eq!(report.unwrap().flags, 0);
}

#[test]
fn span_budget_caps_clock_reads_without_changing_value() {
    let (value, report) = capture(|| {
        for _ in 0..MAX_SPANS + 1 {
            let _span = Span::enter(Phase::Limits);
        }
        23
    });
    let report = report.unwrap();
    assert_eq!(value, 23);
    assert_ne!(report.flags & 128, 0);
    assert_eq!(report.span_starts, MAX_SPANS);
    assert_eq!(report.clock_reads, 2 * MAX_SPANS);
}

#[test]
fn first_error_and_existing_owner_drop_order_survive() {
    struct Owner<'a>(&'a Cell<u32>, u32);
    impl Drop for Owner<'_> {
        fn drop(&mut self) {
            self.0.set(self.0.get() * 10 + self.1);
        }
    }
    fn row(log: &Cell<u32>) -> Result<(), &'static str> {
        let _one = Owner(log, 1);
        let _two = Owner(log, 2);
        Err("original first error")
    }
    let baseline_log = Cell::new(0);
    let baseline = row(&baseline_log);
    let observed_log = Cell::new(0);
    let (observed, report) = capture(|| {
        let _span = Span::enter(Phase::Prepared);
        row(&observed_log)
    });
    assert_eq!(baseline, observed);
    assert_eq!(baseline_log.get(), 21);
    assert_eq!(observed_log.get(), 21);
    assert_eq!(report.unwrap().flags, 0);
}

#[test]
fn abandoned_token_cannot_write_into_next_capture() {
    let (token, report) = capture(|| Span::enter(Phase::Limits));
    assert_ne!(report.unwrap().flags & 8, 0);
    let (value, report) = capture(|| {
        drop(token);
        31
    });
    assert_eq!(value, 31);
    assert_eq!(report.unwrap().flags, 0);
}
