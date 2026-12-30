//! The folders that a program adds to `sys.path`.
//!
//! All imports are found before the program starts, so these folders have to be known then. They
//! can come from texts, `__file__`, the functions of `os.path` and `pathlib.Path`, and from
//! variables that get such a value in one place.

use std::fs;
use typhon_base::Source;

/// One `sys.path.insert(0, folder)` or `sys.path.append(folder)`.
pub struct Change {
    /// Where this starts in its file.
    pub lo: usize,
    /// Where the block with it ends, unless it is on the first level.
    pub hi: Option<usize>,
    /// Where it comes in the list, or nothing for the end.
    pub index: Option<usize>,
    pub folder: String,
}

/// A value while the program is compiled.
struct Value {
    text: String,
    is_path: bool,
}

/// Reads an expression in the text of a file.
struct Reader<'a> {
    text: &'a str,
    /// What `__file__` is there.
    file: &'a str,
    at: usize,
    /// How many `(` are open. Inside of them, an expression can go on in the next line.
    open: u32,
    /// How many variables led here.
    depth: u32,
}

/// Finds the changes of `sys.path` in a file, and tells the parser which of them are known.
pub fn changes(source: &mut Source, file: usize) -> Vec<Change> {
    let text = source.text_of(file);
    if !text.contains(".path.insert(") && !text.contains(".path.append(") {
        return vec![];
    }
    let path = source.full_path(file);
    let (mut found, mut known) = (vec![], vec![]);
    // The level of an `if folder not in sys.path:` right above the line.
    let mut above = None;
    // The quotes of a text with several lines.
    let mut open = None;
    let mut lo = 0;
    for line in text.split_inclusive('\n') {
        let start = lo;
        lo += line.len();
        let was_open = open.is_some();
        open = open_text(line, open);
        if was_open {
            continue;
        }
        let level = line.len() - line.trim_start_matches([' ', '\t']).len();
        let code = line.split('#').next().unwrap_or(line);
        if code.trim().is_empty() {
            continue;
        }
        let guard = above.take();
        if let Some(at) = code.find("not in ").and_then(|at| list_at(text, start + at + "not in ".len())) {
            above = code.trim_end().ends_with(".path:").then_some((level, at));
        }
        for part in code.split(';') {
            let at = start + (part.trim_start().as_ptr() as usize - line.as_ptr() as usize);
            let Some(list) = list_at(text, at) else { continue };
            let Some((index, folder)) = change(text, &path, list) else { continue };
            let level = guard.map_or(level, |(level, _)| level);
            let hi = (level > 0).then(|| end_of_block(text, lo, level));
            known.extend(guard.map(|(_, at)| at).into_iter().chain([list]));
            found.push(Change { lo: at, hi, index, folder });
        }
    }
    for at in known {
        source.know_folder(file, at);
    }
    found
}

/// The quotes of the text that goes on after this line.
fn open_text(line: &str, open: Option<&'static str>) -> Option<&'static str> {
    let quotes = match open {
        Some(quotes) => quotes,
        None => {
            let code = line.trim_start();
            let first = ["\"\"\"", "'''"].into_iter().filter_map(|quotes| Some((code.find(quotes)?, quotes))).min()?;
            first.1
        }
    };
    let is_same = line.matches(quotes).count() % 2 == 0;
    if is_same == open.is_some() { Some(quotes) } else { None }
}

/// Where the word `path` starts in a `sys.path` at this place, whatever `sys` is called here.
fn list_at(text: &str, at: usize) -> Option<usize> {
    let rest = &text[at..];
    let name = &rest[..rest.find(".path")?];
    let is_sys = name == "sys" || is_word(name) && text.contains(&format!("import sys as {name}"));
    is_sys.then_some(at + name.len() + 1)
}

fn is_word(text: &str) -> bool {
    !text.is_empty() && text.chars().all(|c| c == '_' || c.is_alphanumeric())
}

/// The place in the list and the folder of a change of the list whose name starts here.
fn change(text: &str, file: &str, list: usize) -> Option<(Option<usize>, String)> {
    let call = &text[list + "path".len()..];
    let is_insert = call.starts_with(".insert(");
    if !is_insert && !call.starts_with(".append(") {
        return None;
    }
    let mut reader = Reader { text, file, at: list + "path.insert(".len(), open: 1, depth: 0 };
    let index = if is_insert {
        let index = reader.number()?;
        reader.expect(',')?;
        Some(index)
    } else {
        None
    };
    let folder = reader.value().filter(|folder| !folder.is_path)?.text;
    reader.skip();
    if reader.rest().starts_with(',') {
        reader.at += 1;
    }
    reader.expect(')')?;
    Some((index, if folder.starts_with('/') { folder } else { below(&current()?, folder.trim_start_matches("./")) }))
}

/// Where the block ends that a line with this level of indentation is in.
fn end_of_block(text: &str, from: usize, level: usize) -> usize {
    let mut lo = from;
    for line in text[from..].split_inclusive('\n') {
        let code = line.trim_start_matches([' ', '\t']);
        if line.len() - code.len() < level && !code.trim().is_empty() && !code.starts_with('#') {
            return lo;
        }
        lo += line.len();
    }
    lo
}

fn current() -> Option<String> {
    Some(std::env::current_dir().ok()?.to_str()?.to_string())
}

/// `os.path.join`
fn below(folder: &str, name: &str) -> String {
    if name.starts_with('/') || folder.is_empty() {
        return name.to_string();
    }
    format!("{folder}{}{name}", if folder.ends_with('/') { "" } else { "/" })
}

/// `os.path.normpath`
fn normal(path: &str) -> String {
    let is_whole = path.starts_with('/');
    let mut parts: Vec<&str> = vec![];
    for part in path.split('/').filter(|part| !matches!(*part, "" | ".")) {
        match parts.last() {
            Some(&last) if part == ".." && last != ".." => drop(parts.pop()),
            None if part == ".." && is_whole => {}
            _ => parts.push(part),
        }
    }
    let all = format!("{}{}", if is_whole { "/" } else { "" }, parts.join("/"));
    if all.is_empty() { ".".into() } else { all }
}

/// `os.path.dirname`
fn folder_of(path: &str) -> String {
    let head = &path[..path.rfind('/').map_or(0, |at| at + 1)];
    let short = head.trim_end_matches('/');
    if short.is_empty() { head } else { short }.to_string()
}

/// `os.path.realpath`
fn real(path: &str) -> Option<String> {
    let whole = normal(&below(&current()?, path));
    match fs::canonicalize(below(&current()?, path)) {
        Ok(path) => Some(path.to_str()?.to_string()),
        Err(_) => Some(whole),
    }
}

/// `Path(text)`
fn path(text: &str) -> Value {
    let parts: Vec<&str> = text.split('/').filter(|part| !matches!(*part, "" | ".")).collect();
    let all = format!("{}{}", if text.starts_with('/') { "/" } else { "" }, parts.join("/"));
    Value { text: if all.is_empty() { ".".into() } else { all }, is_path: true }
}

/// `path.parent`
fn parent(value: &Value) -> Value {
    match folder_of(&value.text) {
        folder if folder.is_empty() => path("."),
        folder => path(&folder),
    }
}

impl<'a> Reader<'a> {
    fn rest(&self) -> &'a str {
        &self.text[self.at..]
    }

    fn skip(&mut self) {
        let is_space = |c: char| c == ' ' || c == '\t' || self.open > 0 && c.is_whitespace();
        self.at += self.rest().len() - self.rest().trim_start_matches(is_space).len();
    }

    fn eat(&mut self, wanted: char) -> bool {
        self.skip();
        let is_there = self.rest().starts_with(wanted);
        if is_there {
            self.at += wanted.len_utf8();
        }
        is_there
    }

    fn expect(&mut self, wanted: char) -> Option<()> {
        self.eat(wanted).then_some(())
    }

    fn number(&mut self) -> Option<usize> {
        self.skip();
        let rest = self.rest();
        let size = rest.len() - rest.trim_start_matches(|c: char| c.is_ascii_digit()).len();
        self.at += size;
        rest[..size].parse().ok()
    }

    /// A name, or several with a `.` between them.
    fn name(&mut self, with_dots: bool) -> &'a str {
        let rest = self.rest();
        let is_part = |c: char| c == '_' || c.is_alphanumeric() || with_dots && c == '.';
        let size = rest.len() - rest.trim_start_matches(is_part).len();
        self.at += size;
        &rest[..size]
    }

    fn value(&mut self) -> Option<Value> {
        let mut left = self.part()?;
        loop {
            if left.is_path && self.eat('/') {
                left = path(&below(&left.text, &self.part()?.text));
            } else if !left.is_path && self.eat('+') {
                let right = self.part().filter(|right| !right.is_path)?;
                left.text += &right.text;
            } else {
                return Some(left);
            }
        }
    }

    fn part(&mut self) -> Option<Value> {
        self.skip();
        let mut value = if self.rest().starts_with(['"', '\'']) {
            self.literal()?
        } else if self.eat('(') {
            self.open += 1;
            let value = self.value()?;
            self.expect(')')?;
            self.open -= 1;
            value
        } else {
            let start = self.at;
            let name = self.name(true);
            if self.rest().starts_with('(') && is_function(name) {
                let args = self.arguments()?;
                call(name.rsplit('.').next()?, &args)?
            } else {
                self.at = start;
                match self.name(false) {
                    "__file__" => Value { text: self.file.to_string(), is_path: false },
                    name => self.variable(name)?,
                }
            }
        };
        while self.rest().starts_with('.') {
            self.at += 1;
            value = self.member(&value)?;
        }
        Some(value)
    }

    /// A text without anything special in it.
    fn literal(&mut self) -> Option<Value> {
        let quote = &self.rest()[..1];
        let inner = &self.rest()[1..];
        let text = &inner[..inner.find(quote)?];
        self.at += text.len() + 2;
        // Two texts can stand side by side, and `"""` starts a long one.
        let is_plain = !text.contains(['\\', '\n']) && !self.rest().starts_with(['"', '\'']);
        is_plain.then(|| Value { text: text.to_string(), is_path: false })
    }

    fn arguments(&mut self) -> Option<Vec<Value>> {
        self.expect('(')?;
        self.open += 1;
        let mut all = vec![];
        while !self.eat(')') {
            all.push(self.value()?);
            if !self.eat(',') {
                self.expect(')')?;
                break;
            }
        }
        self.open -= 1;
        Some(all)
    }

    /// What comes after the `.` of a path.
    fn member(&mut self, value: &Value) -> Option<Value> {
        let name = self.name(false);
        if !value.is_path {
            return None;
        }
        match name {
            "parent" => Some(parent(value)),
            "parents" => {
                self.expect('[')?;
                let index = self.number()?;
                self.expect(']')?;
                (0..index).try_fold(parent(value), |above, _| {
                    let next = parent(&above);
                    (next.text != above.text).then_some(next)
                })
            }
            _ => {
                let args = self.arguments()?;
                match (name, &args[..]) {
                    ("resolve", []) => real(&value.text).map(|text| path(&text)),
                    ("absolute", []) => Some(path(&below(&current()?, &value.text))),
                    ("as_posix", []) => Some(Value { text: value.text.clone(), is_path: false }),
                    ("joinpath", _) => Some(path(&join(&value.text, &args))),
                    _ => None,
                }
            }
        }
    }

    /// The value of a variable, if one line of the file gives it one.
    fn variable(&self, name: &str) -> Option<Value> {
        let mut found = None;
        let mut lo = 0;
        for line in self.text.split_inclusive('\n') {
            let start = lo;
            lo += line.len();
            let Some(rest) = line.trim_start().strip_prefix(name).filter(|_| !name.is_empty()) else { continue };
            let rest = rest.trim_start();
            // It can have a type.
            let value = match rest.strip_prefix(':') {
                Some(typed) => typed.split_once('=').map(|(_, value)| value),
                None => rest.strip_prefix('=').filter(|value| !value.starts_with('=')),
            };
            if let Some(value) = value
                && found.replace(start + line.len() - value.len()).is_some()
            {
                return None;
            }
        }
        let mut reader = Reader { at: found?, open: 0, depth: self.depth + 1, ..*self };
        let value = reader.value().filter(|_| self.depth < 20)?;
        reader.skip();
        reader.rest().starts_with(['\n', '\r', '#', ';']).then_some(value)
    }
}

/// Whether a name stands for a function that this knows.
fn is_function(name: &str) -> bool {
    let (before, last) = name.rsplit_once('.').unwrap_or(("", name));
    match last {
        "str" => before.is_empty(),
        "Path" => matches!(before, "" | "pathlib"),
        "dirname" | "abspath" | "realpath" | "normpath" | "join" => {
            before.is_empty() || before == "path" || before.ends_with(".path")
        }
        "fspath" | "getcwd" => before.is_empty() || before.ends_with("os"),
        _ => false,
    }
}

fn join(first: &str, others: &[Value]) -> String {
    others.iter().fold(first.to_string(), |folder, name| below(&folder, &name.text))
}

/// What a function from [`is_function`] returns.
fn call(name: &str, args: &[Value]) -> Option<Value> {
    let text = match (name, args) {
        ("Path", _) => return Some(path(&join("", args))),
        ("getcwd", []) => current()?,
        ("join", [first, others @ ..]) => join(&first.text, others),
        ("str" | "fspath", [one]) => one.text.clone(),
        ("dirname", [one]) => folder_of(&one.text),
        ("normpath", [one]) => normal(&one.text),
        ("abspath", [one]) => normal(&below(&current()?, &one.text)),
        ("realpath", [one]) => real(&one.text)?,
        _ => return None,
    };
    Some(Value { text, is_path: false })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(line: &str) -> Option<String> {
        let text = format!("HERE = os.path.dirname(os.path.abspath(__file__))\nTWICE = 1\nTWICE = 2\n{line}\n");
        let list = text.rfind("path.").filter(|_| line.starts_with("sys"));
        let list = line.find("sys.path.").and(list).map(|_| text.find("sys.path.").expect("it is there") + 4);
        change(&text, "/some/deep/file.py", list?).map(|(_, folder)| folder)
    }

    #[test]
    fn folders_are_known() {
        for (line, wanted) in [
            ("sys.path.insert(0, '/a/b')", "/a/b"),
            ("sys.path.insert(0, HERE)", "/some/deep"),
            ("sys.path.append(os.path.dirname(HERE))", "/some"),
            ("sys.path.insert(1, os.path.join(HERE, '..', \"lib\"))", "/some/deep/../lib"),
            ("sys.path.insert(0, os.path.abspath(os.path.join(HERE, '..', \"lib\")))", "/some/lib"),
            ("sys.path.insert(0, str(pathlib.Path(__file__).parent / 'x'))", "/some/deep/x"),
            ("sys.path.insert(0, str(Path(__file__).parents[1]))", "/some"),
            ("sys.path.insert(0, str(Path('/a//b/./c').joinpath('d', 'e').parent),)", "/a/b/c/d"),
            ("sys.path.insert(0, HERE + '/lib')", "/some/deep/lib"),
        ] {
            assert_eq!(folder(line).as_deref(), Some(wanted), "{line}");
        }
    }

    #[test]
    fn others_are_not() {
        for line in [
            "sys.path.insert(0, folder)",
            "sys.path.insert(0, TWICE)",
            "sys.path.insert(0, input())",
            "sys.path.insert(-1, '/a')",
            "sys.path.insert(0, Path('/a'))",
            "sys.path.insert(0, HERE if TWICE else '/a')",
            "sys.path.insert(0, f'/a')",
            "sys.path.insert(0, 'a\\n')",
            "sys.path.insert(0, str(Path('/a').parents[3]))",
            "sys.path.extend(['/a'])",
        ] {
            assert_eq!(folder(line), None, "{line}");
        }
    }
}
