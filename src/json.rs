//! Minimal JSON parser/serializer (std only).
#[derive(Debug, Clone, PartialEq)]
pub enum Value { Null, Bool(bool), Num(f64), Str(String), Arr(Vec<Value>), Obj(Vec<(String, Value)>) }
impl Value {
    pub fn get(&self, key: &str) -> Option<&Value> {
        if let Value::Obj(pairs) = self { pairs.iter().find(|(k, _)| k == key).map(|(_, v)| v) } else { None }
    }
    pub fn as_str(&self) -> Option<&str> { if let Value::Str(s) = self { Some(s) } else { None } }
    pub fn as_f64(&self) -> Option<f64> { if let Value::Num(n) = self { Some(*n) } else { None } }
    pub fn as_arr(&self) -> Option<&Vec<Value>> { if let Value::Arr(a) = self { Some(a) } else { None } }
}
pub fn escape(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c { '"' => out.push_str("\\\""), '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"), '\r' => out.push_str("\\r"), '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c) }
    }
    out.push('"'); out
}
pub fn stringify(v: &Value) -> String {
    match v {
        Value::Null => "null".into(), Value::Bool(b) => b.to_string(),
        Value::Num(n) => if n.fract() == 0.0 { format!("{}", *n as i64) } else { format!("{:.2}", n) },
        Value::Str(s) => escape(s),
        Value::Arr(a) => format!("[{}]", a.iter().map(stringify).collect::<Vec<_>>().join(",")),
        Value::Obj(p) => format!("{{{}}}", p.iter().map(|(k, v)| format!("{}:{}", escape(k), stringify(v))).collect::<Vec<_>>().join(",")),
    }
}
struct P<'a> { b: &'a [u8], i: usize }
impl<'a> P<'a> {
    fn ws(&mut self) { while self.i < self.b.len() && self.b[self.i].is_ascii_whitespace() { self.i += 1; } }
    fn peek(&mut self) -> Result<u8, String> { self.ws(); self.b.get(self.i).copied().ok_or("unexpected end".into()) }
    fn value(&mut self) -> Result<Value, String> {
        match self.peek()? {
            b'{' => { self.i += 1; let mut pairs = Vec::new();
                if self.peek()? == b'}' { self.i += 1; return Ok(Value::Obj(pairs)); }
                loop { let k = match self.value()? { Value::Str(s) => s, _ => return Err("object key".into()) };
                    if self.peek()? != b':' { return Err("expected :".into()); } self.i += 1;
                    let v = self.value()?; pairs.push((k, v));
                    match self.peek()? { b',' => self.i += 1, b'}' => { self.i += 1; break; } _ => return Err("object".into()) } }
                Ok(Value::Obj(pairs)) }
            b'[' => { self.i += 1; let mut items = Vec::new();
                if self.peek()? == b']' { self.i += 1; return Ok(Value::Arr(items)); }
                loop { items.push(self.value()?);
                    match self.peek()? { b',' => self.i += 1, b']' => { self.i += 1; break; } _ => return Err("array".into()) } }
                Ok(Value::Arr(items)) }
            b'"' => Ok(Value::Str(self.string()?)),
            b't' => self.lit("true", Value::Bool(true)),
            b'f' => self.lit("false", Value::Bool(false)),
            b'n' => self.lit("null", Value::Null),
            _ => self.number(),
        }
    }
    fn lit(&mut self, s: &str, v: Value) -> Result<Value, String> {
        if self.b[self.i..].starts_with(s.as_bytes()) { self.i += s.len(); Ok(v) } else { Err("literal".into()) }
    }
    fn number(&mut self) -> Result<Value, String> {
        let start = self.i;
        while self.i < self.b.len() && matches!(self.b[self.i], b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E') { self.i += 1; }
        std::str::from_utf8(&self.b[start..self.i]).map_err(|e| e.to_string())?
            .parse::<f64>().map(Value::Num).map_err(|e| e.to_string())
    }
    fn string(&mut self) -> Result<String, String> {
        self.i += 1; let mut out = String::new();
        loop {
            let c = *self.b.get(self.i).ok_or("unterminated string")?; self.i += 1;
            match c {
                b'"' => break,
                b'\\' => { let e = *self.b.get(self.i).ok_or("escape")?; self.i += 1;
                    match e { b'n' => out.push('\n'), b't' => out.push('\t'), b'r' => out.push('\r'),
                        b'u' => { let hex = std::str::from_utf8(&self.b[self.i..self.i + 4]).map_err(|e| e.to_string())?;
                            let code = u32::from_str_radix(hex, 16).map_err(|e| e.to_string())?;
                            out.push(char::from_u32(code).unwrap_or('?')); self.i += 4; }
                        other => out.push(other as char) } }
                _ => { let mut buf = vec![c];
                    while self.i < self.b.len() && self.b[self.i] >= 0x80 { buf.push(self.b[self.i]); self.i += 1; }
                    out.push_str(&String::from_utf8_lossy(&buf)); }
            }
        }
        Ok(out)
    }
}
pub fn parse(s: &str) -> Result<Value, String> {
    let mut p = P { b: s.as_bytes(), i: 0 };
    let v = p.value()?; p.ws();
    if p.i != p.b.len() { return Err("trailing data".into()); }
    Ok(v)
}
