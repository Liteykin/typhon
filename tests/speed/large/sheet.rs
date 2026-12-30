//! A spreadsheet: formulas over cells and ranges, where a change computes only the cells that depend on it.

use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Place {
    column: i64,
    row: i64,
}

#[derive(Clone, Copy)]
struct Area {
    first: Place,
    last: Place,
}

impl Area {
    fn places(self) -> impl Iterator<Item = Place> {
        let rows = self.first.row..=self.last.row;
        (self.first.column..=self.last.column)
            .flat_map(move |column| rows.clone().map(move |row| Place { column, row }))
    }
}

enum Formula {
    Number(f64),
    Reference(Place),
    Area(Area),
    Binary(u8, Box<Formula>, Box<Formula>),
    Function(String, Vec<Formula>),
}

/// A number, or what a cell shows instead of one.
type Outcome<T> = Result<T, &'static str>;

fn level(operator: u8) -> i64 {
    match operator {
        b'<' | b'>' => 1,
        b'+' | b'-' => 2,
        b'*' | b'/' => 3,
        _ => 0,
    }
}

struct Parser {
    text: String,
    at: usize,
}

impl Parser {
    fn new(text: &str) -> Parser {
        Parser { text: text.replace(' ', "") + "\n", at: 0 }
    }

    fn peek(&self) -> u8 {
        self.text.as_bytes()[self.at]
    }

    fn parse(&mut self) -> Outcome<Formula> {
        let formula = self.binary(1)?;
        if self.peek() == b'\n' { Ok(formula) } else { Err("#SYNTAX") }
    }

    fn accept(&mut self, char: u8) -> bool {
        let found = self.peek() == char;
        self.at += found as usize;
        found
    }

    fn word(&mut self) -> &str {
        let start = self.at;
        while self.peek().is_ascii_alphanumeric() || self.peek() == b'.' {
            self.at += 1;
        }
        &self.text[start..self.at]
    }

    fn binary(&mut self, lowest: i64) -> Outcome<Formula> {
        let mut left = self.operand()?;
        while level(self.peek()) >= lowest {
            let operator = self.peek();
            self.at += 1;
            left = Formula::Binary(operator, Box::new(left), Box::new(self.binary(level(operator) + 1)?));
        }
        Ok(left)
    }

    fn operand(&mut self) -> Outcome<Formula> {
        if self.accept(b'(') {
            let inner = self.binary(1)?;
            return if self.accept(b')') { Ok(inner) } else { Err("#SYNTAX") };
        }
        let word = self.word().to_string();
        if word.starts_with(|char: char| char.is_ascii_digit()) {
            return word.parse().map(Formula::Number).map_err(|_| "#SYNTAX");
        }
        if self.accept(b'(') {
            let mut arguments = vec![self.binary(1)?];
            while self.accept(b',') {
                arguments.push(self.binary(1)?);
            }
            return if self.accept(b')') { Ok(Formula::Function(word, arguments)) } else { Err("#SYNTAX") };
        }
        let first = locate(&word)?;
        if self.accept(b':') {
            return Ok(Formula::Area(Area { first, last: locate(self.word())? }));
        }
        Ok(Formula::Reference(first))
    }
}

fn locate(name: &str) -> Outcome<Place> {
    match name.as_bytes() {
        [column @ b'A'..=b'Z', ..] => {
            let row: i64 = name[1..].parse().map_err(|_| "#SYNTAX")?;
            Ok(Place { column: (column - b'A') as i64, row: row - 1 })
        }
        _ => Err("#SYNTAX"),
    }
}

/// Collects all places that a formula reads.
fn sources(formula: &Formula, places: &mut Vec<Place>) {
    match formula {
        Formula::Number(_) => {}
        Formula::Reference(place) => places.push(*place),
        Formula::Area(area) => places.extend(area.places()),
        Formula::Binary(_, left, right) => {
            sources(left, places);
            sources(right, places);
        }
        Formula::Function(_, arguments) => arguments.iter().for_each(|argument| sources(argument, places)),
    }
}

fn calculate(operator: u8, left: f64, right: f64) -> Outcome<f64> {
    match operator {
        b'+' => Ok(left + right),
        b'-' => Ok(left - right),
        b'*' => Ok(left * right),
        b'<' => Ok((left < right) as i64 as f64),
        b'>' => Ok((left > right) as i64 as f64),
        _ if right == 0.0 => Err("#ZERO"),
        _ => Ok(left / right),
    }
}

fn summarize(name: &str, values: &[f64]) -> Outcome<f64> {
    match name {
        "SUM" => Ok(values.iter().sum()),
        "MIN" => Ok(values.iter().copied().fold(f64::INFINITY, f64::min)),
        "MAX" => Ok(values.iter().copied().fold(f64::NEG_INFINITY, f64::max)),
        "COUNT" => Ok(values.len() as f64),
        "AVERAGE" => Ok(values.iter().sum::<f64>() / values.len() as f64),
        _ => Err("#NAME"),
    }
}

struct Cell {
    formula: Option<Formula>,
    value: Outcome<f64>,
    readers: HashSet<Place>,
}

#[derive(Default)]
struct Sheet {
    cells: HashMap<Place, Cell>,
    computed: i64,
}

impl Sheet {
    fn cell(&mut self, place: Place) -> &mut Cell {
        self.cells.entry(place).or_insert_with(|| Cell { formula: None, value: Ok(0.0), readers: HashSet::new() })
    }

    fn write(&mut self, name: &str, text: &str) -> Outcome<()> {
        let here = locate(name)?;
        if let Some(formula) = self.cell(here).formula.take() {
            let mut places = vec![];
            sources(&formula, &mut places);
            for source in places {
                self.cell(source).readers.remove(&here);
            }
        }
        let later = self.dependents(here);
        let mut value = Ok(0.0);
        if let Some(formula) = text.strip_prefix('=') {
            match Parser::new(formula).parse().and_then(|formula| self.connect(here, formula, &later)) {
                Ok(formula) => self.cell(here).formula = Some(formula),
                Err(error) => value = Err(error),
            }
        } else {
            value = text.parse().map_err(|_| "#VALUE");
        }
        self.cell(here).value = value;
        for reader in later {
            self.compute(reader);
        }
        Ok(())
    }

    /// Tells the sources of a formula who reads them, unless one of them depends on this cell itself.
    fn connect(&mut self, here: Place, formula: Formula, later: &[Place]) -> Outcome<Formula> {
        let later: HashSet<Place> = later.iter().copied().collect();
        let mut places = vec![];
        sources(&formula, &mut places);
        if places.iter().any(|source| later.contains(source)) {
            return Err("#CYCLE");
        }
        for source in places {
            self.cell(source).readers.insert(here);
        }
        Ok(formula)
    }

    /// A cell and all that depend on it, each one after everything that it reads.
    fn dependents(&self, start: Place) -> Vec<Place> {
        fn visit(sheet: &Sheet, place: Place, seen: &mut HashSet<Place>, finished: &mut Vec<Place>) {
            seen.insert(place);
            for &reader in &sheet.cells[&place].readers {
                if !seen.contains(&reader) {
                    visit(sheet, reader, seen, finished);
                }
            }
            finished.push(place);
        }

        let mut finished = vec![];
        visit(self, start, &mut HashSet::new(), &mut finished);
        finished.reverse();
        finished
    }

    fn compute(&mut self, place: Place) {
        if let Some(formula) = &self.cells[&place].formula {
            self.computed += 1;
            let value = self.evaluate(formula);
            self.cell(place).value = value;
        }
    }

    fn evaluate(&self, formula: &Formula) -> Outcome<f64> {
        match formula {
            Formula::Number(value) => Ok(*value),
            Formula::Reference(place) => self.cells[place].value,
            Formula::Binary(operator, left, right) => calculate(*operator, self.evaluate(left)?, self.evaluate(right)?),
            Formula::Function(name, arguments) => match (name.as_str(), arguments.as_slice()) {
                ("IF", [condition, then, otherwise]) => {
                    self.evaluate(if self.evaluate(condition)? != 0.0 { then } else { otherwise })
                }
                _ => {
                    let mut values = vec![];
                    for argument in arguments {
                        self.add_values(argument, &mut values)?;
                    }
                    summarize(name, &values)
                }
            },
            Formula::Area(_) => Err("#VALUE"),
        }
    }

    fn add_values(&self, formula: &Formula, values: &mut Vec<f64>) -> Outcome<()> {
        if let Formula::Area(area) = formula {
            for place in area.places() {
                values.push(self.cells[&place].value?);
            }
        } else {
            values.push(self.evaluate(formula)?);
        }
        Ok(())
    }

    fn show(&self, name: &str) -> String {
        match locate(name).and_then(|place| self.cells[&place].value) {
            Ok(value) => format!("{value:.2}"),
            Err(error) => error.to_string(),
        }
    }
}

const ROWS: i64 = 100;

fn main() -> Outcome<()> {
    let mut sheet = Sheet::default();
    let mut state = 11_i64;
    for row in 1..=ROWS {
        sheet.write(&format!("A{row}"), &format!("{}", row * 37 % 101))?;
        sheet.write(&format!("B{row}"), &format!("{}", (row * 53 % 89) as f64 / 4.0))?;
        sheet.write(&format!("C{row}"), &format!("=A{row} * B{row}"))?;
        sheet.write(&format!("D{row}"), &format!("=SUM(C1:C{row})"))?;
        sheet.write(&format!("E{row}"), &format!("=D{row} / COUNT(C1:C{row}) + MIN(A{row}:C{row})"))?;
        let largest = format!("MAX(A{row}, B{row}, 50)");
        let formula = format!("=IF(A{row} > B{row} * 4, {largest}, E{row} - (A{row} + 1) / 2)");
        sheet.write(&format!("F{row}"), &formula)?;
        let average = format!("=AVERAGE(F{}:F{row}) + G{} / 2", (row - 9).max(1), row - 1);
        sheet.write(&format!("G{row}"), if row > 1 { &average } else { "=F1" })?;
    }
    for _ in 0..1500 {
        state = (state * 1_103_515_245 + 12_345) % (1 << 31);
        let column = if (state >> 8) % 2 == 0 { 'A' } else { 'B' };
        let name = format!("{column}{}", (state >> 9) % ROWS + 1);
        sheet.write(&name, &format!("{}", ((state >> 16) % 1000) as f64 / 8.0))?;
    }
    for row in [1, 2, 3, ROWS / 2, ROWS] {
        let line: Vec<String> =
            "ABCDEFG".chars().map(|column| format!("{:>10}", sheet.show(&format!("{column}{row}")))).collect();
        println!("{}", line.join(" "));
    }
    println!("{} cells, {} times computed", sheet.cells.len(), sheet.computed);
    for formula in ["=G9 / (A1 - A1)", "=SUM(A1:G9", "=H3 + 1", "=SQRT(A1)", "=A1:A9", "=2 * (3 + 4) - 1"] {
        sheet.write("H1", formula)?;
        sheet.write("H2", "=H1 + 1")?;
        sheet.write("H3", "=H2 * 2")?;
        println!("{formula:<17} {:>8} {:>8}", sheet.show("H1"), sheet.show("H3"));
    }
    Ok(())
}
