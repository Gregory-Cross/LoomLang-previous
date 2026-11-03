//! Minimal strict JSON for the lean4export NDJSON wire format (standard library only).
//!
//! Numbers are unsigned integers only: the 3.1.0 format has no signed or fractional numbers, and
//! big naturals travel as strings (`natVal`). Duplicate object keys are rejected, so no field is
//! ever silently dropped.

use std::collections::HashSet;

/// Member count from which an object's duplicate-key check uses a hash set instead of a scan.
const WIDE_OBJECT: usize = 16;

/// Nesting bound for one record. The 3.1.0 records nest at most four levels (an inductive record's
/// recursor rule); this bound only protects the parser's stack from hostile input.
pub const MAX_DEPTH: usize = 64;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Json {
    Null,
    Bool(bool),
    Int(u64),
    Str(String),
    Arr(Vec<Json>),
    /// Members in input order; keys are unique.
    Obj(Vec<(String, Json)>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JsonErrorKind {
    UnexpectedEnd,
    UnexpectedByte(u8),
    InvalidEscape,
    InvalidUnicode,
    ControlCharacterInString,
    UnsupportedNumber,
    NumberOverflow,
    DuplicateKey,
    TrailingBytes,
    DepthLimit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct JsonError {
    /// Byte offset within the parsed text.
    pub offset: usize,
    pub kind: JsonErrorKind,
}

/// Parses exactly one JSON value; only spaces and tabs may surround it.
pub fn parse(text: &str) -> Result<Json, JsonError> {
    let mut parser = Parser {
        bytes: text.as_bytes(),
        pos: 0,
        document_whitespace: false,
    };
    let value = parser.value(0)?;
    parser.whitespace();
    if parser.pos != parser.bytes.len() {
        return Err(parser.error(JsonErrorKind::TrailingBytes));
    }
    Ok(value)
}

/// Internal selection-document parser; the sole production caller pins raw bytes first.
/// The existing record entry keeps its whitespace policy and every other grammar guard.
pub(crate) fn parse_selection_document(text: &str) -> Result<Json, JsonError> {
    let mut parser = Parser {
        bytes: text.as_bytes(),
        pos: 0,
        document_whitespace: true,
    };
    let value = parser.value(0)?;
    parser.whitespace();
    if parser.pos != parser.bytes.len() {
        return Err(parser.error(JsonErrorKind::TrailingBytes));
    }
    Ok(value)
}

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
    document_whitespace: bool,
}

impl Parser<'_> {
    fn error(&self, kind: JsonErrorKind) -> JsonError {
        JsonError {
            offset: self.pos,
            kind,
        }
    }

    fn peek(&self) -> Result<u8, JsonError> {
        self.bytes
            .get(self.pos)
            .copied()
            .ok_or(self.error(JsonErrorKind::UnexpectedEnd))
    }

    fn whitespace(&mut self) {
        while matches!(self.bytes.get(self.pos), Some(b' ' | b'\t'))
            || (self.document_whitespace && matches!(self.bytes.get(self.pos), Some(b'\n' | b'\r')))
        {
            self.pos += 1;
        }
    }

    fn expect(&mut self, byte: u8) -> Result<(), JsonError> {
        let found = self.peek()?;
        if found != byte {
            return Err(self.error(JsonErrorKind::UnexpectedByte(found)));
        }
        self.pos += 1;
        Ok(())
    }

    fn value(&mut self, depth: usize) -> Result<Json, JsonError> {
        if depth > MAX_DEPTH {
            return Err(self.error(JsonErrorKind::DepthLimit));
        }
        self.whitespace();
        match self.peek()? {
            b'{' => self.object(depth),
            b'[' => self.array(depth),
            b'"' => Ok(Json::Str(self.string()?)),
            b't' => self.literal(b"true", Json::Bool(true)),
            b'f' => self.literal(b"false", Json::Bool(false)),
            b'n' => self.literal(b"null", Json::Null),
            b'0'..=b'9' => self.number(),
            b'-' => Err(self.error(JsonErrorKind::UnsupportedNumber)),
            other => Err(self.error(JsonErrorKind::UnexpectedByte(other))),
        }
    }

    fn literal(&mut self, word: &[u8], value: Json) -> Result<Json, JsonError> {
        if self.bytes[self.pos..].starts_with(word) {
            self.pos += word.len();
            Ok(value)
        } else if self.bytes.len() - self.pos < word.len() {
            Err(self.error(JsonErrorKind::UnexpectedEnd))
        } else {
            Err(self.error(JsonErrorKind::UnexpectedByte(self.bytes[self.pos])))
        }
    }

    fn number(&mut self) -> Result<Json, JsonError> {
        let start = self.pos;
        let mut value: u64 = 0;
        while let Some(&(digit @ b'0'..=b'9')) = self.bytes.get(self.pos) {
            if self.pos > start && self.bytes[start] == b'0' {
                // JSON forbids leading zeros.
                return Err(self.error(JsonErrorKind::UnsupportedNumber));
            }
            value = value
                .checked_mul(10)
                .and_then(|v| v.checked_add(u64::from(digit - b'0')))
                .ok_or(self.error(JsonErrorKind::NumberOverflow))?;
            self.pos += 1;
        }
        if matches!(self.bytes.get(self.pos), Some(b'.' | b'e' | b'E')) {
            return Err(self.error(JsonErrorKind::UnsupportedNumber));
        }
        Ok(Json::Int(value))
    }

    fn hex4(&mut self) -> Result<u32, JsonError> {
        let mut value = 0u32;
        for _ in 0..4 {
            let byte = self.peek()?;
            let digit = (byte as char)
                .to_digit(16)
                .ok_or(self.error(JsonErrorKind::InvalidEscape))?;
            value = value * 16 + digit;
            self.pos += 1;
        }
        Ok(value)
    }

    fn string(&mut self) -> Result<String, JsonError> {
        self.expect(b'"')?;
        let mut out: Vec<u8> = Vec::new();
        loop {
            let byte = self.peek()?;
            match byte {
                b'"' => {
                    self.pos += 1;
                    // The input is valid UTF-8 and escapes produce valid UTF-8.
                    return String::from_utf8(out)
                        .map_err(|_| self.error(JsonErrorKind::InvalidUnicode));
                }
                b'\\' => {
                    self.pos += 1;
                    let escape = self.peek()?;
                    self.pos += 1;
                    let ch = match escape {
                        b'"' => '"',
                        b'\\' => '\\',
                        b'/' => '/',
                        b'b' => '\u{8}',
                        b'f' => '\u{c}',
                        b'n' => '\n',
                        b'r' => '\r',
                        b't' => '\t',
                        b'u' => {
                            let first = self.hex4()?;
                            let code = if (0xD800..0xDC00).contains(&first) {
                                self.expect(b'\\')?;
                                self.expect(b'u')?;
                                let second = self.hex4()?;
                                if !(0xDC00..0xE000).contains(&second) {
                                    return Err(self.error(JsonErrorKind::InvalidUnicode));
                                }
                                0x10000 + ((first - 0xD800) << 10) + (second - 0xDC00)
                            } else if (0xDC00..0xE000).contains(&first) {
                                return Err(self.error(JsonErrorKind::InvalidUnicode));
                            } else {
                                first
                            };
                            char::from_u32(code).ok_or(self.error(JsonErrorKind::InvalidUnicode))?
                        }
                        _ => return Err(self.error(JsonErrorKind::InvalidEscape)),
                    };
                    let mut buffer = [0u8; 4];
                    out.extend_from_slice(ch.encode_utf8(&mut buffer).as_bytes());
                }
                0x00..=0x1F => return Err(self.error(JsonErrorKind::ControlCharacterInString)),
                _ => {
                    out.push(byte);
                    self.pos += 1;
                }
            }
        }
    }

    fn array(&mut self, depth: usize) -> Result<Json, JsonError> {
        self.expect(b'[')?;
        let mut items = Vec::new();
        self.whitespace();
        if self.peek()? == b']' {
            self.pos += 1;
            return Ok(Json::Arr(items));
        }
        loop {
            items.push(self.value(depth + 1)?);
            self.whitespace();
            match self.peek()? {
                b',' => self.pos += 1,
                b']' => {
                    self.pos += 1;
                    return Ok(Json::Arr(items));
                }
                other => return Err(self.error(JsonErrorKind::UnexpectedByte(other))),
            }
        }
    }

    fn object(&mut self, depth: usize) -> Result<Json, JsonError> {
        self.expect(b'{')?;
        let mut members: Vec<(String, Json)> = Vec::new();
        // Duplicate detection is a linear scan for the small fixed records and switches to a hash
        // set for wide objects (for example `mdata` payloads), so it stays linear overall.
        let mut wide_keys: Option<HashSet<String>> = None;
        self.whitespace();
        if self.peek()? == b'}' {
            self.pos += 1;
            return Ok(Json::Obj(members));
        }
        loop {
            self.whitespace();
            let key_at = self.pos;
            let key = self.string()?;
            let duplicate = match wide_keys.as_mut() {
                Some(keys) => !keys.insert(key.clone()),
                None => members.iter().any(|(existing, _)| *existing == key),
            };
            if duplicate {
                return Err(JsonError {
                    offset: key_at,
                    kind: JsonErrorKind::DuplicateKey,
                });
            }
            if wide_keys.is_none() && members.len() + 1 >= WIDE_OBJECT {
                let mut keys: HashSet<String> = members.iter().map(|(k, _)| k.clone()).collect();
                keys.insert(key.clone());
                wide_keys = Some(keys);
            }
            self.whitespace();
            self.expect(b':')?;
            let value = self.value(depth + 1)?;
            members.push((key, value));
            self.whitespace();
            match self.peek()? {
                b',' => self.pos += 1,
                b'}' => {
                    self.pos += 1;
                    return Ok(Json::Obj(members));
                }
                other => return Err(self.error(JsonErrorKind::UnexpectedByte(other))),
            }
        }
    }
}

/// Writes `value` compactly with object keys in byte order, the form lean4export 3.1.0 emits
/// (Lean's `Json.compress`). Strings follow Lean's `Json.escape`: quote, backslash, line feed and
/// carriage return are written `\"`, `\\`, `\n` and `\r`; every other character below U+0020, tab
/// included, is written `\u00xx` with lowercase hex digits; everything else, DEL and non-ASCII
/// included, is written as raw UTF-8.
///
/// The general guarantee is field-level: parsing the output gives the same value. Byte equality
/// with an input holds only when that input is already in this canonical form, as both pinned
/// captures are. Reordered keys, whitespace, `\u` escapes of ordinary characters or another legal
/// escape spelling are all rewritten.
pub fn write_canonical(value: &Json, out: &mut Vec<u8>) {
    match value {
        Json::Null => out.extend_from_slice(b"null"),
        Json::Bool(true) => out.extend_from_slice(b"true"),
        Json::Bool(false) => out.extend_from_slice(b"false"),
        Json::Int(n) => out.extend_from_slice(n.to_string().as_bytes()),
        Json::Str(s) => write_string(s, out),
        Json::Arr(items) => {
            out.push(b'[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(b',');
                }
                write_canonical(item, out);
            }
            out.push(b']');
        }
        Json::Obj(members) => {
            let mut sorted: Vec<&(String, Json)> = members.iter().collect();
            sorted.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));
            out.push(b'{');
            for (i, (key, item)) in sorted.into_iter().enumerate() {
                if i > 0 {
                    out.push(b',');
                }
                write_string(key, out);
                out.push(b':');
                write_canonical(item, out);
            }
            out.push(b'}');
        }
    }
}

fn write_string(text: &str, out: &mut Vec<u8>) {
    out.push(b'"');
    for ch in text.chars() {
        match ch {
            '"' => out.extend_from_slice(b"\\\""),
            '\\' => out.extend_from_slice(b"\\\\"),
            '\n' => out.extend_from_slice(b"\\n"),
            '\r' => out.extend_from_slice(b"\\r"),
            // Lean has no short form for tab, backspace or form feed.
            c if (c as u32) < 0x20 => {
                out.extend_from_slice(format!("\\u{:04x}", c as u32).as_bytes());
            }
            c => {
                let mut buffer = [0u8; 4];
                out.extend_from_slice(c.encode_utf8(&mut buffer).as_bytes());
            }
        }
    }
    out.push(b'"');
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selection_document_whitespace_only() {
        let text = " \t\r\n{\r\n\"a\"\t:\n[1,\r\ntrue, null]\n}\r\n";
        assert_eq!(
            parse_selection_document(text).unwrap(),
            parse("{\"a\":[1,true,null]}").unwrap()
        );
        assert!(parse(text).is_err());
        // Newlines remain forbidden inside strings, and non-JSON whitespace is refused.
        assert_eq!(
            parse_selection_document("\"a\nb\"").unwrap_err().kind,
            JsonErrorKind::ControlCharacterInString
        );
        assert_eq!(
            parse_selection_document("\u{b}{}").unwrap_err().kind,
            JsonErrorKind::UnexpectedByte(11)
        );
        assert_eq!(
            parse_selection_document("\u{c}{}").unwrap_err().kind,
            JsonErrorKind::UnexpectedByte(12)
        );
    }

    #[test]
    fn selection_document_preserves_other_refusals() {
        let cases = [
            ("{\n\"a\":1,\n\"a\":2\n}", JsonErrorKind::DuplicateKey),
            ("\n-1\n", JsonErrorKind::UnsupportedNumber),
            ("\n1.5\n", JsonErrorKind::UnsupportedNumber),
            ("\n01\n", JsonErrorKind::UnsupportedNumber),
            ("\n18446744073709551616\n", JsonErrorKind::NumberOverflow),
            ("{}\n{}", JsonErrorKind::TrailingBytes),
            ("{\n\"a\":\n", JsonErrorKind::UnexpectedEnd),
            ("[\n1,\n]", JsonErrorKind::UnexpectedByte(b']')),
            ("\"\\x\"", JsonErrorKind::InvalidEscape),
            ("\"\\udc00\"", JsonErrorKind::InvalidUnicode),
        ];
        for (text, expected) in cases {
            assert_eq!(
                parse_selection_document(text).unwrap_err().kind,
                expected,
                "{text:?}"
            );
        }
        let deep = "[\n".repeat(MAX_DEPTH + 2);
        assert_eq!(
            parse_selection_document(&deep).unwrap_err().kind,
            JsonErrorKind::DepthLimit
        );
    }

    #[test]
    fn parses_and_rewrites_canonically() {
        // Escapes are assembled from a backslash character so the source holds no literal escape
        // text: the escape for é (hex 00e9) and the surrogate pair d83d de00 (U+1F600).
        let bs = '\\';
        let text =
            format!("{{\"b\":[1,true,null],\"a\":{{\"s\":\"x{bs}u00e9{bs}ud83d{bs}ude00\"}}}}");
        assert!(text.contains("u00e9") && text.contains(bs));
        let value = parse(&text).unwrap();
        let mut out = Vec::new();
        write_canonical(&value, &mut out);
        assert_eq!(
            String::from_utf8(out).unwrap(),
            "{\"a\":{\"s\":\"x\u{e9}\u{1F600}\"},\"b\":[1,true,null]}"
        );
        // Raw UTF-8 input gives the same value.
        assert_eq!(
            parse("{\"b\":[1,true,null],\"a\":{\"s\":\"x\u{e9}\u{1F600}\"}}").unwrap(),
            value
        );
    }

    #[test]
    fn wide_objects_still_reject_duplicate_keys() {
        let members: Vec<String> = (0..40).map(|i| format!("\"k{i}\":{i}")).collect();
        let wide = format!("{{{}}}", members.join(","));
        assert!(matches!(parse(&wide), Ok(Json::Obj(m)) if m.len() == 40));
        let duplicate = format!("{{{},\"k3\":0}}", members.join(","));
        assert_eq!(
            parse(&duplicate).unwrap_err().kind,
            JsonErrorKind::DuplicateKey
        );
    }

    #[test]
    fn rejects_what_the_format_never_uses() {
        let kind = |text: &str| parse(text).unwrap_err().kind;
        assert_eq!(kind(r#"{"a":1,"a":2}"#), JsonErrorKind::DuplicateKey);
        assert_eq!(kind("-1"), JsonErrorKind::UnsupportedNumber);
        assert_eq!(kind("1.5"), JsonErrorKind::UnsupportedNumber);
        assert_eq!(kind("01"), JsonErrorKind::UnsupportedNumber);
        assert_eq!(kind("18446744073709551616"), JsonErrorKind::NumberOverflow);
        assert_eq!(kind(r#""\ud800x""#), JsonErrorKind::UnexpectedByte(b'x'));
        assert_eq!(kind(r#""\udc00""#), JsonErrorKind::InvalidUnicode);
        assert_eq!(kind("\"a\u{1}\""), JsonErrorKind::ControlCharacterInString);
        assert_eq!(kind("{\"a\":1} x"), JsonErrorKind::TrailingBytes);
        assert_eq!(kind("{\"a\":"), JsonErrorKind::UnexpectedEnd);
        let deep = "[".repeat(MAX_DEPTH + 2);
        assert_eq!(kind(&deep), JsonErrorKind::DepthLimit);
    }

    // Regression controls for the scale probe's R9 finding (2026-10-08): lean4export wrote a tab
    // as `\u0009` where this writer wrote `\t`. The expected forms below are Lean 4.34.0's
    // `Json.escapeAux` (`Lean/Data/Json/Printer.lean`), written out by hand.

    fn written(text: &str) -> String {
        let mut out = Vec::new();
        write_canonical(&Json::Str(text.to_owned()), &mut out);
        String::from_utf8(out).unwrap()
    }

    /// Lean's spelling of each character from U+0000 to U+001F, indexed by code point.
    const LEAN_CONTROL_FORMS: [&str; 32] = [
        r"\u0000", r"\u0001", r"\u0002", r"\u0003", r"\u0004", r"\u0005", r"\u0006", r"\u0007",
        r"\u0008", r"\u0009", r"\n", r"\u000b", r"\u000c", r"\r", r"\u000e", r"\u000f", r"\u0010",
        r"\u0011", r"\u0012", r"\u0013", r"\u0014", r"\u0015", r"\u0016", r"\u0017", r"\u0018",
        r"\u0019", r"\u001a", r"\u001b", r"\u001c", r"\u001d", r"\u001e", r"\u001f",
    ];

    #[test]
    fn lean_c4_tab_line_round_trips_byte_equal() {
        // Line 18,141,968 of the C4 capture closure-4-ideal-basic.ndjson (34 bytes, SHA-256
        // 897ffa11…), the only `\u` escape in the four captures.
        let line = r#"{"ie":16702605,"strVal":":\u0009"}"#;
        let value = parse(line).unwrap();
        assert_eq!(
            value,
            Json::Obj(vec![
                ("ie".to_owned(), Json::Int(16_702_605)),
                ("strVal".to_owned(), Json::Str(":\t".to_owned())),
            ])
        );
        let mut out = Vec::new();
        write_canonical(&value, &mut out);
        assert_eq!(String::from_utf8(out).unwrap(), line);
    }

    #[test]
    fn writes_control_characters_quote_backslash_and_del_as_lean_does() {
        for (code, form) in LEAN_CONTROL_FORMS.iter().enumerate() {
            let ch = char::from_u32(code as u32).unwrap().to_string();
            let expected = format!("\"{form}\"");
            assert_eq!(written(&ch), expected, "U+{code:04X}");
            assert_eq!(parse(&expected).unwrap(), Json::Str(ch), "U+{code:04X}");
        }
        assert_eq!(written("\""), r#""\"""#);
        assert_eq!(written("\\"), r#""\\""#);
        // At or above U+0020 Lean escapes only quote and backslash: DEL, C1 controls, U+2028 and
        // astral characters are written raw.
        for raw in ["\u{7f}", "\u{80}", "\u{9f}", "\u{2028}", "\u{1F600}"] {
            assert_eq!(written(raw), format!("\"{raw}\""));
        }
    }

    #[test]
    fn parse_then_write_rewrites_spellings_lean_never_emits() {
        // (accepted input, its value, Lean's spelling of that value)
        let cases = [
            (r#""\t""#, "\t", r#""\u0009""#),
            (r#""\b""#, "\u{8}", r#""\u0008""#),
            (r#""\f""#, "\u{c}", r#""\u000c""#),
            (r#""\/""#, "/", r#""/""#),
            (r#""\u000A""#, "\n", r#""\n""#),
            (r#""\u000D""#, "\r", r#""\r""#),
            (r#""\u000B""#, "\u{b}", r#""\u000b""#),
            (r#""\u001F""#, "\u{1f}", r#""\u001f""#),
            (r#""\u0022""#, "\"", r#""\"""#),
            (r#""\u005C""#, "\\", r#""\\""#),
            (r#""\u0041""#, "A", r#""A""#),
            (r#""\u007F""#, "\u{7f}", "\"\u{7f}\""),
            (r#""\u00E9""#, "\u{e9}", "\"\u{e9}\""),
            (r#""\uD83D\uDE00""#, "\u{1F600}", "\"\u{1F600}\""),
        ];
        for (input, value, lean) in cases {
            let parsed = parse(input).unwrap();
            assert_eq!(parsed, Json::Str(value.to_owned()), "{input}");
            let mut out = Vec::new();
            write_canonical(&parsed, &mut out);
            assert_eq!(String::from_utf8(out).unwrap(), lean, "{input}");
            assert_eq!(parse(lean).unwrap(), parsed, "{input}");
        }
    }
}
