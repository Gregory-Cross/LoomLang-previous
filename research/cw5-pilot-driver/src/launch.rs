//! Exact Development-only PD-5 custody gate. No D5 or paired pilot authority.
//! Five fields are bound after the build, so the binary embeds the template,
//! never a circular hash of a profile containing its own executable hash.
use crate::{digest, profile::Profile};
use std::{collections::BTreeMap, fs::File, io::Read, path::Path};

pub const APPROVED_TEMPLATE: &str = include_str!("../APPROVED_DEVELOPMENT_PROFILE.txt");
pub const POST_BUILD_FIELDS: [&str; 5] = [
    "frozen_driver_path",
    "frozen_driver_sha256",
    "kernel_layout",
    "reference_layout",
    "pilot_invocation_argv",
];
pub const OWNER_RECORD: &str = "8e19cbaaede1ffbee31827431d4188bf58b4c7bb83d7319b70ad65500bde1713";
pub const MORNING_RECORD: &str = "06fc329ac1ba869958ce3f6be38fd0685db9f682a07e5190fc095d8cd1c0330e";
pub const C_REVIEW: &str = "d5589a6f1a4a54321a58db665112cdf8610497839083c21f653c2de6feca4ce4";
pub const B_REVIEW: &str = "0d4ad791969b5aba10af1d31d312c6837507166eee2402e94e935265a9a95b83";
pub const INPUT_CAP: usize = 65_536;
pub const ARTIFACT_CAP: usize = 268_435_456;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LaunchFailure {
    HeldMode,
    InputCap,
    Malformed,
    MissingPostBuild(&'static str),
    ChangedValue(&'static str),
    ProfileHash,
    MissingCustody,
    CustodyHash,
    ArtifactBinding,
    ArgvBinding,
    LayoutBinding,
    Io(std::io::ErrorKind),
    Allocation,
    Profile(crate::profile::ProfileFailure),
}

pub struct ApprovedLaunch {
    profile: Profile,
    profile_hash: [u8; 32],
    custody_hash: [u8; 32],
}
impl std::fmt::Debug for ApprovedLaunch {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ApprovedLaunch")
            .field("profile_hash", &self.profile_hash)
            .finish_non_exhaustive()
    }
}
impl ApprovedLaunch {
    pub fn profile(&self) -> &Profile {
        &self.profile
    }
    pub fn profile_hash(&self) -> [u8; 32] {
        self.profile_hash
    }
    pub fn custody_hash(&self) -> [u8; 32] {
        self.custody_hash
    }
}

struct ObservedBuild {
    fields: [String; 5],
}

/// Layout values describe initialized Rust representations on this target,
/// never allocator metadata, live peak RAM or a physical collector.
pub fn kernel_layout() -> String {
    use cw4a_reference::{
        Counters, Instance, KernelBudget, Meter, NumericProfile, PreparedInequality,
    };
    format!(
        "usize={};i128={};KernelBudget={};Counters={};Meter={};NumericProfile={};Instance={};PreparedInequality={}",
        std::mem::size_of::<usize>(),
        std::mem::size_of::<i128>(),
        std::mem::size_of::<KernelBudget>(),
        std::mem::size_of::<Counters>(),
        std::mem::size_of::<Meter>(),
        std::mem::size_of::<NumericProfile>(),
        std::mem::size_of::<Instance<'static>>(),
        std::mem::size_of::<PreparedInequality>()
    )
}
pub fn reference_layout() -> String {
    use cw4a_reference::reference_control::{
        ReceivedInequality, ReferenceContext, ReferenceControl, ReferenceProfile, ReferenceRequest,
        ReferenceResponse, Snapshot,
    };
    use loom_external_tsp_checker::model::{
        AtomCertificate, Contribution, Cut, OneTreeCertificate, TourCertificate,
    };
    format!(
        "usize={};ReferenceControl={};ReferenceContext={};ReferenceProfile={};ReferenceRequest={};ReferenceResponse={};ReceivedInequality={};Snapshot={};AtomCertificate={};Contribution={};Cut={};OneTreeCertificate={};TourCertificate={};Event={};AttemptReport={}",
        std::mem::size_of::<usize>(),
        std::mem::size_of::<ReferenceControl>(),
        std::mem::size_of::<ReferenceContext>(),
        std::mem::size_of::<ReferenceProfile>(),
        std::mem::size_of::<ReferenceRequest>(),
        std::mem::size_of::<ReferenceResponse>(),
        std::mem::size_of::<ReceivedInequality>(),
        std::mem::size_of::<Snapshot>(),
        std::mem::size_of::<AtomCertificate>(),
        std::mem::size_of::<Contribution>(),
        std::mem::size_of::<Cut>(),
        std::mem::size_of::<OneTreeCertificate>(),
        std::mem::size_of::<TourCertificate>(),
        std::mem::size_of::<crate::driver::Event>(),
        std::mem::size_of::<crate::driver::AttemptReport>()
    )
}

fn rows(text: &str) -> Result<BTreeMap<&str, &str>, LaunchFailure> {
    if text.len() > INPUT_CAP {
        return Err(LaunchFailure::InputCap);
    }
    let mut m = BTreeMap::new();
    for row in text
        .lines()
        .filter(|s| !s.is_empty() && !s.starts_with('#'))
    {
        let (k, v) = row.split_once('=').ok_or(LaunchFailure::Malformed)?;
        if v.is_empty() || m.insert(k, v).is_some() {
            return Err(LaunchFailure::Malformed);
        }
    }
    Ok(m)
}
fn materialize(build: &ObservedBuild) -> Result<String, LaunchFailure> {
    let mut text = APPROVED_TEMPLATE.to_owned();
    for (key, value) in POST_BUILD_FIELDS.iter().zip(&build.fields) {
        if value.is_empty() || value.contains(['\r', '\n']) || value.contains("{{POST_BUILD:") {
            return Err(LaunchFailure::MissingPostBuild(key));
        }
        text = text.replace(&format!("{{{{POST_BUILD:{key}}}}}"), value);
    }
    if text.len() > INPUT_CAP {
        return Err(LaunchFailure::InputCap);
    }
    Ok(text)
}
fn custody_text(build: &ObservedBuild, expected: &str) -> String {
    let mut m = BTreeMap::new();
    m.insert("schema", "cw5-post-build-custody-v1".to_owned());
    m.insert("purpose", "PD-5-static-qualification-only".to_owned());
    m.insert(
        "profile_template_sha256",
        digest::hex(digest::sha256(APPROVED_TEMPLATE.as_bytes())),
    );
    m.insert(
        "profile_sha256",
        digest::hex(digest::sha256(expected.as_bytes())),
    );
    m.insert("owner_record_sha256", OWNER_RECORD.to_owned());
    m.insert("morning_record_sha256", MORNING_RECORD.to_owned());
    m.insert("c_review_output_sha256", C_REVIEW.to_owned());
    m.insert("b_review_output_sha256", B_REVIEW.to_owned());
    for (key, value) in POST_BUILD_FIELDS.iter().zip(&build.fields) {
        m.insert(*key, value.clone());
    }
    m.into_iter().map(|(k, v)| format!("{k}={v}\n")).collect()
}

fn verify_observed(
    text: &str,
    custody: Option<&str>,
    build: &ObservedBuild,
) -> Result<ApprovedLaunch, LaunchFailure> {
    let supplied = rows(text)?;
    if supplied.get("mode") != Some(&"development") {
        return Err(LaunchFailure::HeldMode);
    }
    for key in POST_BUILD_FIELDS {
        if supplied
            .get(key)
            .is_none_or(|v| v.is_empty() || v.contains("{{POST_BUILD:") || *v == "UNSELECTED")
        {
            return Err(LaunchFailure::MissingPostBuild(key));
        }
    }
    let expected = materialize(build)?;
    let approved = rows(&expected)?;
    if supplied.len() != 80 || approved.len() != 80 {
        return Err(LaunchFailure::Malformed);
    }
    for &key in crate::profile::SELECTED_FIELDS
        .iter()
        .chain(crate::profile::EXTRA_FIELDS)
    {
        if supplied.get(key) != approved.get(key) {
            return Err(match key {
                "frozen_driver_path" | "frozen_driver_sha256" => LaunchFailure::ArtifactBinding,
                "pilot_invocation_argv" => LaunchFailure::ArgvBinding,
                "kernel_layout" | "reference_layout" => LaunchFailure::LayoutBinding,
                _ => LaunchFailure::ChangedValue(key),
            });
        }
    }
    let expected_hash = digest::sha256(expected.as_bytes());
    if digest::sha256(text.as_bytes()) != expected_hash {
        return Err(LaunchFailure::ProfileHash);
    }
    let receipt = custody.ok_or(LaunchFailure::MissingCustody)?;
    if receipt.len() > INPUT_CAP {
        return Err(LaunchFailure::InputCap);
    }
    // Receipt fields are mechanically derived and independently compared. A
    // caller-supplied expected hash or approval tag never authorizes a change.
    if digest::sha256(receipt.as_bytes())
        != digest::sha256(custody_text(build, &expected).as_bytes())
    {
        return Err(LaunchFailure::CustodyHash);
    }
    let profile = Profile::parse(text, INPUT_CAP).map_err(LaunchFailure::Profile)?;
    Ok(ApprovedLaunch {
        profile,
        profile_hash: expected_hash,
        custody_hash: digest::sha256(receipt.as_bytes()),
    })
}

fn artifact_bytes(path: &Path) -> Result<Vec<u8>, LaunchFailure> {
    let mut f = File::open(path).map_err(|e| LaunchFailure::Io(e.kind()))?;
    let len = usize::try_from(f.metadata().map_err(|e| LaunchFailure::Io(e.kind()))?.len())
        .map_err(|_| LaunchFailure::InputCap)?;
    if len == 0 || len > ARTIFACT_CAP {
        return Err(LaunchFailure::InputCap);
    }
    let mut bytes = Vec::new();
    bytes
        .try_reserve_exact(len)
        .map_err(|_| LaunchFailure::Allocation)?;
    let mut buffer = [0u8; 8192];
    while bytes.len() < len {
        let take = (len - bytes.len()).min(buffer.len());
        let n = f
            .read(&mut buffer[..take])
            .map_err(|e| LaunchFailure::Io(e.kind()))?;
        if n == 0 {
            return Err(LaunchFailure::ArtifactBinding);
        }
        bytes.extend_from_slice(&buffer[..n]);
    }
    let mut probe = [0u8; 1];
    if f.read(&mut probe)
        .map_err(|e| LaunchFailure::Io(e.kind()))?
        != 0
    {
        return Err(LaunchFailure::InputCap);
    }
    Ok(bytes)
}

/// Observation-only command used by the writer after the build. It binds the
/// exact spelling returned by this process, with no path normalization.
pub fn binding_probe() -> Result<String, LaunchFailure> {
    let exe = std::env::current_exe().map_err(|e| LaunchFailure::Io(e.kind()))?;
    let path = exe.to_str().ok_or(LaunchFailure::ArtifactBinding)?;
    let artifact = artifact_bytes(&exe)?;
    Ok(format!(
        "frozen_driver_path={path}\nfrozen_driver_sha256={}\nkernel_layout={}\nreference_layout={}\n",
        digest::hex(digest::sha256(&artifact)),
        kernel_layout(),
        reference_layout()
    ))
}

/// Observe this process directly, not a caller's claimed executable/layout/argv.
/// All setup, receipt and artifact reads are cold/external costs, NOT_OBSERVED
/// physically, and must be included once in the writer's external run receipt.
pub fn authorize(text: &str, custody: Option<&str>) -> Result<ApprovedLaunch, LaunchFailure> {
    let args = std::env::args().collect::<Vec<_>>();
    let exe = std::env::current_exe().map_err(|e| LaunchFailure::Io(e.kind()))?;
    let path = exe.to_str().ok_or(LaunchFailure::ArtifactBinding)?;
    if args.len() != 7
        || args[0] != path
        || args[1] != "--profile"
        || args[3] != "--profile-cap-bytes"
        || args[4] != INPUT_CAP.to_string()
        || args[5] != "--artifact-cap-bytes"
        || args[6] != ARTIFACT_CAP.to_string()
        || !Path::new(&args[2]).is_absolute()
    {
        return Err(LaunchFailure::ArgvBinding);
    }
    let artifact = artifact_bytes(&exe)?;
    let build = ObservedBuild {
        fields: [
            path.to_owned(),
            digest::hex(digest::sha256(&artifact)),
            kernel_layout(),
            reference_layout(),
            args.join("\u{1f}"),
        ],
    };
    verify_observed(text, custody, &build)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> (ObservedBuild, String, String) {
        // Simulated build only; this private verifier is unavailable to callers.
        let b = ObservedBuild {
            fields: [
                "C:\\test\\pilot.exe".into(),
                "a".repeat(64),
                kernel_layout(),
                reference_layout(),
                "TEST_ONLY_SIMULATED_ARGV".into(),
            ],
        };
        let text = materialize(&b).unwrap();
        let receipt = custody_text(&b, &text);
        (b, text, receipt)
    }
    #[test]
    fn approved_materialization_opens_only_static_development() {
        let (b, t, r) = fixture();
        let launch = verify_observed(&t, Some(&r), &b).unwrap();
        assert_eq!(
            launch.profile().kind(),
            crate::profile::RunKind::Development
        );
        assert_eq!(launch.profile_hash(), digest::sha256(t.as_bytes()));
        assert_eq!(
            crate::driver::require_launch(launch.profile()),
            Err(crate::driver::RunFailure::LaunchHeld)
        );
    }
    #[test]
    fn every_single_selected_value_mutation_refuses_even_with_coherent_receipt() {
        let (b, t, r) = fixture();
        verify_observed(&t, Some(&r), &b).unwrap();
        let m = rows(&t).unwrap();
        assert_eq!(m.len(), 80);
        for (key, value) in m {
            // Anchor the row: driver_work_cap is a suffix of batch_driver_work_cap.
            let mutated = t
                .lines()
                .map(|line| {
                    if line.starts_with(&format!("{key}=")) {
                        format!("{key}={value}-ALTERED\n")
                    } else {
                        format!("{line}\n")
                    }
                })
                .collect::<String>();
            assert_ne!(mutated, t);
            assert_eq!(
                t.lines()
                    .zip(mutated.lines())
                    .filter(|(a, b)| a != b)
                    .count(),
                1,
                "{key}"
            );
            let coherent = custody_text(&b, &mutated);
            for receipt in [&r, &coherent] {
                let error = verify_observed(&mutated, Some(receipt), &b).unwrap_err();
                match key {
                    "mode" => assert_eq!(error, LaunchFailure::HeldMode),
                    "frozen_driver_path" | "frozen_driver_sha256" => {
                        assert_eq!(error, LaunchFailure::ArtifactBinding)
                    }
                    "kernel_layout" | "reference_layout" => {
                        assert_eq!(error, LaunchFailure::LayoutBinding)
                    }
                    "pilot_invocation_argv" => assert_eq!(error, LaunchFailure::ArgvBinding),
                    _ => assert!(
                        matches!(error, LaunchFailure::ChangedValue(found) if found==key),
                        "{key}"
                    ),
                }
            }
        }
    }
    #[test]
    fn each_missing_post_build_binding_and_missing_custody_refuses() {
        let (b, t, r) = fixture();
        for key in POST_BUILD_FIELDS {
            let without = t
                .lines()
                .filter(|s| !s.starts_with(&format!("{key}=")))
                .map(|s| format!("{s}\n"))
                .collect::<String>();
            assert!(
                matches!(verify_observed(&without, Some(&r), &b), Err(LaunchFailure::MissingPostBuild(k)) if k==key)
            );
        }
        assert!(matches!(
            verify_observed(&t, None, &b),
            Err(LaunchFailure::MissingCustody)
        ));
        assert!(matches!(
            verify_observed(APPROVED_TEMPLATE, Some(&r), &b),
            Err(LaunchFailure::MissingPostBuild(_))
        ));
        assert!(matches!(
            verify_observed(&(t + "# extra\n"), Some(&r), &b),
            Err(LaunchFailure::ProfileHash)
        ));
    }
    #[test]
    fn held_modes_and_custody_mutations_never_launch() {
        let (b, t, r) = fixture();
        for mode in ["TEST_ONLY", "held", "assessment", "PASS", "D5"] {
            assert!(matches!(
                verify_observed(
                    &t.replace("mode=development", &format!("mode={mode}")),
                    Some(&r),
                    &b
                ),
                Err(LaunchFailure::HeldMode)
            ));
        }
        assert!(matches!(
            verify_observed(&t, Some(&(r + "ignored=1\n")), &b),
            Err(LaunchFailure::CustodyHash)
        ));
    }
    #[test]
    fn observed_artifact_layout_and_argv_cannot_be_substituted_by_receipt() {
        let (b, t, r) = fixture();
        for (index, expected) in [
            (0, LaunchFailure::ArtifactBinding),
            (1, LaunchFailure::ArtifactBinding),
            (2, LaunchFailure::LayoutBinding),
            (3, LaunchFailure::LayoutBinding),
            (4, LaunchFailure::ArgvBinding),
        ] {
            let mut changed = ObservedBuild {
                fields: b.fields.clone(),
            };
            changed.fields[index].push_str("-OTHER");
            assert_eq!(
                verify_observed(&t, Some(&r), &changed).unwrap_err(),
                expected
            );
        }
    }
    pub(crate) fn approved_fixture() -> ApprovedLaunch {
        let (b, t, r) = fixture();
        verify_observed(&t, Some(&r), &b).unwrap()
    }
}

#[cfg(test)]
pub(crate) fn approved_test_fixture() -> ApprovedLaunch {
    tests::approved_fixture()
}
