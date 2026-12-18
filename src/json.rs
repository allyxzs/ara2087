//! Minimal JSON parser/escaper (std only).
use std::collections::BTreeMap;
#[derive(Debug, Clone, PartialEq)]
pub enum Json { Null, Bool(bool), Num(f64), Str(String), Arr(Vec<Json>), Obj(BTreeMap<String, Json>) }
impl Json {
    pub fn get(&self, key: &str) -> Option<&Json> {
        if let Json::Obj(m) = self { m.get(key) } else { None }
    }
    pub fn as_str(&self) -> Option<&str> { if let Json::Str(s) = self { Some(s) } else { None } }
    pub fn as_num(&self) -> Option<f64> { if let Json::Num(v) = self { Some(*v) } else { None } }
    pub fn as_arr(&self) -> Option<&Vec<Json>> { if let Json::Arr(v) = self { Some(v) } else { None } }
}
pub fn escape(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c { '"' => out.push_str("\\\""), '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"), '\r' => out.push_str("\\r"), '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c) }
    }
    out
}
struct P { chars: Vec<char>, i: usize }
impl P {
    fn ws(&mut self) { while self.i < self.chars.len() && self.chars[self.i].is_whitespace() { self.i += 1; } }
    fn peek(&self) -> Option<char> { self.chars.get(self.i).copied() }
    fn value(&mut self) -> Result<Json, String> {
        self.ws();
        match self.peek().ok_or("unexpected end")? {
            '{' => { self.i += 1; let mut m = BTreeMap::new(); self.ws();
                if self.peek() == Some('}') { self.i += 1; return Ok(Json::Obj(m)); }
                loop { self.ws(); let k = match self.value()? { Json::Str(s) => s, _ => return Err("object key must be string".into()) };
                    self.ws(); if self.peek() != Some(':') { return Err("expected :".into()); } self.i += 1;
                    let v = self.value()?; m.insert(k, v); self.ws();
                    match self.peek() { Some(',') => { self.i += 1; } Some('}') => { self.i += 1; break; } _ => return Err("expected , or }".into()) } }
                Ok(Json::Obj(m)) }
            '[' => { self.i += 1; let mut v = Vec::new(); self.ws();
                if self.peek() == Some(']') { self.i += 1; return Ok(Json::Arr(v)); }
                loop { v.push(self.value()?); self.ws();
                    match self.peek() { Some(',') => { self.i += 1; } Some(']') => { self.i += 1; break; } _ => return Err("expected , or ]".into()) } }
                Ok(Json::Arr(v)) }
            '"' => Ok(Json::Str(self.string()?)),
            't' => self.lit("true", Json::Bool(true)),
            'f' => self.lit("false", Json::Bool(false)),
            'n' => self.lit("null", Json::Null),
            _ => self.number(),
        }
    }
    fn lit(&mut self, word: &str, val: Json) -> Result<Json, String> {
        for c in word.chars() { if self.peek() != Some(c) { return Err("bad literal".into()); } self.i += 1; }
        Ok(val)
    }
    fn string(&mut self) -> Result<String, String> {
        self.i += 1; let mut out = String::new();
        loop {
            let c = self.peek().ok_or("unterminated string")?; self.i += 1;
            match c {
                '"' => break,
                '\\' => { let e = self.peek().ok_or("bad escape")?; self.i += 1;
                    match e { '"' => out.push('"'), '\\' => out.push('\\'), '/' => out.push('/'),
                        'n' => out.push('\n'), 'r' => out.push('\r'), 't' => out.push('\t'),
                        'b' => out.push('\u{0008}'), 'f' => out.push('\u{000c}'),
                        'u' => { let mut code = 0u32;
                            for _ in 0..4 { let h = self.peek().ok_or("bad \\u")?; self.i += 1;
                                code = code * 16 + h.to_digit(16).ok_or("bad hex")?; }
                            out.push(char::from_u32(code).unwrap_or('\u{fffd}')); }
                        _ => return Err("bad escape".into()) } }
                c => out.push(c),
            }
        }
        Ok(out)
    }
    fn number(&mut self) -> Result<Json, String> {
        let start = self.i;
        while self.i < self.chars.len() && "-+0123456789.eE".contains(self.chars[self.i]) { self.i += 1; }
        if start == self.i { return Err("bad value".into()); }
        let s: String = self.chars[start..self.i].iter().collect();
        s.parse::<f64>().map(Json::Num).map_err(|_| "bad number".to_string())
    }
}
pub fn parse(text: &str) -> Result<Json, String> {
    let mut p = P { chars: text.chars().collect(), i: 0 };
    let v = p.value()?; p.ws();
    if p.i != p.chars.len() { return Err("trailing characters".into()); }
    Ok(v)
}
