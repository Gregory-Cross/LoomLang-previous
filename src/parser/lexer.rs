// src/parser/lexer.rs
// src/parser/lexer.rs
// Lexer for Loom 1.0 - Radically simplified structural calculus tokenization

use std::iter::Peekable;
use std::str::CharIndices;

// --- Position and Span Tracking ---

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash)]
pub struct Position {
    pub line: usize,
    pub column: usize,
    pub offset: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash)]
pub struct Span {
    pub start: Position,
    pub end: Position,
}

impl Span {
    pub fn merge(self, other: Span) -> Span {
        Span {
            start: if self.start.offset < other.start.offset {
                self.start
            } else {
                other.start
            },
            end: if self.end.offset > other.end.offset {
                self.end
            } else {
                other.end
            },
        }
    }
}

// --- Token Definition ---

#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    // A single, unified token for all names (alphabetic + symbolic)
    Atom(String, Span),

    // Literals
    Int(String, Span),
    HexInt(String, Span),
    HexRational(String, String, Span), // (numerator, denominator)
    String(String, Span),
    Char(char, Span),

    // Delimiters
    LParen(Span),
    RParen(Span),
    LBrace(Span),
    RBrace(Span),
    LBracket(Span),
    RBracket(Span),
    LAngle(Span),
    RAngle(Span),

    // Separators
    Comma(Span),
    Colon(Span), // Week 16 Phase 3.5: For field_name: Type syntax

    // End marker
    Eof(Span),
}

#[derive(Debug, Clone, PartialEq)]
pub struct LexError {
    pub message: String,
    pub span: Span,
}

impl LexError {
    pub fn new(message: impl Into<String>, span: Span) -> Self {
        Self {
            message: message.into(),
            span,
        }
    }
}

// --- Lexer Implementation ---

pub struct Lexer<'a> {
    source: &'a str,
    chars: Peekable<CharIndices<'a>>,
    current_pos: Position,
    start_pos: Position,
}

impl<'a> Lexer<'a> {
    pub fn new(source: &'a str) -> Self {
        Self {
            source,
            chars: source.char_indices().peekable(),
            current_pos: Position::default(),
            start_pos: Position::default(),
        }
    }

    pub fn lex(source: &'a str) -> Result<Vec<Token>, Vec<LexError>> {
        let mut lexer = Self::new(source);
        let mut tokens = Vec::new();
        let mut errors = Vec::new();

        loop {
            match lexer.next_token() {
                Ok(token) => {
                    let is_eof = matches!(token, Token::Eof(_));
                    tokens.push(token);
                    if is_eof {
                        break;
                    }
                }
                Err(err) => {
                    errors.push(err);
                    lexer.skip_to_recovery_point();
                }
            }
        }

        if errors.is_empty() {
            Ok(tokens)
        } else {
            Err(errors)
        }
    }

    fn next_token(&mut self) -> Result<Token, LexError> {
        // Skip all trivia (whitespace and comments) using fixed-point iteration
        self.skip_trivia()?;

        self.start_pos = self.current_pos;

        match self.peek() {
            None => Ok(Token::Eof(self.span_from_start())),

            // CRITICAL: Check delimiters FIRST (before atoms)
            // This prevents ambiguity (e.g., '<' as delimiter vs operator)
            Some('(') => {
                self.advance();
                Ok(Token::LParen(self.span_from_start()))
            }
            Some(')') => {
                self.advance();
                Ok(Token::RParen(self.span_from_start()))
            }
            Some('{') => {
                self.advance();
                Ok(Token::LBrace(self.span_from_start()))
            }
            Some('}') => {
                self.advance();
                Ok(Token::RBrace(self.span_from_start()))
            }
            Some('[') => {
                self.advance();
                Ok(Token::LBracket(self.span_from_start()))
            }
            Some(']') => {
                self.advance();
                Ok(Token::RBracket(self.span_from_start()))
            }
            Some('<') => {
                // Context-sensitive: Check if it's a comparison operator or angle bracket
                match self.peek_next() {
                    Some('=') => {
                        // "<=" is always an operator
                        self.lex_atom()
                    }
                    Some('{') | Some('(') => {
                        // "<{" or "<(" → comparison operator
                        self.lex_atom()
                    }
                    Some(ch) if ch.is_alphabetic() => {
                        // "<Name" → angle bracket for generics (e.g., List<Int>)
                        self.advance();
                        Ok(Token::LAngle(self.span_from_start()))
                    }
                    _ => {
                        // Default to angle bracket
                        self.advance();
                        Ok(Token::LAngle(self.span_from_start()))
                    }
                }
            }
            Some('>') => {
                // Context-sensitive: Check if it's a comparison operator or angle bracket
                match self.peek_next() {
                    Some('=') => {
                        // ">=" is always an operator
                        self.lex_atom()
                    }
                    Some('{') | Some('(') => {
                        // ">{" or ">(" → comparison operator
                        self.lex_atom()
                    }
                    _ => {
                        // Default to angle bracket (closing generic)
                        self.advance();
                        Ok(Token::RAngle(self.span_from_start()))
                    }
                }
            }
            Some(',') => {
                self.advance();
                Ok(Token::Comma(self.span_from_start()))
            }
            Some(':') => {
                self.advance();
                Ok(Token::Colon(self.span_from_start()))
            }

            // Literals
            Some('"') => self.lex_string(),
            Some('\'') => self.lex_char(),
            Some('0') if self.peek_next() == Some('x') => self.lex_hex(),
            Some(ch) if ch.is_ascii_digit() => self.lex_int(),

            // Atoms (both alphabetic and symbolic) - checked LAST
            Some(ch) if is_atom_start_alpha(ch) || is_atom_symbolic(ch) => self.lex_atom(),

            Some(ch) => Err(LexError::new(
                format!("Unexpected character: '{}'", ch),
                self.span_from_start(),
            )),
        }
    }

    // --- Atom Lexing (Unified) ---

    fn lex_atom(&mut self) -> Result<Token, LexError> {
        let first_char = self.peek().unwrap();

        if is_atom_start_alpha(first_char) {
            // Alphanumeric atom (with support for dotted identifiers like Eq.eq.Int)
            self.advance();
            while let Some(ch) = self.peek() {
                if is_atom_continue_alpha(ch) {
                    self.advance();
                } else if ch == '.' || ch == '/' {
                    // Peek ahead: only consume dot/slash if followed by alphabetic character
                    // This allows Eq.eq.Int or stdlib/list but stops at Int(5
                    if let Some(next_ch) = self.peek_next() {
                        if next_ch.is_alphabetic() {
                            self.advance(); // consume the dot/slash
                        // Continue lexing (next iteration will consume the alpha char)
                        } else {
                            break; // dot/slash not followed by alpha, stop here
                        }
                    } else {
                        break; // dot/slash at end of input, stop here
                    }
                } else {
                    break;
                }
            }
        } else if is_atom_symbolic(first_char) {
            // Symbolic atom
            while let Some(ch) = self.peek() {
                if is_atom_symbolic(ch) {
                    self.advance();
                } else {
                    break;
                }
            }
        } else {
            unreachable!("dispatch should have caught this");
        }

        let lexeme = &self.source[self.start_pos.offset..self.current_pos.offset];
        Ok(Token::Atom(lexeme.to_string(), self.span_from_start()))
    }

    // --- Base-10 Number Lexing ---

    fn lex_int(&mut self) -> Result<Token, LexError> {
        let start = self.current_pos.offset;
        while let Some(ch) = self.peek() {
            if ch.is_ascii_digit() || ch == '_' {
                self.advance();
            } else {
                break;
            }
        }
        let raw = &self.source[start..self.current_pos.offset];
        let cleaned = raw.replace('_', "");
        Ok(Token::Int(cleaned, self.span_from_start()))
    }

    // --- Hex Number Lexing ---

    fn lex_hex(&mut self) -> Result<Token, LexError> {
        self.advance(); // '0'
        self.advance(); // 'x'

        let num_str = self.consume_hex_digits()?;

        // Check for rational (/)
        if self.peek() == Some('/') {
            self.advance(); // '/'

            // Must have 0x for denominator
            if !matches!((self.peek(), self.peek_next()), (Some('0'), Some('x'))) {
                return Err(LexError::new(
                    "Rational denominator must be hex (0x...)",
                    self.span_from_start(),
                ));
            }
            self.advance(); // '0'
            self.advance(); // 'x'

            let denom_str = self.consume_hex_digits()?;

            Ok(Token::HexRational(
                num_str,
                denom_str,
                self.span_from_start(),
            ))
        } else {
            Ok(Token::HexInt(num_str, self.span_from_start()))
        }
    }

    fn consume_hex_digits(&mut self) -> Result<String, LexError> {
        let start = self.current_pos.offset;

        // Consume all hex digits and underscores
        while let Some(ch) = self.peek() {
            if ch.is_ascii_hexdigit() || ch == '_' {
                self.advance();
            } else {
                break;
            }
        }

        let raw = &self.source[start..self.current_pos.offset];

        // VALIDATION: Check underscore placement
        if raw.starts_with('_') || raw.ends_with('_') || raw.contains("__") {
            return Err(LexError::new(
                "Invalid underscore placement in hex literal",
                self.span_from_start(),
            ));
        }

        // Strip underscores and validate all remaining chars are hex
        let cleaned = raw.replace('_', "");
        if cleaned.is_empty() || !cleaned.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err(LexError::new("Invalid hex literal", self.span_from_start()));
        }

        Ok(cleaned)
    }

    // --- String Lexing ---

    fn lex_string(&mut self) -> Result<Token, LexError> {
        self.advance(); // opening "

        let mut value = String::new();

        loop {
            match self.peek() {
                Some('"') => {
                    self.advance();
                    return Ok(Token::String(value, self.span_from_start()));
                }
                Some('\\') => {
                    self.advance();
                    let escaped = match self.peek() {
                        Some('n') => {
                            self.advance();
                            '\n'
                        }
                        Some('r') => {
                            self.advance();
                            '\r'
                        }
                        Some('t') => {
                            self.advance();
                            '\t'
                        }
                        Some('\\') => {
                            self.advance();
                            '\\'
                        }
                        Some('"') => {
                            self.advance();
                            '"'
                        }
                        Some('u') => self.lex_unicode_escape()?,
                        Some(ch) => {
                            return Err(LexError::new(
                                format!("Invalid escape sequence: \\{}", ch),
                                self.span_from_start(),
                            ));
                        }
                        None => {
                            return Err(LexError::new(
                                "Unterminated string",
                                self.span_from_start(),
                            ));
                        }
                    };
                    value.push(escaped);
                }
                Some(ch) => {
                    self.advance();
                    value.push(ch);
                }
                None => {
                    return Err(LexError::new("Unterminated string", self.span_from_start()));
                }
            }
        }
    }

    // --- Char Lexing ---

    fn lex_char(&mut self) -> Result<Token, LexError> {
        self.advance(); // opening '

        let value = match self.peek() {
            Some('\\') => {
                self.advance();
                match self.peek() {
                    Some('n') => {
                        self.advance();
                        '\n'
                    }
                    Some('r') => {
                        self.advance();
                        '\r'
                    }
                    Some('t') => {
                        self.advance();
                        '\t'
                    }
                    Some('\\') => {
                        self.advance();
                        '\\'
                    }
                    Some('\'') => {
                        self.advance();
                        '\''
                    }
                    Some('u') => self.lex_unicode_escape()?,
                    Some(ch) => {
                        return Err(LexError::new(
                            format!("Invalid escape sequence in char literal: \\{}", ch),
                            self.span_from_start(),
                        ));
                    }
                    None => {
                        return Err(LexError::new(
                            "Unterminated char literal",
                            self.span_from_start(),
                        ));
                    }
                }
            }
            Some(ch) => {
                self.advance();
                ch
            }
            None => {
                return Err(LexError::new("Empty char literal", self.span_from_start()));
            }
        };

        if self.peek() != Some('\'') {
            return Err(LexError::new(
                "Char literal must be closed with '",
                self.span_from_start(),
            ));
        }
        self.advance(); // closing '

        Ok(Token::Char(value, self.span_from_start()))
    }

    fn lex_unicode_escape(&mut self) -> Result<char, LexError> {
        self.advance(); // 'u'

        if self.peek() != Some('{') {
            return Err(LexError::new(
                "Unicode escape must be \\u{...}",
                self.span_from_start(),
            ));
        }
        self.advance(); // '{'

        let mut hex = String::new();
        loop {
            match self.peek() {
                Some('}') => {
                    self.advance();
                    break;
                }
                Some(ch) if ch.is_ascii_hexdigit() => {
                    self.advance();
                    hex.push(ch);
                }
                _ => {
                    return Err(LexError::new(
                        "Invalid unicode escape",
                        self.span_from_start(),
                    ));
                }
            }
        }

        if hex.is_empty() || hex.len() > 6 {
            return Err(LexError::new(
                "Unicode escape must be 1-6 hex digits",
                self.span_from_start(),
            ));
        }

        let code = u32::from_str_radix(&hex, 16).map_err(|_| {
            LexError::new(
                "Invalid hex value in unicode escape",
                self.span_from_start(),
            )
        })?;
        char::from_u32(code)
            .ok_or_else(|| LexError::new("Invalid unicode code point", self.span_from_start()))
    }

    // --- Trivia Skipping (Whitespace + Comments) ---

    /// Skip all trivia (whitespace and comments) using fixed-point iteration.
    /// This ensures consecutive comments separated by whitespace are properly handled.
    fn skip_trivia(&mut self) -> Result<(), LexError> {
        loop {
            let before = self.current_pos.offset;
            self.skip_whitespace();
            self.skip_comments()?;
            let after = self.current_pos.offset;

            if before == after {
                break; // Fixed point reached - no more trivia to skip
            }
        }
        Ok(())
    }

    fn skip_comments(&mut self) -> Result<(), LexError> {
        loop {
            match (self.peek(), self.peek_next()) {
                (Some('/'), Some('/')) => {
                    // Line comment
                    self.advance();
                    self.advance();
                    while self.peek().is_some() && self.peek() != Some('\n') {
                        self.advance();
                    }
                }
                (Some('/'), Some('*')) => {
                    // Block comment
                    self.advance();
                    self.advance();

                    loop {
                        match (self.peek(), self.peek_next()) {
                            (Some('*'), Some('/')) => {
                                self.advance();
                                self.advance();
                                break;
                            }
                            (None, _) => {
                                return Err(LexError::new(
                                    "Unterminated block comment",
                                    self.span_from_start(),
                                ));
                            }
                            _ => {
                                self.advance();
                            }
                        }
                    }
                }
                _ => break,
            }
        }
        Ok(())
    }

    // --- Helper Methods ---

    fn skip_whitespace(&mut self) {
        while let Some(ch) = self.peek() {
            if ch.is_whitespace() {
                self.advance();
            } else {
                break;
            }
        }
    }

    fn skip_to_recovery_point(&mut self) {
        while let Some(ch) = self.peek() {
            if ch.is_whitespace() {
                break;
            }
            if matches!(ch, '(' | ')' | '{' | '}' | '[' | ']' | '<' | '>' | ',') {
                break;
            }
            if is_atom_start_alpha(ch) || is_atom_symbolic(ch) {
                break;
            }
            self.advance();
        }
    }

    fn advance(&mut self) -> Option<(usize, char)> {
        let next = self.chars.next();
        if let Some((offset, ch)) = next {
            if ch == '\n' {
                self.current_pos.line += 1;
                self.current_pos.column = 0;
            } else {
                self.current_pos.column += 1;
            }
            self.current_pos.offset = offset + ch.len_utf8();
        }
        next
    }

    fn peek(&mut self) -> Option<char> {
        self.chars.peek().map(|(_, ch)| *ch)
    }

    fn peek_next(&self) -> Option<char> {
        let mut iter = self.chars.clone();
        iter.next();
        iter.peek().map(|(_, ch)| *ch)
    }

    fn span_from_start(&self) -> Span {
        Span {
            start: self.start_pos,
            end: self.current_pos,
        }
    }
}

// --- Helper Functions ---

fn is_atom_start_alpha(ch: char) -> bool {
    ch.is_alphabetic() || ch == '_'
}

fn is_atom_continue_alpha(ch: char) -> bool {
    ch.is_alphanumeric() || ch == '_' || ch == '\''
}

fn is_atom_symbolic(ch: char) -> bool {
    matches!(
        ch,
        '+' | '-'
            | '*'
            | '/'
            | '='  // Comparison and equality operators
            | '!'
            | '<'  // Phase 14B: Context-sensitive - can be comparison or angle bracket
            | '>'  // Phase 14B: Context-sensitive - can be comparison or angle bracket
            | '&'
            | '|'
            | '~'
            | '.'
            | ':'
            | '∇'  // Fork (parallel composition)
            | '˘'  // Converse (relation reversal)
            | '□'  // Necessity (RTL)
            | '◇'  // Possibility (RTL)
            | '○'  // Composition
            | '∧'  // Conjunction (structural composition)
            | '∨' // Disjunction (structural composition)
    )
}
