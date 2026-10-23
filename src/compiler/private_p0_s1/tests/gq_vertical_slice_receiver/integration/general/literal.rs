//! Small literal reader: bind the kernel-checked parsed theorem to actual bytes.
use super::*;
struct Reader<'a> {
    s: &'a str,
    p: usize,
}
impl Reader<'_> {
    fn ws(&mut self) {
        while self.s.as_bytes().get(self.p).is_some_and(u8::is_ascii_whitespace) {
            self.p += 1;
        }
    }
    fn eat(&mut self, t: &str) -> bool {
        self.ws();
        if self.s[self.p..].starts_with(t) {
            self.p += t.len();
            true
        } else {
            false
        }
    }
    fn value(&mut self, depth: usize) -> Result<Value> {
        require(depth <= 64, Refusal::EvidenceAssociation)?;
        if self.eat(".a") {
            require(self.eat("["), Refusal::EvidenceAssociation)?;
            let mut a = Vec::new();
            if !self.eat("]") {
                loop {
                    a.push(self.value(depth + 1)?);
                    if self.eat("]") {
                        break;
                    }
                    require(self.eat(","), Refusal::EvidenceAssociation)?;
                }
            }
            Ok(Value::Array(a))
        } else if self.eat(".t") {
            require(self.eat(".j"), Refusal::EvidenceAssociation)?;
            let b = self.p;
            while self
                .s
                .as_bytes()
                .get(self.p)
                .is_some_and(|c| c.is_ascii_alphanumeric() || *c == b'_')
            {
                self.p += 1;
            }
            let tag = &self.s[b..self.p];
            require(!tag.is_empty(), Refusal::EvidenceAssociation)?;
            Ok(json!(match tag {
                "ordered_normalized_table" => "ordered normalized table".into(),
                "post_step_empty_markers" => "post-step empty markers".into(),
                "physical_prefix_range_evidence" => "physical-prefix range evidence".into(),
                _ => tag.replace('_', "-"),
            }))
        } else if self.eat(".n") {
            let paren = self.eat("(");
            self.ws();
            let b = self.p;
            if self.s.as_bytes().get(self.p) == Some(&b'-') {
                self.p += 1;
            }
            while self.s.as_bytes().get(self.p).is_some_and(u8::is_ascii_digit) {
                self.p += 1;
            }
            let text = &self.s[b..self.p];
            require(!text.is_empty() && text != "-", Refusal::EvidenceAssociation)?;
            if paren {
                require(self.eat(")"), Refusal::EvidenceAssociation)?;
            }
            Ok(json!(text))
        } else if self.eat(".h") {
            self.ws();
            let mut de = serde_json::Deserializer::from_str(&self.s[self.p..]).into_iter::<String>();
            let v = de
                .next()
                .ok_or(Refusal::EvidenceAssociation)?
                .map_err(|_| Refusal::EvidenceAssociation)?;
            self.p += de.byte_offset();
            Ok(json!(v))
        } else {
            Err(Refusal::EvidenceAssociation.into())
        }
    }
}
pub(super) fn bind(source: &str, name: &str, expected: &Value) -> Result<()> {
    let marker = format!("def {name} : JV :=");
    let parts = source.split(&marker).collect::<Vec<_>>();
    require(parts.len() == 2, Refusal::EvidenceAssociation)?;
    let actual = Reader { s: parts[1], p: 0 }.value(0)?;
    require(actual == *expected, Refusal::EvidenceAssociation)
}
