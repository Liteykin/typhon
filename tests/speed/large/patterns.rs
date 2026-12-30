//! A small engine for regular expressions, which follows all ways through a pattern at the same time.

/// One character that is in one of the ranges, or one that is in none of them.
#[derive(Clone)]
struct Chars {
    ranges: Vec<(u8, u8)>,
    negated: bool,
}

impl Chars {
    fn has(&self, char: u8) -> bool {
        self.ranges.iter().any(|&(first, last)| first <= char && char <= last) != self.negated
    }
}

enum Node {
    Chars(Chars),
    Sequence(Vec<Node>),
    Either(Vec<Node>),
    Repeat { part: Box<Node>, least: usize, most: Option<usize> },
}

struct Parser<'a> {
    pattern: &'a str,
    at: usize,
}

impl Parser<'_> {
    fn fail<T>(&self, message: &str) -> Result<T, String> {
        Err(format!("{} {message}", self.pattern))
    }

    fn peek(&self) -> Option<u8> {
        self.pattern.as_bytes().get(self.at).copied()
    }

    fn take(&mut self) -> Result<u8, String> {
        let Some(char) = self.peek() else { return self.fail("ends too early") };
        self.at += 1;
        Ok(char)
    }

    fn accept(&mut self, char: u8) -> bool {
        let found = self.peek() == Some(char);
        self.at += found as usize;
        found
    }

    fn parse(&mut self) -> Result<Node, String> {
        let node = self.either()?;
        match self.peek() {
            Some(char) => self.fail(&format!("has an unexpected {} at {}", char as char, self.at)),
            None => Ok(node),
        }
    }

    fn either(&mut self) -> Result<Node, String> {
        let first = self.sequence()?;
        if self.peek() != Some(b'|') {
            return Ok(first);
        }
        let mut options = vec![first];
        while self.accept(b'|') {
            options.push(self.sequence()?);
        }
        Ok(Node::Either(options))
    }

    fn sequence(&mut self) -> Result<Node, String> {
        let mut parts = vec![];
        while !matches!(self.peek(), None | Some(b'|' | b')')) {
            parts.push(self.repeat()?);
        }
        Ok(Node::Sequence(parts))
    }

    fn repeat(&mut self) -> Result<Node, String> {
        let mut node = self.single()?;
        loop {
            let (least, most) = if self.accept(b'*') {
                (0, None)
            } else if self.accept(b'+') {
                (1, None)
            } else if self.accept(b'?') {
                (0, Some(1))
            } else if self.accept(b'{') {
                let least = self.number()?;
                let most = match self.accept(b',') {
                    true if self.peek() == Some(b'}') => None,
                    true => Some(self.number()?),
                    false => Some(least),
                };
                if !self.accept(b'}') {
                    return self.fail(&format!("needs a }} at {}", self.at));
                }
                (least, most)
            } else {
                return Ok(node);
            };
            node = Node::Repeat { part: Box::new(node), least, most };
        }
    }

    fn number(&mut self) -> Result<usize, String> {
        let start = self.at;
        self.take()?;
        while self.peek().is_some_and(|char| char.is_ascii_digit()) {
            self.at += 1;
        }
        self.pattern[start..self.at].parse().or_else(|_| self.fail("needs a number"))
    }

    fn single(&mut self) -> Result<Node, String> {
        let char = self.take()?;
        if char == b'(' {
            let inner = self.either()?;
            if !self.accept(b')') {
                return self.fail(&format!("needs a ) at {}", self.at));
            }
            return Ok(inner);
        }
        Ok(Node::Chars(match char {
            b'[' => self.brackets()?,
            b'.' => Chars { ranges: vec![(b'\n', b'\n')], negated: true },
            b'\\' => Chars { ranges: self.escaped()?, negated: false },
            _ => Chars { ranges: vec![(char, char)], negated: false },
        }))
    }

    fn escaped(&mut self) -> Result<Vec<(u8, u8)>, String> {
        Ok(match self.take()? {
            b'd' => vec![(b'0', b'9')],
            b's' => vec![(b' ', b' '), (b'\t', b'\n')],
            b'w' => vec![(b'a', b'z'), (b'A', b'Z'), (b'0', b'9'), (b'_', b'_')],
            char => vec![(char, char)],
        })
    }

    fn brackets(&mut self) -> Result<Chars, String> {
        let negated = self.accept(b'^');
        let mut ranges = vec![];
        while !self.accept(b']') {
            let char = self.take()?;
            if char == b'\\' {
                ranges.extend(self.escaped()?);
            } else {
                ranges.push((char, if self.accept(b'-') { self.take()? } else { char }));
            }
        }
        Ok(Chars { ranges, negated })
    }
}

/// Reads a character and goes on, or goes on in several ways at once without reading.
struct State {
    chars: Option<Chars>,
    following: Vec<usize>,
}

const FINAL: usize = 0;

struct Machine {
    states: Vec<State>,
    entered: Vec<i64>,
    steps: i64,
    start: usize,
}

impl Machine {
    fn new(pattern: &str) -> Result<Machine, String> {
        let node = Parser { pattern, at: 0 }.parse()?;
        let states = vec![State { chars: None, following: vec![] }];
        let mut machine = Machine { states, entered: vec![0], steps: 0, start: FINAL };
        machine.start = machine.build(&node, FINAL);
        Ok(machine)
    }

    fn add(&mut self, chars: Option<Chars>, following: Vec<usize>) -> usize {
        self.states.push(State { chars, following });
        self.entered.push(0);
        self.states.len() - 1
    }

    /// Adds the states for a part of the pattern that goes on with `after`, and returns the first of them.
    fn build(&mut self, node: &Node, mut after: usize) -> usize {
        match node {
            Node::Chars(chars) => self.add(Some(chars.clone()), vec![after]),
            Node::Sequence(parts) => parts.iter().rev().fold(after, |after, part| self.build(part, after)),
            Node::Either(options) => {
                let following = options.iter().map(|option| self.build(option, after)).collect();
                self.add(None, following)
            }
            Node::Repeat { part, least, most } => {
                let end = after;
                if let Some(most) = most {
                    for _ in *least..*most {
                        let first = self.build(part, after);
                        after = self.add(None, vec![first, end]);
                    }
                } else {
                    after = self.add(None, vec![end]);
                    let first = self.build(part, after);
                    self.states[after].following.push(first);
                }
                (0..*least).fold(after, |after, _| self.build(part, after))
            }
        }
    }

    fn enter(&mut self, number: usize, active: &mut Vec<usize>) {
        if self.entered[number] == self.steps {
            return;
        }
        self.entered[number] = self.steps;
        if self.states[number].chars.is_some() || number == FINAL {
            active.push(number);
            return;
        }
        for i in 0..self.states[number].following.len() {
            self.enter(self.states[number].following[i], active);
        }
    }

    /// The end of the longest match that starts here.
    fn match_at(&mut self, text: &[u8], start: usize) -> Option<usize> {
        let mut longest = None;
        self.steps += 1;
        let mut active = vec![];
        self.enter(self.start, &mut active);
        for at in start..=text.len() {
            self.steps += 1;
            let mut following = vec![];
            for &number in &active {
                let state = &self.states[number];
                match &state.chars {
                    None => longest = Some(at),
                    Some(chars) if at < text.len() && chars.has(text[at]) => {
                        self.enter(state.following[0], &mut following);
                    }
                    _ => {}
                }
            }
            if following.is_empty() {
                break;
            }
            active = following;
        }
        longest
    }

    /// The start and the end of all matches that don't overlap and aren't empty.
    fn find_all(&mut self, text: &[u8]) -> Vec<(usize, usize)> {
        let mut found = vec![];
        let mut at = 0;
        while at < text.len() {
            match self.match_at(text, at) {
                Some(end) if end > at => {
                    found.push((at, end));
                    at = end;
                }
                _ => at += 1,
            }
        }
        found
    }
}

const WORDS: [&str; 10] =
    ["anna", "Bo Miles", "lee.wong@example.org", "sent", "to", "\"no reply\"", "at", "Mary Ann", "abbabb", "#ff8800"];

fn generate(count: i64) -> String {
    let mut lines = vec![];
    let mut state = 5_i64;
    for i in 0..count {
        let mut words = vec![format!("{}-{:02}-{:02}", 2020 + i % 7, i % 12 + 1, i % 28 + 1)];
        for _ in 0..8 {
            state = (state * 1_103_515_245 + 12_345) % (1 << 31);
            words.push(match WORDS.get((state >> 8) as usize % 16) {
                Some(word) => word.to_string(),
                None => format!("{:?}", ((state >> 12) % 5000) as f64 / 8.0 - 100.0),
            });
        }
        lines.push(words.join(" "));
    }
    lines.join("\n")
}

fn main() -> Result<(), String> {
    let text = generate(2000);
    let patterns = [
        r"\d{4}-\d{2}-\d{2}",
        r"\w+(\.\w+)*@\w+(\.\w+)+",
        r"-?\d+(\.\d+)?",
        r"(a|b)*abb",
        r#""[^"]*""#,
        r"[A-Z][a-z]+( [A-Z][a-z]+)+",
        r"#[0-9a-f]{3,6}",
        r"(sent|to|at)(\s(sent|to|at))+",
        r"(.*Ann.*){2,}",
    ];
    for pattern in patterns {
        let mut machine = Machine::new(pattern)?;
        let found = machine.find_all(text.as_bytes());
        let total: usize = found.iter().map(|(start, end)| end - start).sum();
        let examples = found.iter().take(20).map(|&(start, end)| &text[start..end]);
        let example = examples.rev().max_by_key(|example| example.len()).unwrap_or("");
        let (states, count) = (machine.states.len(), found.len());
        println!("{pattern}: {states} states, {count} matches, {total} characters, {example:.40}");
    }
    for pattern in ["(a|b", "a{2", "[a-", "a)b"] {
        if let Err(message) = Machine::new(pattern) {
            println!("{message}");
        }
    }
    Ok(())
}
