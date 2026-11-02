//! CP008, Codex C 0469's findings (Claude Q 0039): signature hints nested
//! 100,000 deep (C469-F01) and semantic errors under 100,001 pending
//! definitions (C469-F02) on a 512 KiB stack, through `derive` and through
//! the production driver, and cyclic hints under a timeout. These rows use
//! only APIs the parent df09857 also has.
use super::*;
use crate::compiler::mono_cat_phase::MonomorphizedMonoCatProgram;
use crate::compiler::pipeline::{EffectAuditPipeline, EffectAuditPipelineStage};
use crate::pcg::arena::{MonoCatGraph, SourceAnchor};
use crate::pcg::module::MonoCatDefinition;
use std::time::Duration;

const SMALL: usize = 512 * 1024;
/// The parent's walk and its context drop each take at least one native
/// call per level, at least an 8-byte return address, so 100,001 levels
/// need more than 781 KiB of stack (HANDOFF, C469 depth derivation).
const DEEP: u32 = 100_000;
const CAUSE: &str = "unsupported non-numeric constant 'not_numeric'";

/// Runs `work` on a 512 KiB thread and fails if it does not finish within
/// 300 s, so a hang fails the row instead of stalling the run.
fn on_small_stack<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> T {
    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::Builder::new()
        .stack_size(SMALL)
        .spawn(move || {
            let _ = sender.send(work());
        })
        .unwrap();
    receiver
        .recv_timeout(Duration::from_secs(300))
        .expect("the work must finish on a 512 KiB stack within 300 s")
}

fn definition(
    name: &str,
    root: MonoCatId,
    kind: DefinitionKind,
    parameters: u16,
) -> MonoCatDefinition {
    MonoCatDefinition {
        name: name.into(),
        kind,
        user_parameter_count: parameters,
        root,
        signature: None,
        provenance: SourceAnchor::Synthetic,
    }
}

fn node(graph: &mut MonoCatGraph, node: MonoCatNode) -> MonoCatId {
    graph.add_node(node, SourceAnchor::Synthetic)
}

/// One one-parameter identity function with the given hints.
fn hinted(
    structures: StructureGraph,
    source: StructureId,
    target: StructureId,
) -> MonomorphizedMonoCatProgram {
    let mut graph = MonoCatGraph::new();
    let root = node(&mut graph, MonoCatNode::CatIdentity);
    let mut module = MonoCatModule::new(graph);
    let mut function = definition("hinted", root, DefinitionKind::Function, 1);
    function.signature = Some(ConcreteMorphismSignature { source, target });
    module.definitions.push(function);
    MonomorphizedMonoCatProgram::from_parts(module, structures)
}

/// Source hint: `depth` nested one-field products over I64; target: I64.
fn unary_hint(depth: u32) -> MonomorphizedMonoCatProgram {
    let mut structures = StructureGraph::new();
    let i64_shape = structures
        .nodes
        .push(ConcreteStructure::Scalar(ScalarStructure::I64));
    let mut source = i64_shape;
    for _ in 0..depth {
        source = structures.nodes.push(ConcreteStructure::Product {
            fields: vec![source].into(),
        });
    }
    hinted(structures, source, i64_shape)
}

/// Source hint: a cycle of `length` one-field products after one I64 node,
/// each product's only field the next; target: I64.
fn unary_cycle(length: u32) -> MonomorphizedMonoCatProgram {
    let mut structures = StructureGraph::new();
    let i64_shape = structures
        .nodes
        .push(ConcreteStructure::Scalar(ScalarStructure::I64));
    let first = structures.nodes.len() as u32;
    for index in 0..length {
        let next = StructureId::from_u32(first + (index + 1) % length);
        structures.nodes.push(ConcreteStructure::Product {
            fields: vec![next].into(),
        });
    }
    hinted(structures, StructureId::from_u32(first), i64_shape)
}

/// `length` functions `link0`.., each applying the next to its argument,
/// then `link{length}`, a non-numeric constant: an ordinary semantic
/// rejection with `length + 1` definitions pending.
fn failing_chain(length: u32) -> MonomorphizedMonoCatProgram {
    let mut graph = MonoCatGraph::new();
    let mut roots = Vec::new();
    for index in 0..length {
        let args = node(&mut graph, MonoCatNode::CatIdentity);
        roots.push(node(
            &mut graph,
            MonoCatNode::CatApplyStatic {
                callee: DefId::from_u32(index + 1),
                args,
            },
        ));
    }
    roots.push(node(
        &mut graph,
        MonoCatNode::CatConstant("not_numeric".into()),
    ));
    let mut module = MonoCatModule::new(graph);
    for (index, root) in roots.into_iter().enumerate() {
        module.definitions.push(definition(
            &format!("link{index}"),
            root,
            DefinitionKind::Function,
            1,
        ));
    }
    MonomorphizedMonoCatProgram::from_parts(module, StructureGraph::new())
}

fn link(index: u32) -> String {
    format!("while deriving definition 'link{index}'")
}

fn expected_alternate(length: u32) -> String {
    let mut text = String::new();
    for index in 0..=length {
        text.push_str(&link(index));
        text.push_str(": ");
    }
    text.push_str(CAUSE);
    text
}

/// anyhow's `{:?}` before any backtrace section.
fn expected_debug(length: u32) -> String {
    let mut text = link(0);
    text.push_str("\n\nCaused by:");
    for (number, index) in (1..=length).enumerate() {
        text.push_str(&format!("\n{number: >5}: {}", link(index)));
    }
    text.push_str(&format!("\n{length: >5}: {CAUSE}"));
    text
}

/// anyhow's `{:#?}` of `length + 1` nested contexts over the cause.
fn expected_pretty(length: u32) -> String {
    let indent = |depth: u32| "    ".repeat(depth as usize);
    let mut text = String::from("Error {\n");
    for index in 0..=length {
        let depth = index + 1;
        text.push_str(&format!(
            "{}context: \"{}\",\n{}source: ",
            indent(depth),
            link(index).escape_debug(),
            indent(depth)
        ));
        if index < length {
            text.push_str("Error {\n");
        }
    }
    text.push_str(&format!("{CAUSE:?}"));
    for depth in (0..=length).rev() {
        text.push_str(",\n");
        text.push_str(&indent(depth));
        text.push('}');
    }
    text
}

fn before_backtrace(text: &str) -> &str {
    text.split("\n\nStack backtrace:").next().unwrap()
}

#[test]
fn c469_f01_deep_unary_hint_derives_on_a_512_kib_stack() {
    let (source, target) = on_small_stack(|| {
        let erased = EvidenceErasedMonoCatProgram::validate(unary_hint(DEEP)).unwrap();
        let typed = derive(erased).unwrap();
        let signature = typed.module().definitions[DefId::from_u32(0)]
            .signature
            .as_ref()
            .unwrap();
        (
            typed.structures().nodes[signature.source].clone(),
            typed.structures().nodes[signature.target].clone(),
        )
    });
    let i64_shape = ConcreteStructure::Scalar(ScalarStructure::I64);
    assert_eq!((&source, &target), (&i64_shape, &i64_shape));
    println!("C469_F01 deep_unary_hint depth={DEEP} derived {source:?} -> {target:?}");
}

#[test]
fn c469_f01_cyclic_unary_hint_is_rejected_on_a_512_kib_stack() {
    // The guard fires once a run of one-field products exceeds the node
    // count (length + 1): at the run's (length + 2)th product.
    for (length, fired_at) in [(1, 1), (3, 2)] {
        let text = on_small_stack(move || {
            let erased = EvidenceErasedMonoCatProgram::validate(unary_cycle(length)).unwrap();
            match derive(erased) {
                Ok(_) => panic!("a cyclic one-field product hint was accepted"),
                Err(error) => format!("{error:#}"),
            }
        });
        assert_eq!(
            text,
            format!(
                "cyclic signature hint: one-field product struct{fired_at} lies on a cycle of one-field products"
            )
        );
        println!("C469_F01 cyclic_hint length={length} {text}");
    }
}

#[test]
fn c469_f01_pipeline_rejects_cyclic_hint_at_semantic_stage() {
    let (stage, text) = on_small_stack(|| match EffectAuditPipeline::run(unary_cycle(1)) {
        Ok(_) => panic!("the pipeline accepted a cyclic one-field product hint"),
        Err(error) => (error.stage(), error.to_string()),
    });
    assert_eq!(stage, EffectAuditPipelineStage::SemanticSignatureDerivation);
    assert_eq!(
        text,
        "effect-audit pipeline failed during SemanticSignatureDerivation: cyclic signature hint: one-field product struct1 lies on a cycle of one-field products"
    );
    println!("C469_F01 pipeline cyclic_hint {text}");
}

#[test]
fn c469_f01_pipeline_takes_deep_unary_hint_past_semantic_stage() {
    let outcome = on_small_stack(|| match EffectAuditPipeline::run(unary_hint(DEEP)) {
        Ok(_) => "Ok".to_string(),
        Err(error) => {
            assert_ne!(
                error.stage(),
                EffectAuditPipelineStage::SemanticSignatureDerivation,
                "{error}"
            );
            format!("Err at {:?}: {error}", error.stage())
        }
    });
    println!("C469_F01 pipeline deep_unary_hint depth={DEEP} {outcome}");
}

#[test]
fn c469_f02_deep_semantic_error_is_formatted_and_dropped_on_a_512_kib_stack() {
    let (count, display, root, alternate, debug) = on_small_stack(|| {
        let erased = EvidenceErasedMonoCatProgram::validate(failing_chain(DEEP)).unwrap();
        let error = match derive(erased) {
            Ok(_) => panic!("the non-numeric constant must be rejected"),
            Err(error) => error,
        };
        let observed = (
            error.chain().count(),
            error.to_string(),
            error.root_cause().to_string(),
            format!("{error:#}"),
            format!("{error:?}"),
        );
        println!("C469_F02 deep_error obtained and formatted");
        drop(error);
        println!("C469_F02 deep_error dropped");
        observed
    });
    assert_eq!(count, DEEP as usize + 2);
    assert_eq!(display, link(0));
    assert_eq!(root, CAUSE);
    assert!(alternate == expected_alternate(DEEP), "{{:#}} differs");
    assert!(
        before_backtrace(&debug) == expected_debug(DEEP),
        "{{:?}} differs"
    );
    println!(
        "C469_F02 deep_error definitions={} chain={count} alternate_bytes={} debug_bytes={}",
        DEEP + 1,
        alternate.len(),
        debug.len()
    );
}

#[test]
fn c469_f02_pipeline_reports_deep_semantic_error_on_a_512_kib_stack() {
    let (stage, text) = on_small_stack(|| match EffectAuditPipeline::run(failing_chain(DEEP)) {
        Ok(_) => panic!("the pipeline accepted a non-numeric constant"),
        Err(error) => (error.stage(), error.to_string()),
    });
    assert_eq!(stage, EffectAuditPipelineStage::SemanticSignatureDerivation);
    assert!(
        text == format!(
            "effect-audit pipeline failed during SemanticSignatureDerivation: {}",
            expected_alternate(DEEP)
        ),
        "the pipeline's detail differs"
    );
    println!(
        "C469_F02 pipeline deep_error definitions={} detail_bytes={}",
        DEEP + 1,
        text.len()
    );
}

#[test]
fn c469_f02_pretty_debug_of_a_long_error_on_a_512_kib_stack() {
    const LONG: u32 = 1_000;
    let pretty = on_small_stack(|| {
        let erased = EvidenceErasedMonoCatProgram::validate(failing_chain(LONG)).unwrap();
        match derive(erased) {
            Ok(_) => panic!("the non-numeric constant must be rejected"),
            Err(error) => format!("{error:#?}"),
        }
    });
    assert!(pretty == expected_pretty(LONG), "{{:#?}} differs");
    println!(
        "C469_F02 pretty_debug definitions={} bytes={}",
        LONG + 1,
        pretty.len()
    );
}
