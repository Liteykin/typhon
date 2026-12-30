//! Draws diagnostics as text for a terminal.

use crate::{Diagnostic, Label, Source, Span};
use std::fmt::Write;

#[derive(Clone, Copy)]
pub struct Style {
    pub color: bool,
}

impl Style {
    pub fn paint(self, code: &str, text: &str) -> String {
        if self.color && !text.is_empty() { format!("\x1b[{code}m{text}\x1b[0m") } else { text.to_string() }
    }
    fn red(self, text: &str) -> String {
        self.paint("1;31", text)
    }
    fn blue(self, text: &str) -> String {
        self.paint("1;34", text)
    }
    fn green(self, text: &str) -> String {
        self.paint("1;32", text)
    }
    fn bold(self, text: &str) -> String {
        self.paint("1", text)
    }
}

/// Where a span falls on its first line, in columns, with tabs drawn as four spaces.
struct Place {
    line: usize,
    text: String,
    from: usize,
    to: usize,
}

fn width(text: &str) -> usize {
    text.chars().map(|c| if c == '\t' { 4 } else { 1 }).sum()
}

fn place(source: &Source, span: Span) -> Place {
    let (line, start) = source.line_at(span.lo);
    let raw = source.line_text(start);
    let lo = (span.lo as usize - start).min(raw.len());
    let hi = (span.hi as usize).saturating_sub(start).clamp(lo, raw.len());
    let from = width(&raw[..lo]);
    let to = (from + width(&raw[lo..hi])).max(from + 1);
    Place { line, text: raw.replace('\t', "    "), from, to }
}

/// The source line under a span and a row of markers.
pub fn underline(source: &Source, span: Span) -> (String, String) {
    let at = place(source, span);
    let indent = at.text.len() - at.text.trim_start().len();
    let markers = " ".repeat(at.from - indent.min(at.from)) + &"^".repeat(at.to - at.from);
    (at.text.trim().to_string(), markers)
}

pub fn render(source: &Source, diagnostic: &Diagnostic, style: Style) -> String {
    let diagnostic = &diagnostic.clone().written(source);
    let mut out = String::new();
    let main = place(source, diagnostic.main.span);
    let _ = writeln!(
        out,
        "{}{}",
        style.red(&format!("error[{}]", diagnostic.code)),
        style.bold(&format!(": {}", diagnostic.title))
    );

    let mut labels: Vec<(Place, &Label, bool)> = vec![(main, &diagnostic.main, true)];
    labels.extend(diagnostic.others.iter().map(|l| (place(source, l.span), l, false)));
    let gutter = labels.iter().map(|(p, ..)| p.line).max().unwrap_or(1).to_string().len() + 1;
    let bar = |mark: &str| style.blue(&format!("{mark:>gutter$} |"));

    // The file of the problem comes first, then others that have something to do with it.
    let file = |label: &Label| source.file_of(label.span.lo);
    let first = file(&diagnostic.main);
    labels.sort_by_key(|(p, l, _)| (file(l) != first, file(l), p.line, p.from));
    for part in labels.chunk_by(|a, b| file(a.1) == file(b.1)) {
        let is_first = file(part[0].1) == first;
        let (at, label, _) = part.iter().find(|(_, _, main)| *main || !is_first).expect("one of them is shown");
        let (arrow, path) = (if is_first { "-->" } else { ":::" }, source.path_of(label.span));
        let _ = writeln!(out, "{}{} {path}:{}:{}", " ".repeat(gutter), style.blue(arrow), at.line, at.from + 1);
        let _ = writeln!(out, "{}", bar(""));
        draw_file(&mut out, source, part, &bar, style);
        if labels.last().is_some_and(|last| file(last.1) != file(label)) {
            let _ = writeln!(out, "{}", bar(""));
        }
    }

    if !diagnostic.notes.is_empty() || diagnostic.help.is_some() {
        let _ = writeln!(out, "{}", bar(""));
    }
    for note in &diagnostic.notes {
        let _ = writeln!(out, "{}{} {}: {note}", " ".repeat(gutter), style.blue(" ="), style.bold("note"));
    }
    if let Some(help) = &diagnostic.help {
        let _ = writeln!(out, "{}: {}", style.green("help"), help.text);
        if !help.edits.is_empty() {
            let _ = writeln!(out, "{}", bar(""));
            draw_edits(&mut out, source, &help.edits, &bar, style);
        }
    }
    out
}

/// The lines of one file, with everything there is to say about them.
fn draw_file(
    out: &mut String,
    source: &Source,
    labels: &[(Place, &Label, bool)],
    bar: &dyn Fn(&str) -> String,
    style: Style,
) {
    let mut previous: Option<usize> = None;
    for group in labels.chunk_by(|a, b| a.0.line == b.0.line) {
        let line = group[0].0.line;
        match previous.map(|p| line - p) {
            Some(2) => {
                let text = source.text_of(source.file_of(group[0].1.span.lo));
                let between = text.lines().nth(line - 2).unwrap_or("").replace('\t', "    ");
                let _ = writeln!(out, "{}", format!("{} {between}", bar(&(line - 1).to_string())).trim_end());
            }
            Some(n) if n > 2 => {
                let _ = writeln!(out, "{}", style.blue("..."));
            }
            _ => {}
        }
        previous = Some(line);
        let _ = writeln!(out, "{} {}", bar(&line.to_string()), group[0].0.text);
        draw_labels(out, group, &bar(""), style);
    }
}

/// One row of markers, then each label on its own row, from right to left.
fn draw_labels(out: &mut String, group: &[(Place, &Label, bool)], bar: &str, style: Style) {
    let paint = |main: bool, text: &str| if main { style.red(text) } else { style.blue(text) };
    let mut row = String::new();
    let mut column = 0;
    for (at, _, main) in group {
        if at.from < column {
            continue;
        }
        row += &" ".repeat(at.from - column);
        row += &paint(*main, &if *main { "^" } else { "-" }.repeat(at.to - at.from));
        column = at.to;
    }
    let (_, last, main) = group.last().expect("a group has a label");
    if !last.text.is_empty() {
        let _ = write!(row, " {}", paint(*main, &last.text));
    }
    let _ = writeln!(out, "{bar} {row}");

    for shown in (0..group.len() - 1).rev() {
        if group[shown].1.text.is_empty() {
            continue;
        }
        for with_text in [false, true] {
            let mut row = String::new();
            let mut column = 0;
            for (i, (at, label, main)) in group[..=shown].iter().enumerate() {
                if at.from < column || label.text.is_empty() {
                    continue;
                }
                row += &" ".repeat(at.from - column);
                let last = with_text && i == shown;
                row += &paint(*main, if last { &label.text } else { "|" });
                column = at.from + 1;
            }
            let _ = writeln!(out, "{bar} {row}");
        }
    }
}

/// Shows the lines as they would look after the edits, with the new text marked.
fn draw_edits(out: &mut String, source: &Source, edits: &[(Span, String)], bar: &dyn Fn(&str) -> String, style: Style) {
    let mut edits: Vec<_> = edits.iter().collect();
    edits.sort_by_key(|(span, _)| span.lo);
    let line_of = |(span, _): &(Span, String)| source.line_at(span.lo).0;
    // New lines move all that come after them.
    let (mut added, mut shown) = (0, None);
    for edits in edits.chunk_by(|a, b| line_of(a) == line_of(b)) {
        let (number, start) = source.line_at(edits[0].0.lo);
        let raw = source.line_text(start);
        if shown.is_some_and(|last| last + 1 < number + added) {
            out.push_str("...\n");
        }
        if let [(span, text)] = edits
            && text.contains('\n')
        {
            // Whole new lines, shown with the one that follows them.
            let mut new = format!("{}{text}", &raw[..span.lo as usize - start]).replace('\t', "    ");
            new.truncate(new.rfind('\n').expect("there is one"));
            for line in new.lines() {
                let text = line.trim_start();
                let indent = &line[..line.len() - text.len()];
                let bar = bar(&(number + added).to_string()).replace('|', "+");
                let _ = writeln!(out, "{bar} {indent}{}", style.green(text));
                added += 1;
            }
            let _ = writeln!(out, "{} {}", bar(&(number + added).to_string()), raw.replace('\t', "    "));
            shown = Some(number + added);
            continue;
        }
        let (mut line, mut marks, mut at) = (String::new(), String::new(), 0);
        for (span, text) in edits {
            let (lo, hi) = (span.lo as usize - start, span.hi as usize - start);
            line += &raw[at..lo].replace('\t', "    ");
            marks += &" ".repeat(width(&raw[at..lo]));
            line += text;
            marks += &if lo == hi { "+" } else { "~" }.repeat(width(text));
            at = hi;
        }
        line += &raw[at..].replace('\t', "    ");
        let _ = writeln!(out, "{} {line}", bar(&(number + added).to_string()));
        let _ = writeln!(out, "{} {}", bar(""), style.green(&marks));
        shown = Some(number + added);
    }
}
