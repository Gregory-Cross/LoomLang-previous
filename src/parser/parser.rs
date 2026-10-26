// src/parser/parser.rs
// Phase 10.A: ITERATIVE PARSER (Stack-Safe)
//
// Gemini's iterative parser conversion - handles 350+ nested lets without stack overflow
// Based on explicit work_stack instead of call stack recursion

use super::lexer::{Span as LexerSpan, Token};
use crate::pcg::Span as PCGSpan;
use crate::pcg::arena::{SourceAnchor, SurfaceGraph};
use crate::pcg::ids::SurfaceId;
use crate::pcg::surface_node::{IntegerLiteral, IntegerRadix, SurfaceNode};
use crate::pcg::types::{DelimiterPair, EscapeAnalysis, Intrinsic, PatternKind};

#[derive(Debug, Clone)]
pub struct ParseError {
    pub message: String,
    pub span: PCGSpan,
}

impl ParseError {
    fn new(message: impl Into<String>, span: PCGSpan) -> Self {
        Self {
            message: message.into(),
            span,
        }
    }

    fn from_lexer_span(message: impl Into<String>, span: LexerSpan) -> Self {
        Self {
            message: message.into(),
            span: lexer_span_to_pcg(span),
        }
    }
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Parse error: {} at {}",
            self.message,
            self.span.format_location()
        )
    }
}

impl std::error::Error for ParseError {}

pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
    /// Phase 16.5: File path for error messages
    file_path: Option<std::path::PathBuf>,
}

/// Represents a "frame" on our explicit parse stack.
#[derive(Debug)]
enum ParseFrame {
    /// Task: Parse a single element at the current token position.
    ParseElement,

    /// Task: Continue parsing a structure body.
    ContinueParseStructure {
        head_id: SurfaceId,
        delim: DelimiterPair,
        body_ids: Vec<SurfaceId>,
        start_span: LexerSpan,
    },

    /// Task: Parse the `Type` part of a `name: Type` field.
    ParseFieldType {
        field_name_id: SurfaceId,
        field_name_span: PCGSpan,
    },
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self {
            tokens,
            pos: 0,
            file_path: None,
        }
    }

    /// Phase 16.5: Create parser with file path for error messages
    pub fn new_with_file(tokens: Vec<Token>, file_path: std::path::PathBuf) -> Self {
        Self {
            tokens,
            pos: 0,
            file_path: Some(file_path),
        }
    }

    /// Phase 16.5: Convert lexer span to PCG span with file path
    fn lexer_span_to_pcg_with_file(&self, span: LexerSpan) -> PCGSpan {
        let mut pcg_span = lexer_span_to_pcg(span);
        if let Some(ref file) = self.file_path {
            pcg_span.file = Some(file.clone());
        }
        pcg_span
    }

    /// Phase 16.5: Instance method for parsing with file path
    /// Use this instead of parse_to_pcg() when you have a file path for error messages
    pub fn parse_to_pcg_instance(&mut self) -> Result<SurfaceGraph, Vec<ParseError>> {
        let mut pcg = SurfaceGraph::new();
        let mut errors = Vec::new();

        let mut work_stack: Vec<ParseFrame> = Vec::new();
        let mut result_stack: Vec<SurfaceId> = Vec::new();

        // Store all successfully parsed top-level roots
        let mut root_nodes = Vec::new();

        // Parse all top-level elements
        while !self.is_at_end() {
            if !result_stack.is_empty() {
                errors.push(ParseError::new(
                    format!(
                        "Internal parser error: result stack not empty at top level (size: {}). Discarding results.",
                        result_stack.len()
                    ),
                    self.lexer_span_to_pcg_with_file(self.current_span())
                ));
                result_stack.clear();
            }

            work_stack.push(ParseFrame::ParseElement);

            while let Some(frame) = work_stack.pop() {
                let frame_result = match frame {
                    ParseFrame::ParseElement => {
                        self.handle_parse_element(&mut pcg, &mut work_stack, &mut result_stack)
                    }
                    ParseFrame::ContinueParseStructure {
                        head_id,
                        delim,
                        body_ids,
                        start_span,
                    } => self.handle_continue_structure(
                        &mut pcg,
                        &mut work_stack,
                        &mut result_stack,
                        head_id,
                        delim,
                        body_ids,
                        start_span,
                    ),
                    ParseFrame::ParseFieldType {
                        field_name_id,
                        field_name_span,
                    } => self.handle_parse_field_type(
                        &mut pcg,
                        &mut work_stack,
                        &mut result_stack,
                        field_name_id,
                        field_name_span,
                    ),
                };

                if let Err(err) = frame_result {
                    errors.push(err);
                    self.skip_to_recovery_point();
                    work_stack.clear();
                    result_stack.clear();
                }

                if work_stack.is_empty() {
                    break;
                }
            }

            if let Some(root_id) = result_stack.pop() {
                root_nodes.push(root_id);
            }

            result_stack.clear();
        }

        for root_id in root_nodes {
            pcg.mark_as_root(root_id);
        }

        if errors.is_empty() {
            Ok(pcg)
        } else {
            Err(errors)
        }
    }

    /// Phase 10.A: ITERATIVE parser entry point (stack-safe)
    pub fn parse_to_pcg(tokens: Vec<Token>) -> Result<SurfaceGraph, Vec<ParseError>> {
        let mut parser = Parser::new(tokens);
        let mut pcg = SurfaceGraph::new();
        let mut errors = Vec::new();

        let mut work_stack: Vec<ParseFrame> = Vec::new();
        let mut result_stack: Vec<SurfaceId> = Vec::new();

        // Store all successfully parsed top-level roots
        let mut root_nodes = Vec::new();

        // Parse all top-level elements
        while !parser.is_at_end() {
            // FIX: The result_stack MUST be empty before we parse a new top-level element.
            if !result_stack.is_empty() {
                // This should not happen if the previous loop was correct,
                // but we'll add a safeguard.
                errors.push(ParseError::new(
                    format!(
                        "Internal parser error: result stack not empty at top level (size: {}). Discarding results.",
                        result_stack.len()
                    ),
                    lexer_span_to_pcg(parser.current_span())
                ));
                result_stack.clear();
            }

            // Push the task for ONE top-level element
            work_stack.push(ParseFrame::ParseElement);

            // This inner loop runs until *one* top-level element is fully parsed.
            while let Some(frame) = work_stack.pop() {
                let frame_result = match frame {
                    ParseFrame::ParseElement => {
                        parser.handle_parse_element(&mut pcg, &mut work_stack, &mut result_stack)
                    }
                    ParseFrame::ContinueParseStructure {
                        head_id,
                        delim,
                        body_ids,
                        start_span,
                    } => parser.handle_continue_structure(
                        &mut pcg,
                        &mut work_stack,
                        &mut result_stack,
                        head_id,
                        delim,
                        body_ids,
                        start_span,
                    ),
                    ParseFrame::ParseFieldType {
                        field_name_id,
                        field_name_span,
                    } => parser.handle_parse_field_type(
                        &mut pcg,
                        &mut work_stack,
                        &mut result_stack,
                        field_name_id,
                        field_name_span,
                    ),
                };

                // If this element's parsing failed, log error and recover
                if let Err(err) = frame_result {
                    errors.push(err);
                    parser.skip_to_recovery_point();
                    // Clear work_stack to abandon this broken element
                    work_stack.clear();
                    // Clear result_stack to ensure no partial results
                    result_stack.clear();
                }

                // If the work stack is empty, it means this top-level
                // element is FINISHED (or failed). Break the inner loop.
                if work_stack.is_empty() {
                    break;
                }
            }

            // --- End of inner loop ---

            // Now, consume the result (if any) from the completed top-level element
            if let Some(root_id) = result_stack.pop() {
                root_nodes.push(root_id);
            } else if !errors.is_empty() {
                // An error occurred, so no result is expected.
                // The error is already logged, so just continue.
            } else if parser.is_at_end() {
                // We're at the end, and no element was parsed.
                // This is fine (e.g., trailing whitespace or comments).
            }

            // Just in case, ensure stack is clear for the next loop.
            result_stack.clear();
        }

        // Mark all collected roots
        for root_id in root_nodes {
            pcg.mark_as_root(root_id);
        }

        if errors.is_empty() {
            Ok(pcg)
        } else {
            Err(errors)
        }
    }

    fn handle_parse_element(
        &mut self,
        pcg: &mut SurfaceGraph,
        work_stack: &mut Vec<ParseFrame>,
        result_stack: &mut Vec<SurfaceId>,
    ) -> Result<(), ParseError> {
        // Check for anonymous structure
        if let Some(delim) = self.peek_open_delimiter() {
            let span = self.lexer_span_to_pcg_with_file(self.current_span());
            let head_id = pcg.add_node(SurfaceNode::Atom(String::new()), SourceAnchor::Exact(span));

            self.expect_open_delimiter(delim)?;

            work_stack.push(ParseFrame::ContinueParseStructure {
                head_id,
                delim,
                body_ids: Vec::new(),
                start_span: self.prev_span(),
            });
            return Ok(());
        }

        match self.current() {
            Token::Atom(name, span) => {
                // Phase 15 Week 1: Handle import statements
                if name == "import" {
                    let import_span = *span;
                    self.advance();

                    // Parse module path: import stdlib.implementations.collections
                    // Phase 15 Week 2 Day 2 FIX: The lexer treats dotted names as single atoms
                    // (e.g., "stdlib.implementations.list" is ONE atom, not three atoms with dots)
                    // So we need to split the atom by dots.
                    let mut module_path = Vec::new();

                    // Expect dotted/slashed module path as a single atom
                    if let Token::Atom(path_str, _) = self.current() {
                        // Split by dots or slashes: "stdlib/implementations/list" → ["stdlib", "implementations", "list"]
                        for component in path_str.split(|c| c == '.' || c == '/') {
                            if component.is_empty() {
                                return Err(ParseError::from_lexer_span(
                                    "Empty component in import path",
                                    import_span,
                                ));
                            }
                            module_path.push(component.to_string());
                        }
                        self.advance();
                    } else {
                        return Err(ParseError::from_lexer_span(
                            "Expected module path after 'import'",
                            import_span,
                        ));
                    }

                    // Create Import node
                    let span = self.lexer_span_to_pcg_with_file(import_span);
                    let import_node = pcg.add_node(
                        SurfaceNode::Import { module_path },
                        SourceAnchor::Exact(span),
                    );

                    result_stack.push(import_node);
                    return Ok(());
                }

                // Regular atom handling (existing code)
                let atom_span = self.lexer_span_to_pcg_with_file(*span);
                let atom_id = pcg.add_node(
                    SurfaceNode::Atom(name.clone()),
                    SourceAnchor::Exact(atom_span),
                );
                let start_span = self.current_span();
                self.advance();

                if let Some(delim) = self.peek_open_delimiter() {
                    self.expect_open_delimiter(delim)?;
                    work_stack.push(ParseFrame::ContinueParseStructure {
                        head_id: atom_id,
                        delim,
                        body_ids: Vec::new(),
                        start_span,
                    });
                } else {
                    result_stack.push(atom_id);
                }
                Ok(())
            }

            Token::HexInt(value, span) => {
                let atom_span = self.lexer_span_to_pcg_with_file(*span);
                let node_id = pcg.add_node(
                    SurfaceNode::IntegerLiteral(IntegerLiteral {
                        digits: value.clone(),
                        radix: IntegerRadix::Hexadecimal,
                    }),
                    SourceAnchor::Exact(atom_span),
                );
                self.advance();
                result_stack.push(node_id);
                Ok(())
            }

            Token::Int(value, span) => {
                let atom_span = self.lexer_span_to_pcg_with_file(*span);
                let node_id = pcg.add_node(
                    SurfaceNode::Atom(value.clone()),
                    SourceAnchor::Exact(atom_span),
                );
                self.advance();
                result_stack.push(node_id);
                Ok(())
            }

            Token::HexRational(num, denom, span) => {
                let atom_span = self.lexer_span_to_pcg_with_file(*span);
                let value = format!("{}/{}", num, denom);
                let node_id =
                    pcg.add_node(SurfaceNode::Atom(value), SourceAnchor::Exact(atom_span));
                self.advance();
                result_stack.push(node_id);
                Ok(())
            }

            Token::String(value, span) => {
                let marked_value = format!("\x00STR:{}", value);
                let atom_span = self.lexer_span_to_pcg_with_file(*span);
                let node_id = pcg.add_node(
                    SurfaceNode::Atom(marked_value),
                    SourceAnchor::Exact(atom_span),
                );
                self.advance();
                result_stack.push(node_id);
                Ok(())
            }

            Token::Char(_, span) => Err(ParseError::new(
                "Character literals are not supported",
                self.lexer_span_to_pcg_with_file(*span),
            )),

            Token::RBrace(span) => Err(ParseError::from_lexer_span(
                "Unexpected closing brace '}' - no matching opening brace",
                *span,
            )),
            Token::RParen(span) => Err(ParseError::from_lexer_span(
                "Unexpected closing parenthesis ')' - no matching opening parenthesis",
                *span,
            )),
            Token::RBracket(span) => Err(ParseError::from_lexer_span(
                "Unexpected closing bracket ']' - no matching opening bracket",
                *span,
            )),
            Token::RAngle(span) => Err(ParseError::from_lexer_span(
                "Unexpected closing angle bracket '>' - no matching opening angle bracket",
                *span,
            )),

            Token::Eof(_) => Err(ParseError::new(
                "Unexpected end of file",
                PCGSpan::new(0, 0),
            )),

            _ => {
                let span = self.current_span();
                Err(ParseError::from_lexer_span(
                    format!("Unexpected token: {:?}", self.current()),
                    span,
                ))
            }
        }
    }

    fn handle_continue_structure(
        &mut self,
        pcg: &mut SurfaceGraph,
        work_stack: &mut Vec<ParseFrame>,
        result_stack: &mut Vec<SurfaceId>,
        head_id: SurfaceId,
        delim: DelimiterPair,
        mut body_ids: Vec<SurfaceId>,
        start_span: LexerSpan,
    ) -> Result<(), ParseError> {
        // Check if a child just finished
        if let Some(last_result_id) = result_stack.last().copied() {
            // Check for field syntax: `name: Type`
            if matches!(self.current(), Token::Colon(_)) {
                result_stack.pop(); // Remove the field name from result stack
                self.advance(); // Consume ':'

                // Push continuation for this structure
                work_stack.push(ParseFrame::ContinueParseStructure {
                    head_id,
                    delim,
                    body_ids,
                    start_span,
                });

                // LIFO: parse the type before building the field.
                work_stack.push(ParseFrame::ParseFieldType {
                    field_name_id: last_result_id,
                    field_name_span: pcg.get_span(last_result_id).unwrap(),
                });
                work_stack.push(ParseFrame::ParseElement);

                return Ok(());
            } else {
                // Regular body element
                body_ids.push(result_stack.pop().unwrap());
            }
        }

        // Continue parsing structure body
        if self.is_at_close_delimiter(delim) {
            // Structure finished
            self.advance();
            let end_span = self.prev_span();
            let struct_span = self
                .lexer_span_to_pcg_with_file(start_span)
                .merge(self.lexer_span_to_pcg_with_file(end_span));

            // Check for tuple syntax (anonymous paren)
            let head_node = pcg.get_node(head_id).ok_or_else(|| {
                ParseError::new(
                    format!(
                        "Internal error: head node {} not found in PCG (total nodes: {})",
                        head_id,
                        pcg.node_count()
                    ),
                    struct_span.clone(),
                )
            })?;
            let is_anonymous_paren = matches!(head_node, SurfaceNode::Atom(name) if name.is_empty())
                && delim == DelimiterPair::Paren;

            let struct_id = if is_anonymous_paren && !body_ids.is_empty() {
                self.desugar_tuple_to_pairs(pcg, &body_ids, struct_span)
            } else {
                // Phase 15.1: Extract type parameters for struc{Name, <A, B>, ...} syntax
                let type_params = self.extract_type_params(pcg, head_id, &body_ids);

                let struct_id = pcg.next_id();
                pcg.add_node(
                    SurfaceNode::Structure {
                        head: head_id,
                        delim,
                        body: body_ids.into(),
                        type_params: type_params.into(),
                    },
                    SourceAnchor::Exact(struct_span),
                );

                let body_ids = if let Some(SurfaceNode::Structure { body, .. }) =
                    pcg.get_node_ref(struct_id)
                {
                    body.to_vec()
                } else {
                    vec![]
                };

                for body_id in body_ids {}
                struct_id
            };

            result_stack.push(struct_id);
            Ok(())
        } else if self.is_at_end() {
            Err(ParseError::from_lexer_span(
                "Unterminated structure",
                start_span,
            ))
        } else if matches!(self.current(), Token::Comma(_)) {
            self.advance();
            work_stack.push(ParseFrame::ContinueParseStructure {
                head_id,
                delim,
                body_ids,
                start_span,
            });
            Ok(())
        } else {
            // Parse next child
            work_stack.push(ParseFrame::ContinueParseStructure {
                head_id,
                delim,
                body_ids,
                start_span,
            });
            work_stack.push(ParseFrame::ParseElement);
            Ok(())
        }
    }

    fn handle_parse_field_type(
        &mut self,
        pcg: &mut SurfaceGraph,
        _work_stack: &mut Vec<ParseFrame>,
        result_stack: &mut Vec<SurfaceId>,
        field_name_id: SurfaceId,
        field_name_span: PCGSpan,
    ) -> Result<(), ParseError> {
        let type_id = result_stack.pop().ok_or_else(|| {
            ParseError::new(
                "Internal parser error: expected type SurfaceId",
                field_name_span.clone(),
            )
        })?;

        let field_head = pcg.add_node(
            SurfaceNode::Atom("field".to_string()),
            SourceAnchor::Exact(field_name_span.clone()),
        );
        let field_span = field_name_span.merge(pcg.get_span(type_id).unwrap());

        let field_struct = pcg.add_node(
            SurfaceNode::Structure {
                head: field_head,
                delim: DelimiterPair::Brace,
                body: smallvec::smallvec![field_name_id, type_id],
                type_params: smallvec::smallvec![],
            },
            SourceAnchor::Exact(field_span),
        );

        result_stack.push(field_struct);
        Ok(())
    }

    fn desugar_tuple_to_pairs(
        &self,
        pcg: &mut SurfaceGraph,
        elements: &[SurfaceId],
        span: PCGSpan,
    ) -> SurfaceId {
        if elements.is_empty() {
            let unit_head = pcg.add_node(
                SurfaceNode::Atom("unit".to_string()),
                SourceAnchor::Exact(span.clone()),
            );
            let unit_struct = pcg.add_node(
                SurfaceNode::Structure {
                    head: unit_head,
                    delim: DelimiterPair::Brace,
                    body: smallvec::smallvec![],
                    type_params: smallvec::smallvec![],
                },
                SourceAnchor::Exact(span),
            );

            return unit_struct;
        }

        if elements.len() == 1 {
            return elements[0];
        }

        let mut result = {
            let unit_head = pcg.add_node(
                SurfaceNode::Atom("unit".to_string()),
                SourceAnchor::Exact(span.clone()),
            );
            let unit_struct = pcg.add_node(
                SurfaceNode::Structure {
                    head: unit_head,
                    delim: DelimiterPair::Brace,
                    body: smallvec::smallvec![],
                    type_params: smallvec::smallvec![],
                },
                SourceAnchor::Exact(span.clone()),
            );

            unit_struct
        };

        for &elem_id in elements.iter().rev() {
            let pair_head = pcg.add_node(
                SurfaceNode::Atom("Pair".to_string()),
                SourceAnchor::Exact(span.clone()),
            );
            let pair_struct = pcg.add_node(
                SurfaceNode::Structure {
                    head: pair_head,
                    delim: DelimiterPair::Brace,
                    body: smallvec::smallvec![elem_id, result],
                    type_params: smallvec::smallvec![],
                },
                SourceAnchor::Exact(span.clone()),
            );

            result = pair_struct;
        }

        result
    }

    /// Phase 15.1: Extract type parameters from struc{Name, <A, B>, ...} syntax
    /// Returns the list of type parameter names if this is a generic struct, empty otherwise
    fn extract_type_params(
        &self,
        pcg: &SurfaceGraph,
        head_id: SurfaceId,
        body_ids: &[SurfaceId],
    ) -> Vec<String> {
        // Check if this is a struc{} definition
        if let Some(SurfaceNode::Atom(head_name)) = pcg.get_node(head_id) {
            if head_name == "struc" && body_ids.len() >= 2 {
                // Check if body[1] is an angle-delimited structure (type parameters)
                if let Some(SurfaceNode::Structure {
                    delim: DelimiterPair::Angle,
                    body,
                    ..
                }) = pcg.get_node(body_ids[1])
                {
                    // Extract all Atom names from the type parameter list
                    return body
                        .iter()
                        .filter_map(|&id| {
                            if let Some(SurfaceNode::Atom(name)) = pcg.get_node(id) {
                                Some(name.clone())
                            } else {
                                None
                            }
                        })
                        .collect();
                }
            }
        }
        vec![]
    }

    // Helper methods
    fn current(&self) -> &Token {
        if self.pos < self.tokens.len() {
            &self.tokens[self.pos]
        } else if !self.tokens.is_empty() {
            &self.tokens[self.tokens.len() - 1]
        } else {
            static DEFAULT_EOF: Token = Token::Eof(LexerSpan {
                start: super::lexer::Position {
                    line: 0,
                    column: 0,
                    offset: 0,
                },
                end: super::lexer::Position {
                    line: 0,
                    column: 0,
                    offset: 0,
                },
            });
            &DEFAULT_EOF
        }
    }

    fn current_span(&self) -> LexerSpan {
        match self.current() {
            Token::Atom(_, span) => span.clone(),
            Token::HexInt(_, span) | Token::Int(_, span) => span.clone(),
            Token::HexRational(_, _, span) => span.clone(),
            Token::String(_, span) => span.clone(),
            Token::Char(_, span) => span.clone(),
            Token::LParen(span) => span.clone(),
            Token::RParen(span) => span.clone(),
            Token::LBrace(span) => span.clone(),
            Token::RBrace(span) => span.clone(),
            Token::LBracket(span) => span.clone(),
            Token::RBracket(span) => span.clone(),
            Token::LAngle(span) => span.clone(),
            Token::RAngle(span) => span.clone(),
            Token::Comma(span) => span.clone(),
            Token::Colon(span) => span.clone(),
            Token::Eof(span) => span.clone(),
        }
    }

    fn prev_span(&self) -> LexerSpan {
        if self.pos > 0 && self.pos <= self.tokens.len() {
            match &self.tokens[self.pos - 1] {
                Token::Atom(_, span) => span.clone(),
                Token::HexInt(_, span) | Token::Int(_, span) => span.clone(),
                Token::HexRational(_, _, span) => span.clone(),
                Token::String(_, span) => span.clone(),
                Token::Char(_, span) => span.clone(),
                Token::LParen(span) => span.clone(),
                Token::RParen(span) => span.clone(),
                Token::LBrace(span) => span.clone(),
                Token::RBrace(span) => span.clone(),
                Token::LBracket(span) => span.clone(),
                Token::RBracket(span) => span.clone(),
                Token::LAngle(span) => span.clone(),
                Token::RAngle(span) => span.clone(),
                Token::Comma(span) => span.clone(),
                Token::Colon(span) => span.clone(),
                Token::Eof(span) => span.clone(),
            }
        } else {
            LexerSpan::default()
        }
    }

    fn advance(&mut self) {
        if !self.is_at_end() {
            self.pos += 1;
        }
    }

    fn is_at_end(&self) -> bool {
        self.pos >= self.tokens.len() || matches!(self.current(), Token::Eof(_))
    }

    fn peek_open_delimiter(&self) -> Option<DelimiterPair> {
        match self.current() {
            Token::LParen(_) => Some(DelimiterPair::Paren),
            Token::LBrace(_) => Some(DelimiterPair::Brace),
            Token::LBracket(_) => Some(DelimiterPair::Bracket),
            Token::LAngle(_) => Some(DelimiterPair::Angle),
            _ => None,
        }
    }

    fn is_at_close_delimiter(&self, expected: DelimiterPair) -> bool {
        matches!(
            (expected, self.current()),
            (DelimiterPair::Paren, Token::RParen(_))
                | (DelimiterPair::Brace, Token::RBrace(_))
                | (DelimiterPair::Bracket, Token::RBracket(_))
                | (DelimiterPair::Angle, Token::RAngle(_))
        )
    }

    fn expect_open_delimiter(&mut self, expected: DelimiterPair) -> Result<(), ParseError> {
        let matches_expected = matches!(
            (expected, self.current()),
            (DelimiterPair::Paren, Token::LParen(_))
                | (DelimiterPair::Brace, Token::LBrace(_))
                | (DelimiterPair::Bracket, Token::LBracket(_))
                | (DelimiterPair::Angle, Token::LAngle(_))
        );

        if matches_expected {
            self.advance();
            Ok(())
        } else {
            Err(ParseError::from_lexer_span(
                format!("Expected opening {:?}", expected),
                self.current_span(),
            ))
        }
    }

    fn skip_to_recovery_point(&mut self) {
        while !self.is_at_end() {
            match self.current() {
                Token::LParen(_)
                | Token::LBrace(_)
                | Token::LBracket(_)
                | Token::LAngle(_)
                | Token::Atom(_, _) => break,
                Token::RParen(_) | Token::RBrace(_) | Token::RBracket(_) | Token::RAngle(_) => {
                    self.advance();
                    break;
                }
                _ => self.advance(),
            }
        }
    }
}

fn lexer_span_to_pcg(span: LexerSpan) -> PCGSpan {
    PCGSpan::from_positions(
        lexer_position_to_pcg(span.start),
        lexer_position_to_pcg(span.end),
    )
    // File path is added by Parser::lexer_span_to_pcg_with_file()
}

fn lexer_position_to_pcg(pos: super::lexer::Position) -> crate::pcg::types::Position {
    crate::pcg::types::Position {
        line: pos.line,
        column: pos.column,
        offset: pos.offset,
    }
}

#[cfg(test)]
#[path = "parser_literal_field_tests.rs"]
mod literal_field_tests;
