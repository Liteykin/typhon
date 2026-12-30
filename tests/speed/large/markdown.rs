//! Turns a subset of Markdown into HTML: headings, lists, quotes, code, tables, emphasis and links.

use std::fmt::Write;

fn escape_char(char: char, out: &mut String) {
    match char {
        '&' => out.push_str("&amp;"),
        '<' => out.push_str("&lt;"),
        '>' => out.push_str("&gt;"),
        '"' => out.push_str("&quot;"),
        _ => out.push(char),
    }
}

fn escape(text: &str, out: &mut String) {
    for char in text.chars() {
        escape_char(char, out);
    }
}

fn find(text: &str, what: &str, from: usize) -> Option<usize> {
    text[from..].find(what).map(|at| from + at)
}

fn mark_name(mark: &str) -> Option<&'static str> {
    match mark {
        "**" => Some("strong"),
        "~~" => Some("del"),
        "*" | "_" => Some("em"),
        _ => None,
    }
}

/// Adds the HTML for the marks inside of a line. A mark without a partner stays as it is.
fn inline(text: &str, out: &mut String) {
    let mut at = 0;
    while let Some(char) = text[at..].chars().next() {
        if char == '\\'
            && let Some(next) = text[at + 1..].chars().next()
        {
            escape_char(next, out);
            at += 1 + next.len_utf8();
            continue;
        }
        if char == '`'
            && let Some(end) = find(text, "`", at + 1)
        {
            out.push_str("<code>");
            escape(&text[at + 1..end], out);
            out.push_str("</code>");
            at = end + 1;
            continue;
        }
        if char == '['
            && let Some(middle) = find(text, "](", at)
            && let Some(end) = find(text, ")", middle)
        {
            out.push_str("<a href=\"");
            escape(&text[middle + 2..end], out);
            out.push_str("\">");
            inline(&text[at + 1..middle], out);
            out.push_str("</a>");
            at = end + 1;
            continue;
        }
        if matches!(char, '*' | '_' | '~') {
            let double = text.get(at..at + 2).filter(|mark| mark_name(mark).is_some());
            let mark = double.unwrap_or(&text[at..at + 1]);
            let start = at + mark.len();
            if let Some(name) = mark_name(mark)
                && let Some(end) = find(text, mark, start).filter(|&end| end > start)
            {
                write!(out, "<{name}>").unwrap();
                inline(&text[start..end], out);
                write!(out, "</{name}>").unwrap();
                at = end + mark.len();
                continue;
            }
        }
        escape_char(char, out);
        at += char.len_utf8();
    }
}

/// The place after the lines from here on that belong together.
fn end_of(lines: &[&str], at: usize, belongs: impl Fn(&str) -> bool) -> usize {
    lines[at..].iter().position(|line| !belongs(line)).map_or(lines.len(), |count| at + count)
}

/// What a list item starts with, or an empty text for other lines.
fn marker(line: &str) -> &str {
    if line.starts_with("- ") {
        return "- ";
    }
    match line.split_once(". ") {
        Some((number, _)) if !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit()) => {
            &line[..number.len() + 2]
        }
        _ => "",
    }
}

fn is_text(line: &str) -> bool {
    !line.is_empty() && !line.starts_with(['#', '>', '|', '`']) && marker(line).is_empty()
}

struct Page {
    html: String,
}

impl Page {
    fn add(&mut self, name: &str, content: impl FnOnce(&mut String)) {
        write!(self.html, "<{name}>").unwrap();
        content(&mut self.html);
        writeln!(self.html, "</{name}>").unwrap();
    }

    fn render(&mut self, lines: &[&str]) {
        let mut at = 0;
        while at < lines.len() {
            let line = lines[at];
            if line.is_empty() {
                at += 1;
            } else if line == "---" {
                self.html.push_str("<hr>\n");
                at += 1;
            } else if line.starts_with('#') {
                let title = line.trim_start_matches('#');
                self.add(&format!("h{}", line.len() - title.len()), |out| inline(title.trim(), out));
                at += 1;
            } else if line.starts_with("```") {
                let end = end_of(lines, at + 1, |line| line != "```");
                self.add("pre", |out| escape(&lines[at + 1..end].join("\n"), out));
                at = end + 1;
            } else if line.starts_with('>') {
                let end = end_of(lines, at, |line| line.starts_with('>'));
                let inner: Vec<&str> = lines[at..end].iter().map(|line| line[1..].trim()).collect();
                self.html.push_str("<blockquote>\n");
                self.render(&inner);
                self.html.push_str("</blockquote>\n");
                at = end;
            } else if line.starts_with('|') {
                let end = end_of(lines, at, |line| line.starts_with('|'));
                self.table(&lines[at..end]);
                at = end;
            } else if !marker(line).is_empty() {
                at = self.items(lines, at);
            } else {
                let end = end_of(lines, at + 1, is_text);
                self.add("p", |out| inline(&lines[at..end].join(" "), out));
                at = end;
            }
        }
    }

    fn items(&mut self, lines: &[&str], mut at: usize) -> usize {
        let bullets = marker(lines[at]) == "- ";
        let name = if bullets { "ul" } else { "ol" };
        writeln!(self.html, "<{name}>").unwrap();
        while at < lines.len() {
            let start = marker(lines[at]);
            if start.is_empty() || (start == "- ") != bullets {
                break;
            }
            let end = end_of(lines, at + 1, |line| line.starts_with("  "));
            let inner: Vec<&str> = lines[at + 1..end].iter().map(|line| &line[2..]).collect();
            self.html.push_str("<li>");
            inline(&lines[at][start.len()..], &mut self.html);
            self.html.push('\n');
            self.render(&inner);
            self.html.push_str("</li>\n");
            at = end;
        }
        writeln!(self.html, "</{name}>").unwrap();
        at
    }

    fn table(&mut self, lines: &[&str]) {
        self.html.push_str("<table>\n");
        for (i, line) in lines.iter().enumerate().filter(|&(i, _)| i != 1) {
            let name = if i == 0 { "th" } else { "td" };
            self.add("tr", |out| {
                for cell in line.trim_matches('|').split('|') {
                    write!(out, "<{name}>").unwrap();
                    inline(cell.trim(), out);
                    write!(out, "</{name}>").unwrap();
                }
            });
        }
        self.html.push_str("</table>\n");
    }
}

struct Random(i64);

impl Random {
    fn below(&mut self, limit: i64) -> i64 {
        self.0 = (self.0 * 1_103_515_245 + 12_345) % (1 << 31);
        (self.0 >> 8) % limit
    }
}

const WORDS: [&str; 12] = [
    "river", "stone", "light", "paper", "garden", "window", "copper", "silver", "morning", "engine", "letter",
    "harbour",
];

fn words(random: &mut Random, count: i64) -> String {
    let mut result = vec![];
    for _ in 0..count {
        let word = WORDS[random.below(WORDS.len() as i64) as usize];
        result.push(match random.below(20) {
            0 => format!("**{word} and *{word}* **"),
            1 => format!("*{word}*"),
            2 => format!("`{word} < 3`"),
            3 => format!("[the _{word}_](https://example.com/{word}?a=1&b=2)"),
            4 => format!("~~{word}~~ \\* {word}"),
            5 => format!("\"{word}\" & more"),
            _ => word.to_string(),
        });
    }
    result.join(" ")
}

fn section(random: &mut Random, number: i64) -> Vec<String> {
    let level = random.below(3) as usize + 1;
    let mut lines = vec![format!("{} {number}. {}", "#".repeat(level), words(random, 4)), String::new()];
    lines.extend((0..random.below(5) + 1).map(|_| words(random, 12)));
    lines.extend([String::new(), format!("- {}", words(random, 5)), format!("  1. {}", words(random, 3))]);
    lines.extend([format!("  2. {}", words(random, 3)), "- last".to_string(), String::new()]);
    lines.extend([format!("> {}", words(random, 8)), format!("> - {}", words(random, 3))]);
    lines.extend(["", "```", "if a < b && c > d {", "}", "```", "| name | value |", "|---|---|"].map(String::from));
    lines.extend((0..random.below(4) + 1).map(|_| format!("| {} | {} |", words(random, 1), random.below(1000))));
    lines.push("---".to_string());
    lines
}

fn checksum(text: &str) -> i64 {
    text.bytes().fold(0, |total, byte| (total * 31 + byte as i64) % 1_000_000_007)
}

fn main() {
    let mut random = Random(99);
    for size in [1, 1000, 3000, 9000] {
        let source: Vec<String> = (1..=size).flat_map(|number| section(&mut random, number)).collect();
        let lines: Vec<&str> = source.iter().map(String::as_str).collect();
        let mut page = Page { html: String::new() };
        page.render(&lines);
        let html = page.html.trim_end();
        if size == 1 {
            println!("{html}");
        }
        let items = html.matches("<li>").count();
        println!("{size} sections, {} lines, {items} items, {} -> {}", lines.len(), html.len(), checksum(html));
    }
}
