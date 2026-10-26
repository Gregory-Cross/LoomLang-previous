use crate::pcg::ids::SurfaceId;
use crate::pcg::types::{DelimiterPair, EscapeAnalysis, Intrinsic, PatternKind};
use smallvec::SmallVec;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntegerRadix {
    Hexadecimal,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IntegerLiteral {
    pub digits: String,
    pub radix: IntegerRadix,
}

impl IntegerLiteral {
    pub fn checked_value(&self) -> Result<i64, std::num::ParseIntError> {
        let radix = match self.radix {
            IntegerRadix::Hexadecimal => 16,
        };
        i64::from_str_radix(&self.digits, radix)
    }
}

/// A node in the Surface AST Phase.
/// It uses statically typed `SurfaceId`s for all edges.
/// Span has been removed ("Naked AST") to optimize cache locality;
/// provenance is tracked entirely in the SurfaceGraph secondary maps.
#[derive(Debug, Clone, PartialEq)]
pub enum SurfaceNode {
    /// A leaf token (e.g., identifier, literal, operator)
    Atom(String),

    /// Hexadecimal token identity survives rewrites and lexical binding.
    /// Decimal tokens retain their legacy Atom spelling and lookup behavior.
    IntegerLiteral(IntegerLiteral),

    /// A built-in compiler intrinsic or primitive
    HIR(Intrinsic),

    /// A generic structured list with delimiters
    Structure {
        head: SurfaceId,
        delim: DelimiterPair,
        body: SmallVec<[SurfaceId; 4]>,
        type_params: SmallVec<[String; 2]>,
    },

    /// An anonymous function: `\x. body`
    Lambda { param: SurfaceId, body: SurfaceId },

    /// A pattern matching constructor (e.g., `Just(x)`)
    Pattern {
        kind: PatternKind,
        bindings: SmallVec<[SurfaceId; 4]>,
    },

    /// A let binding: `let pattern = value`
    Let {
        pattern: SurfaceId,
        value: SurfaceId,
    },

    /// An if-else expression
    If {
        condition: SurfaceId,
        then_branch: SurfaceId,
        else_branch: Option<SurfaceId>,
    },

    /// A case expression (pattern matching)
    Case {
        scrutinee: SurfaceId,
        branches: SmallVec<[SurfaceId; 4]>, // Points to Let nodes representing match branches
    },

    /// A top-level module containing declarations
    Module {
        name: String,
        declarations: SmallVec<[SurfaceId; 4]>,
    },

    /// A compiler error node to allow graceful error recovery
    Error,

    /// Metadata annotation (e.g., type annotations, compiler directives)
    Metadata {
        target: SurfaceId,
        key: String,
        value: String,
    },

    /// A data constructor definition
    Constructor {
        name: String,
        fields: SmallVec<[SurfaceId; 4]>,
    },

    /// Memory management: explicit drop (inserted by later phases, but kept for compatibility)
    Drop {
        value: SurfaceId,
        cascade: Option<SurfaceId>,
    },
    RcInc {
        value: SurfaceId,
        cascade: Option<SurfaceId>,
    },

    /// Import declaration
    Import { module_path: Vec<String> },
}

impl SurfaceNode {
    /// Remaps every SurfaceGraph edge carried by this node.
    ///
    /// The explicit match is the remapping authority for the surface syntax
    /// graph. Adding a variant therefore requires deciding whether it is a
    /// leaf or which of its fields are graph edges.
    pub fn try_remap_children<E>(
        &mut self,
        mut remap: impl FnMut(SurfaceId) -> Result<SurfaceId, E>,
    ) -> Result<(), E> {
        match self {
            SurfaceNode::Atom(_) | SurfaceNode::IntegerLiteral(_) => Ok(()),
            SurfaceNode::HIR(_) => Ok(()),
            SurfaceNode::Structure { head, body, .. } => {
                *head = remap(*head)?;
                for child in body {
                    *child = remap(*child)?;
                }
                Ok(())
            }
            SurfaceNode::Lambda { param, body } => {
                *param = remap(*param)?;
                *body = remap(*body)?;
                Ok(())
            }
            SurfaceNode::Pattern { bindings, .. } => {
                for child in bindings {
                    *child = remap(*child)?;
                }
                Ok(())
            }
            SurfaceNode::Let { pattern, value } => {
                *pattern = remap(*pattern)?;
                *value = remap(*value)?;
                Ok(())
            }
            SurfaceNode::If {
                condition,
                then_branch,
                else_branch,
            } => {
                *condition = remap(*condition)?;
                *then_branch = remap(*then_branch)?;
                if let Some(child) = else_branch {
                    *child = remap(*child)?;
                }
                Ok(())
            }
            SurfaceNode::Case {
                scrutinee,
                branches,
            } => {
                *scrutinee = remap(*scrutinee)?;
                for child in branches {
                    *child = remap(*child)?;
                }
                Ok(())
            }
            SurfaceNode::Module { declarations, .. } => {
                for child in declarations {
                    *child = remap(*child)?;
                }
                Ok(())
            }
            SurfaceNode::Error => Ok(()),
            SurfaceNode::Metadata { target, .. } => {
                *target = remap(*target)?;
                Ok(())
            }
            SurfaceNode::Constructor { fields, .. } => {
                for child in fields {
                    *child = remap(*child)?;
                }
                Ok(())
            }
            SurfaceNode::Drop { value, cascade } => {
                *value = remap(*value)?;
                if let Some(child) = cascade {
                    *child = remap(*child)?;
                }
                Ok(())
            }
            SurfaceNode::RcInc { value, cascade } => {
                *value = remap(*value)?;
                if let Some(child) = cascade {
                    *child = remap(*child)?;
                }
                Ok(())
            }
            SurfaceNode::Import { .. } => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::lexer::Lexer;
    use crate::parser::parser::Parser;
    use crate::pcg::types::PatternKind;

    fn id(value: u32) -> SurfaceId {
        SurfaceId::from_u32(value)
    }

    fn remap(node: &mut SurfaceNode) {
        node.try_remap_children::<std::convert::Infallible>(|child| Ok(id(child.as_u32() + 100)))
            .unwrap();
    }

    #[test]
    fn every_child_bearing_variant_remaps_all_edges_in_order() {
        let tokens = Lexer::lex("fn{identity, {x}, x}").unwrap();
        let parsed = Parser::new(tokens).parse_to_pcg_instance().unwrap();
        let delimiter = parsed
            .nodes
            .values()
            .find_map(|node| {
                if let SurfaceNode::Structure { delim, .. } = node {
                    Some(delim.clone())
                } else {
                    None
                }
            })
            .expect("fixture must contain one parsed structure delimiter");
        let mut fixtures = [
            SurfaceNode::Structure {
                head: id(0),
                delim: delimiter,
                body: smallvec::smallvec![id(1), id(2)],
                type_params: smallvec::smallvec![],
            },
            SurfaceNode::Lambda {
                param: id(0),
                body: id(1),
            },
            SurfaceNode::Pattern {
                kind: PatternKind::Variable("binding".into()),
                bindings: smallvec::smallvec![id(0), id(1)],
            },
            SurfaceNode::Let {
                pattern: id(0),
                value: id(1),
            },
            SurfaceNode::If {
                condition: id(0),
                then_branch: id(1),
                else_branch: Some(id(2)),
            },
            SurfaceNode::Case {
                scrutinee: id(0),
                branches: smallvec::smallvec![id(1), id(2)],
            },
            SurfaceNode::Module {
                name: "module".into(),
                declarations: smallvec::smallvec![id(0), id(1)],
            },
            SurfaceNode::Metadata {
                target: id(0),
                key: "key".into(),
                value: "value".into(),
            },
            SurfaceNode::Constructor {
                name: "Ctor".into(),
                fields: smallvec::smallvec![id(0), id(1)],
            },
            SurfaceNode::Drop {
                value: id(0),
                cascade: Some(id(1)),
            },
            SurfaceNode::RcInc {
                value: id(0),
                cascade: Some(id(1)),
            },
        ];

        for node in &mut fixtures {
            remap(node);
        }

        assert!(matches!(
            &fixtures[0],
            SurfaceNode::Structure { head, body, .. }
                if *head == id(100) && body.as_slice() == [id(101), id(102)]
        ));
        assert!(matches!(
            fixtures[1],
            SurfaceNode::Lambda { param, body } if param == id(100) && body == id(101)
        ));
        assert!(matches!(
            &fixtures[2],
            SurfaceNode::Pattern { bindings, .. }
                if bindings.as_slice() == [id(100), id(101)]
        ));
        assert!(matches!(
            fixtures[3],
            SurfaceNode::Let { pattern, value } if pattern == id(100) && value == id(101)
        ));
        assert!(matches!(
            fixtures[4],
            SurfaceNode::If {
                condition,
                then_branch,
                else_branch: Some(else_branch),
            } if condition == id(100) && then_branch == id(101) && else_branch == id(102)
        ));
        assert!(matches!(
            &fixtures[5],
            SurfaceNode::Case { scrutinee, branches }
                if *scrutinee == id(100) && branches.as_slice() == [id(101), id(102)]
        ));
        assert!(matches!(
            &fixtures[6],
            SurfaceNode::Module { declarations, .. }
                if declarations.as_slice() == [id(100), id(101)]
        ));
        assert!(matches!(
            fixtures[7],
            SurfaceNode::Metadata { target, .. } if target == id(100)
        ));
        assert!(matches!(
            &fixtures[8],
            SurfaceNode::Constructor { fields, .. }
                if fields.as_slice() == [id(100), id(101)]
        ));
        assert!(matches!(
            fixtures[9],
            SurfaceNode::Drop {
                value,
                cascade: Some(cascade),
            } if value == id(100) && cascade == id(101)
        ));
        assert!(matches!(
            fixtures[10],
            SurfaceNode::RcInc {
                value,
                cascade: Some(cascade),
            } if value == id(100) && cascade == id(101)
        ));
    }

    #[test]
    fn optional_children_and_explicit_leaves_are_handled_without_fallbacks() {
        let mut optional = SurfaceNode::If {
            condition: id(0),
            then_branch: id(1),
            else_branch: None,
        };
        remap(&mut optional);
        assert!(matches!(
            optional,
            SurfaceNode::If {
                condition,
                then_branch,
                else_branch: None,
            } if condition == id(100) && then_branch == id(101)
        ));

        let mut leaves = [
            SurfaceNode::Atom("atom".into()),
            SurfaceNode::IntegerLiteral(IntegerLiteral {
                digits: "A".into(),
                radix: IntegerRadix::Hexadecimal,
            }),
            SurfaceNode::HIR(Intrinsic::Eq),
            SurfaceNode::Error,
            SurfaceNode::Import {
                module_path: vec!["module".into()],
            },
        ];
        let expected = leaves.clone();
        for node in &mut leaves {
            remap(node);
        }
        assert_eq!(leaves, expected);
    }

    #[test]
    fn hexadecimal_literal_conversion_is_checked_at_i64_boundaries() {
        for (radix, digits, expected) in [
            (IntegerRadix::Hexadecimal, "0", 0),
            (IntegerRadix::Hexadecimal, "a", 10),
            (IntegerRadix::Hexadecimal, "7fffffffffffffff", i64::MAX),
        ] {
            assert_eq!(
                IntegerLiteral {
                    digits: digits.into(),
                    radix,
                }
                .checked_value()
                .unwrap(),
                expected
            );
        }
        for (radix, digits) in [
            (IntegerRadix::Hexadecimal, "8000000000000000"),
            (IntegerRadix::Hexadecimal, "ffffffffffffffff"),
            (IntegerRadix::Hexadecimal, "G"),
        ] {
            assert!(
                IntegerLiteral {
                    digits: digits.into(),
                    radix,
                }
                .checked_value()
                .is_err()
            );
        }
    }
}
