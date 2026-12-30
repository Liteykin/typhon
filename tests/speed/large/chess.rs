//! Counts the positions that a game of chess can reach from a few boards, by playing every legal move.

use std::fmt;

const PAWN: i64 = 1;
const KNIGHT: i64 = 2;
const BISHOP: i64 = 3;
const ROOK: i64 = 4;
const QUEEN: i64 = 5;
const KING: i64 = 6;
const LETTERS: &str = ".pnbrqk";

const STRAIGHT: [i64; 4] = [-16, -1, 1, 16];
const DIAGONAL: [i64; 4] = [-17, -15, 15, 17];
const AROUND: [i64; 8] = [-16, -1, 1, 16, -17, -15, 15, 17];
const JUMPS: [i64; 8] = [-33, -31, -18, -14, 14, 18, 31, 33];

fn steps(kind: i64) -> &'static [i64] {
    match kind {
        KNIGHT => &JUMPS,
        BISHOP => &DIAGONAL,
        ROOK => &STRAIGHT,
        _ => &AROUND,
    }
}

/// Which rights to castle are lost when something moves from or to a corner or a king's square.
fn lost(square: i64) -> i64 {
    match square {
        4 => 3,
        7 => 1,
        0 => 2,
        116 => 12,
        119 => 4,
        112 => 8,
        _ => 0,
    }
}

#[derive(Clone, Copy)]
struct Move {
    start: i64,
    target: i64,
    promotion: i64,
}

struct Undo {
    captured: i64,
    rights: i64,
    passing: i64,
}

/// A board of 16 times 8 squares, where a bit of 0x88 is set for all that are outside.
///
/// White's pieces are positive and black's negative. `passing` is the square that a pawn just jumped over.
struct Position {
    squares: [i64; 128],
    side: i64,
    rights: i64,
    passing: i64,
}

fn inside(square: i64) -> bool {
    square & 0x88 == 0
}

impl Position {
    fn new(description: &str) -> Position {
        let parts: Vec<&str> = description.split(' ').collect();
        let mut squares = [0; 128];
        for (row, text) in parts[0].split('/').enumerate() {
            let mut at = 16 * (7 - row);
            for char in text.chars() {
                if let Some(empty) = char.to_digit(10) {
                    at += empty as usize;
                } else {
                    let kind = LETTERS.find(char.to_ascii_lowercase()).expect("a piece") as i64;
                    squares[at] = if char.is_ascii_uppercase() { kind } else { -kind };
                    at += 1;
                }
            }
        }
        let rights = parts[2].chars().filter_map(|right| "KQkq".find(right)).map(|bit| 1 << bit).sum();
        let passing = match parts[3].as_bytes() {
            [file, rank] => (file - b'a') as i64 + 16 * (rank - b'1') as i64,
            _ => -1,
        };
        Position { squares, side: if parts[1] == "w" { 1 } else { -1 }, rights, passing }
    }

    fn at(&self, square: i64) -> i64 {
        self.squares[square as usize]
    }

    fn set(&mut self, square: i64, piece: i64) {
        self.squares[square as usize] = piece;
    }

    /// Whether a side could capture something on a square.
    fn attacked(&self, square: i64, side: i64) -> bool {
        let is = |start: i64, kind: i64| inside(start) && self.at(start) == side * kind;
        if [15, 17].iter().any(|step| is(square - side * step, PAWN)) {
            return true;
        }
        if JUMPS.iter().any(|step| is(square + step, KNIGHT)) {
            return true;
        }
        for (kind, steps) in [(ROOK, &STRAIGHT), (BISHOP, &DIAGONAL)] {
            for step in steps {
                let mut start = square + step;
                if is(start, KING) {
                    return true;
                }
                while inside(start) && self.at(start) == 0 {
                    start += step;
                }
                if is(start, kind) || is(start, QUEEN) {
                    return true;
                }
            }
        }
        false
    }

    /// All moves of the side to play, also those that leave its king attacked.
    fn moves(&self) -> Vec<Move> {
        let mut moves = vec![];
        for (start, piece) in (0..).zip(self.squares) {
            let kind = piece * self.side;
            if kind == PAWN {
                self.add_pawn_moves(start, &mut moves);
            } else if kind > 0 {
                for step in steps(kind) {
                    let mut target = start + step;
                    while inside(target) && self.at(target) * self.side <= 0 {
                        moves.push(Move { start, target, promotion: 0 });
                        if self.at(target) != 0 || kind == KNIGHT || kind == KING {
                            break;
                        }
                        target += step;
                    }
                }
                if kind == KING {
                    self.add_castling(start, &mut moves);
                }
            }
        }
        moves
    }

    fn add_pawn_moves(&self, start: i64, moves: &mut Vec<Move>) {
        let ahead = start + 16 * self.side;
        let mut add = |target: i64| {
            if matches!(target >> 4, 0 | 7) {
                moves.extend([QUEEN, ROOK, BISHOP, KNIGHT].map(|promotion| Move { start, target, promotion }));
            } else {
                moves.push(Move { start, target, promotion: 0 });
            }
        };
        if self.at(ahead) == 0 {
            add(ahead);
            let jump = ahead + 16 * self.side;
            if start >> 4 == if self.side > 0 { 1 } else { 6 } && self.at(jump) == 0 {
                add(jump);
            }
        }
        for target in [ahead - 1, ahead + 1] {
            if inside(target) && (self.at(target) * self.side < 0 || target == self.passing) {
                add(target);
            }
        }
    }

    fn add_castling(&self, king: i64, moves: &mut Vec<Move>) {
        let (short, long) = if self.side > 0 { (1, 2) } else { (4, 8) };
        let empty = |from: i64, to: i64| (from..to).all(|square| self.at(square) == 0);
        if self.rights & short != 0 && empty(king + 1, king + 3) && self.is_safe(king, king + 1) {
            moves.push(Move { start: king, target: king + 2, promotion: 0 });
        }
        if self.rights & long != 0 && empty(king - 3, king) && self.is_safe(king, king - 1) {
            moves.push(Move { start: king, target: king - 2, promotion: 0 });
        }
    }

    fn is_safe(&self, king: i64, neighbour: i64) -> bool {
        !self.attacked(king, -self.side) && !self.attacked(neighbour, -self.side)
    }

    fn play(&mut self, Move { start, target, promotion }: Move) -> Undo {
        let undo = Undo { captured: self.at(target), rights: self.rights, passing: self.passing };
        let piece = self.at(start);
        self.set(start, 0);
        self.set(target, if promotion != 0 { promotion * self.side } else { piece });
        self.passing = -1;
        if piece.abs() == PAWN {
            if target == undo.passing {
                self.set(target - 16 * self.side, 0);
            } else if (target - start).abs() == 32 {
                self.passing = (start + target) / 2;
            }
        } else if piece.abs() == KING && (target - start).abs() == 2 {
            let corner = if target > start { start + 3 } else { start - 4 };
            self.set((start + target) / 2, self.at(corner));
            self.set(corner, 0);
        }
        self.rights &= !(lost(start) | lost(target));
        self.side = -self.side;
        undo
    }

    fn take_back(&mut self, Move { start, target, promotion }: Move, undo: Undo) {
        self.side = -self.side;
        let piece = if promotion != 0 { PAWN * self.side } else { self.at(target) };
        self.set(start, piece);
        self.set(target, undo.captured);
        self.rights = undo.rights;
        self.passing = undo.passing;
        if piece.abs() == PAWN && target == self.passing {
            self.set(target - 16 * self.side, -PAWN * self.side);
        } else if piece.abs() == KING && (target - start).abs() == 2 {
            let corner = if target > start { start + 3 } else { start - 4 };
            self.set(corner, self.at((start + target) / 2));
            self.set((start + target) / 2, 0);
        }
    }

    /// How many different games of this length can follow.
    fn count(&mut self, depth: i64) -> i64 {
        if depth == 0 {
            return 1;
        }
        let mut total = 0;
        for step in self.moves() {
            let undo = self.play(step);
            let king = self.squares.iter().position(|&piece| piece == -self.side * KING).expect("a king");
            if !self.attacked(king as i64, self.side) {
                total += self.count(depth - 1);
            }
            self.take_back(step, undo);
        }
        total
    }
}

impl fmt::Display for Position {
    fn fmt(&self, out: &mut fmt::Formatter) -> fmt::Result {
        for start in (0..128).step_by(16).rev() {
            let letter = |piece: &i64| {
                let letter = LETTERS.as_bytes()[piece.unsigned_abs() as usize] as char;
                String::from(if *piece > 0 { letter.to_ascii_uppercase() } else { letter })
            };
            let row: Vec<String> = self.squares[start..start + 8].iter().map(letter).collect();
            write!(out, "{}{}", row.join(" "), if start > 0 { "\n" } else { "" })?;
        }
        Ok(())
    }
}

fn main() {
    let games = [
        ("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq -", 4),
        ("r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq -", 3),
        ("8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - -", 5),
        ("rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ -", 3),
    ];
    for (description, depth) in games {
        let mut position = Position::new(description);
        let counts: Vec<String> = (1..=depth).map(|i| position.count(i).to_string()).collect();
        println!("{description} {}", counts.join(" "));
    }
    println!("{}", Position::new(games[1].0));
}
