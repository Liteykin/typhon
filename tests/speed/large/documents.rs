//! A reader and a writer for JSON, tried on a large generated document.

use std::collections::BTreeMap;
use std::fmt::Write;

#[derive(PartialEq)]
enum Json {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    Text(String),
    List(Vec<Json>),
    Object(BTreeMap<String, Json>),
}

struct Reader<'a> {
    text: &'a str,
    at: usize,
}

impl Reader<'_> {
    fn fail<T>(&self, message: &str) -> Result<T, String> {
        Err(format!("{message} at {}", self.at))
    }

    fn peek(&mut self) -> Result<u8, String> {
        let bytes = self.text.as_bytes();
        while self.at < bytes.len() && matches!(bytes[self.at], b' ' | b'\n' | b'\r' | b'\t') {
            self.at += 1;
        }
        if self.at == bytes.len() { self.fail("unexpected end") } else { Ok(bytes[self.at]) }
    }

    fn expect(&mut self, char: u8) -> Result<(), String> {
        if self.peek()? != char {
            return self.fail(&format!("expected {}", char as char));
        }
        self.at += 1;
        Ok(())
    }

    fn document(&mut self) -> Result<Json, String> {
        let value = self.value()?;
        if !self.text[self.at..].trim().is_empty() {
            return self.fail("unexpected text");
        }
        Ok(value)
    }

    fn value(&mut self) -> Result<Json, String> {
        match self.peek()? {
            b'{' => self.object(),
            b'[' => self.array(),
            b'"' => Ok(Json::Text(self.string()?)),
            b'n' => self.word("null", Json::Null),
            b't' => self.word("true", Json::Bool(true)),
            b'f' => self.word("false", Json::Bool(false)),
            _ => self.number(),
        }
    }

    fn word(&mut self, word: &str, value: Json) -> Result<Json, String> {
        if !self.text[self.at..].starts_with(word) {
            return self.fail("unknown word");
        }
        self.at += word.len();
        Ok(value)
    }

    fn number(&mut self) -> Result<Json, String> {
        let bytes = self.text.as_bytes();
        let start = self.at;
        while self.at < bytes.len() && matches!(bytes[self.at], b'+' | b'-' | b'.' | b'0'..=b'9' | b'e' | b'E') {
            self.at += 1;
        }
        let digits = &self.text[start..self.at];
        if digits.is_empty() {
            return self.fail("expected a value");
        }
        let value = if digits.contains(['.', 'e', 'E']) {
            digits.parse().ok().map(Json::Float)
        } else {
            digits.parse().ok().map(Json::Int)
        };
        value.ok_or_else(|| format!("invalid number: {digits}"))
    }

    fn string(&mut self) -> Result<String, String> {
        self.expect(b'"')?;
        let mut result = String::new();
        let mut start = self.at;
        while self.at < self.text.len() {
            let char = self.text.as_bytes()[self.at];
            self.at += 1;
            if char == b'"' {
                result.push_str(&self.text[start..self.at - 1]);
                return Ok(result);
            }
            if char == b'\\' {
                result.push_str(&self.text[start..self.at - 1]);
                result.push(self.escape()?);
                start = self.at;
            }
        }
        self.fail("unexpected end")
    }

    fn escape(&mut self) -> Result<char, String> {
        let char = match self.text.as_bytes().get(self.at) {
            Some(b'b') => '\x08',
            Some(b'f') => '\x0c',
            Some(b'n') => '\n',
            Some(b'r') => '\r',
            Some(b't') => '\t',
            Some(&char @ (b'"' | b'\\' | b'/')) => char as char,
            Some(b'u') => {
                let code = self.text.get(self.at + 1..self.at + 5).and_then(|hex| u32::from_str_radix(hex, 16).ok());
                self.at += 5;
                return code.and_then(char::from_u32).ok_or_else(|| "invalid character code".to_string());
            }
            _ => return self.fail("unknown escape"),
        };
        self.at += 1;
        Ok(char)
    }

    fn array(&mut self) -> Result<Json, String> {
        self.expect(b'[')?;
        let mut items = vec![];
        while self.peek()? != b']' {
            if !items.is_empty() {
                self.expect(b',')?;
            }
            items.push(self.value()?);
        }
        self.at += 1;
        Ok(Json::List(items))
    }

    fn object(&mut self) -> Result<Json, String> {
        self.expect(b'{')?;
        let mut members = BTreeMap::new();
        while self.peek()? != b'}' {
            if !members.is_empty() {
                self.expect(b',')?;
            }
            let key = self.string()?;
            self.expect(b':')?;
            members.insert(key, self.value()?);
        }
        self.at += 1;
        Ok(Json::Object(members))
    }
}

fn quote(text: &str, out: &mut String) {
    out.push('"');
    for char in text.chars() {
        match char {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            _ => out.push(char),
        }
    }
    out.push('"');
}

fn write(value: &Json, out: &mut String) {
    match value {
        Json::Null => out.push_str("null"),
        Json::Bool(value) => out.push_str(if *value { "true" } else { "false" }),
        Json::Int(value) => write!(out, "{value}").unwrap(),
        Json::Float(value) => write!(out, "{value:?}").unwrap(),
        Json::Text(value) => quote(value, out),
        Json::List(items) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write(item, out);
            }
            out.push(']');
        }
        Json::Object(members) => {
            out.push('{');
            for (i, (key, item)) in members.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                quote(key, out);
                out.push(':');
                write(item, out);
            }
            out.push('}');
        }
    }
}

fn to_text(value: &Json) -> String {
    let mut out = String::new();
    write(value, &mut out);
    out
}

struct Random(i64);

impl Random {
    fn below(&mut self, limit: i64) -> i64 {
        self.0 = (self.0 * 1_103_515_245 + 12_345) % (1 << 31);
        (self.0 >> 8) % limit
    }

    fn pick(&mut self, from: &[&'static str]) -> &'static str {
        from[self.below(from.len() as i64) as usize]
    }
}

const NAMES: [&str; 8] = ["Ada", "Bjørn", "Chloé", "Dmitri", "Eun-ji", "Farid", "Grace", "Hiro"];
const NOTES: [&str; 6] =
    ["", "said \"hello\"", "first line\nsecond line", "path C:\\data\\new", "tab\tseparated", "plain words"];
const TAGS: [&str; 5] = ["admin", "beta", "customer", "daily", "editor"];

fn object<const N: usize>(members: [(&str, Json); N]) -> Json {
    Json::Object(members.into_iter().map(|(key, value)| (key.to_string(), value)).collect())
}

fn person(number: i64, random: &mut Random) -> Json {
    let city = Json::Text(format!("Town {}", random.below(50)));
    let street = object([("city", city), ("number", Json::Int(random.below(200) + 1))]);
    object([
        ("active", Json::Bool(random.below(3) > 0)),
        ("address", if random.below(4) > 0 { street } else { Json::Null }),
        ("balance", Json::Float(random.below(1_000_000) as f64 / 100.0 - 2500.0)),
        ("id", Json::Int(number)),
        ("name", Json::Text(format!("{} {}", random.pick(&NAMES), random.below(10_000)))),
        ("note", Json::Text(random.pick(&NOTES).to_string())),
        ("scores", Json::List((0..random.below(8)).map(|_| Json::Int(random.below(100))).collect())),
        ("tags", {
            let tags = TAGS.iter().filter(|_| random.below(3) == 0);
            Json::List(tags.map(|tag| Json::Text(tag.to_string())).collect())
        }),
    ])
}

fn depth(value: &Json) -> i64 {
    match value {
        Json::Object(members) => 1 + members.values().map(depth).max().unwrap_or(0),
        Json::List(items) => 1 + items.iter().map(depth).max().unwrap_or(0),
        _ => 0,
    }
}

/// The sum of all numbers that are stored under a key, at any depth.
fn total(value: &Json, key: &str) -> f64 {
    match value {
        Json::List(items) => items.iter().map(|item| total(item, key)).sum(),
        Json::Object(members) => {
            let here = match members.get(key) {
                Some(Json::Int(value)) => *value as f64,
                Some(Json::Float(value)) => *value,
                _ => 0.0,
            };
            here + members.values().map(|item| total(item, key)).sum::<f64>()
        }
        _ => 0.0,
    }
}

fn main() -> Result<(), String> {
    let mut random = Random(2024);
    let people = (0..8000).map(|i| person(i, &mut random)).collect();
    let document = object([("count", Json::Int(8000)), ("people", Json::List(people))]);
    let text = to_text(&document);
    println!("{} {}", text.chars().count(), text.chars().take(160).collect::<String>());
    for _ in 0..10 {
        let copy = Reader { text: &text, at: 0 }.document()?;
        let same = copy == document && to_text(&copy) == text;
        println!("{} {} {:.2}", if same { "same" } else { "different" }, depth(&copy), total(&copy, "balance"));
    }
    for sample in [r#"["caf\u00e9", 1.50, true]"#, r#"{"a": 1"#, r#"["open"#, "[1, 2, oops]", r#"["\x"]"#, "[1] 2"] {
        match (Reader { text: sample, at: 0 }).document() {
            Ok(value) => println!("{}", to_text(&value)),
            Err(message) => println!("{message}"),
        }
    }
    Ok(())
}
