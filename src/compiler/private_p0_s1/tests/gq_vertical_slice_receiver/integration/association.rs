//! Candidate audit records, never producer authentication or compiler authority.
use super::*;
pub(super) const INTERPRETATION: &str = "a98c8a3c6680139066ed26b4d0eb2839931f6e1a53f2e84d8d4def02bf2cdb1e";
pub(super) const CORPUS: &str = "a04a99bd1614b52e7310b05bc423305b4285748e50ffb2a39365f6d7fdb96ef5";
pub(super) const FORMAT: &str = "canonical-s1-continuation-descent-v3";
fn implementation_record(id: &str) -> Value {
    json!([
        "gq-emitter-implementation-association",
        "1",
        ["implementation", id],
        ["target-profile", PROFILE],
        ["interpretation", INTERPRETATION],
        ["corpus", CORPUS],
        ["source-format", FORMAT]
    ])
}
pub(super) fn target(emission: &Value) -> Value {
    let mut v = serde_json::Map::new();
    for key in [
        "profile_id",
        "profile_registered",
        "interpretation_id",
        "corpus_id",
        "implementation_id",
        "implementation_association_id",
        "source_format",
    ] {
        v.insert(key.into(), emission[key].clone());
    }
    Value::Object(v)
}
fn baseline() -> Result<()> {
    let root = PathBuf::from(std::env::var("GQ_INPUT_DIR")?);
    let t: Value = serde_json::from_slice(&load(&root, "Q0_R2/TARGET_PROFILE.json")?)?;
    let c: Value = serde_json::from_slice(&load(&root, "Q0_R2/CONFORMANCE_CORPUS.json")?)?;
    for (record, id) in [
        (&t["record"], PROFILE),
        (&t["interpretation_record"], INTERPRETATION),
        (&c["record"], CORPUS),
    ] {
        let raw = canonical(&record["body"]);
        let hex = raw.iter().map(|b| format!("{b:02x}")).collect::<String>();
        require(
            record["id"] == id && digest(&raw) == id && record["canonical_bytes_hex"] == hex,
            Refusal::TargetAssociation,
        )?;
    }
    require(
        t["record"]["body"]
            .as_array()
            .ok_or(Refusal::TargetAssociation)?
            .contains(&json!(["interpretation", INTERPRETATION])),
        Refusal::TargetAssociation,
    )?;
    for dependency in t["interpretation_record"]["body"][2]
        .as_array()
        .ok_or(Refusal::TargetAssociation)?
        .iter()
        .chain(
            c["record"]["body"][4]
                .as_array()
                .ok_or(Refusal::TargetAssociation)?
                .iter(),
        )
    {
        let a = arr(dependency, 2)?;
        let name = text(&a[0])?;
        require(
            digest(&load(&root, &format!("Q0_R2/{name}"))?) == text(&a[1])?,
            Refusal::TargetAssociation,
        )?;
    }
    Ok(())
}
pub(super) fn check(s: &Submission, r: &Request) -> Result<()> {
    baseline()?;
    let root = PathBuf::from(std::env::var("GQ_INPUT_DIR")?);
    let descriptor = &s.implementation_binding;
    require(
        descriptor["implementation_id"] == s.implementation,
        Refusal::TargetAssociation,
    )?;
    let mut files = Vec::new();
    for name in [
        "asigma.py",
        "grammar.py",
        "wire.py",
        "bridge.py",
        "loom_text.py",
        "association.py",
        "emitter.py",
    ] {
        files.push(json!([name, digest(&load(&root, &format!("G_EMITTER/{name}"))?)]));
    }
    let implementation = json!(["gq-emitter-implementation", "1", files]);
    let id = digest(&canonical(&implementation));
    let association = implementation_record(&id);
    let association_id = digest(&canonical(&association));
    require(
        id == s.implementation
            && descriptor["implementation_record"] == implementation
            && descriptor["implementation_association"] == association
            && descriptor["implementation_association_id"] == association_id,
        Refusal::TargetAssociation,
    )?;
    for (key, value) in [
        ("profile_id", PROFILE),
        ("interpretation_id", INTERPRETATION),
        ("corpus_id", CORPUS),
        ("source_format", FORMAT),
    ] {
        require(
            descriptor[key] == value && s.emission[key] == value && s.target[key] == value,
            Refusal::TargetAssociation,
        )?;
    }
    let expected = json!([
        "gq-emitter-request-association",
        "1",
        ["request", parse(&s.request, MAX_RECORD)?],
        ["request-id", r.id],
        ["target-profile", PROFILE],
        ["interpretation", INTERPRETATION],
        ["corpus", CORPUS],
        ["implementation", id],
        ["implementation-association", association_id],
        ["source-sha256", digest(s.source.as_bytes())],
        ["constants-sha256", digest(&s.constants)]
    ]);
    require(
        parse(&s.association, MAX_RECORD)? == expected && s.association == canonical(&expected),
        Refusal::TargetAssociation,
    )?;
    require(
        s.emission["format"] == "gq-emission-candidate-v2"
            && s.emission["source_format"] == FORMAT
            && s.emission["implementation_id"] == id
            && s.emission["implementation_association"] == association
            && s.emission["implementation_association_id"] == association_id
            && s.target["implementation_association_id"] == association_id
            && s.emission["request_association_id"] == digest(&s.association)
            && s.emission["request_sha256"] == r.id
            && s.emission["grammar_id"] == r.grammar_id
            && s.emission["model_id"] == r.model_id
            && s.emission["observer_id"] == r.observer_id
            && s.emission["profile_registered"] == false
            && serde_json::from_slice::<Value>(&s.emission_bytes)? == s.emission,
        Refusal::TargetAssociation,
    )?;
    Ok(())
}
pub(super) struct InvocationContext {
    pub(super) initial_x: i64,
    pub(super) original_k: i64,
    pub(super) invocation_id: String,
    bytes: Vec<u8>,
    request_id: String,
    source_id: String,
    implementation_association: String,
    checker: String,
    template: String,
}
impl InvocationContext {
    pub(super) fn new(s: &Submission, r: &Request, bytes: &[u8]) -> Result<Self> {
        let (initial_x, original_k) = r.invocation(bytes)?;
        let root = PathBuf::from(std::env::var("GQ_INPUT_DIR")?);
        Ok(Self {
            initial_x,
            original_k,
            invocation_id: digest(bytes),
            bytes: bytes.to_vec(),
            request_id: r.id.clone(),
            source_id: digest(s.source.as_bytes()),
            implementation_association: text(&s.emission["implementation_association_id"])?.into(),
            checker: canonical::identity(),
            template: digest(&load(&root, "G_EMITTER/emitter.py")?),
        })
    }
    pub(super) fn identity(&self) -> String {
        digest(&canonical(&json!([
            "f-gq-private-invocation-context",
            "2",
            self.request_id,
            self.invocation_id,
            PROFILE,
            INTERPRETATION,
            CORPUS,
            COMPILER,
            self.source_id,
            self.implementation_association,
            self.checker,
            self.template,
            self.initial_x.to_string(),
            self.original_k.to_string()
        ])))
    }
    pub(super) fn validate(&self, source: &str, r: &Request) -> Result<()> {
        // Re-derive both scalars from the retained bytes and bound request.
        // These private bytes cannot be inspected correctly by a harness caller.
        let (initial_x, original_k) = r.invocation(&self.bytes)?;
        require(
            self.initial_x == initial_x
                && self.original_k == original_k
                && self.request_id == r.id
                && self.source_id == source
                && self.invocation_id == digest(&self.bytes)
                && self.checker == canonical::identity()
                && self.original_k >= 0
                && self.original_k <= r.summaries[r.root].n,
            Refusal::TargetAssociation,
        )
    }
}
