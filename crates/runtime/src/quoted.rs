//! Quoted-printable: text that stays readable, where everything else is `=` and two digits.

use crate::Context;
use crate::bytes;
use crate::lists::List;
use crate::objects::Ref;
use alloc::vec::Vec;

/// How many letters a line has at most, with the `=` at its end.
const LONGEST: usize = 76;

/// What the program wants, as bits of a number.
const TABS: i64 = 1;
const TEXT: i64 = 2;
const HEADER: i64 = 4;

const DIGITS: &[u8; 16] = b"0123456789ABCDEF";

fn quoted(byte: u8) -> [u8; 3] {
    [b'=', DIGITS[usize::from(byte >> 4)], DIGITS[usize::from(byte & 15)]]
}

pub fn write(cx: &mut Context, data: List, wanted: i64) -> Ref {
    let data = data.bytes(cx);
    let wants = |what| wanted & what != 0;
    // Most bytes stay as they are, wherever they stand.
    let plain: [bool; 256] = core::array::from_fn(|byte| match byte as u8 {
        b' ' => wanted & (TABS | HEADER) == 0,
        b'\t' => !wants(TABS),
        b'_' => !wants(HEADER),
        byte => byte.is_ascii_graphic() && byte != b'=',
    });
    // All lines end like the first one.
    let first = data.iter().position(|&byte| byte == b'\n').filter(|&at| at > 0);
    let end: &[u8] = if first.is_some_and(|at| data[at - 1] == b'\r') { b"\r\n" } else { b"\n" };
    let (mut out, mut at, mut width) = (Vec::with_capacity(data.len() + data.len() / 32), 0, 0);
    let break_line = |out: &mut Vec<u8>| {
        out.push(b'=');
        out.extend_from_slice(end);
    };
    while at < data.len() {
        let (byte, next) = (data[at], data.get(at + 1).copied());
        if width > 0 || byte != b'.' {
            // The letter before the end of a line can stand where the `=` would.
            let most = (LONGEST - 1).saturating_sub(width).min(data.len() - 1 - at);
            let all = &data[at..at + most];
            let all = &all[..all.iter().position(|&byte| !plain[usize::from(byte)]).unwrap_or(most)];
            if !all.is_empty() {
                out.extend_from_slice(all);
                width += all.len();
                at += all.len();
                continue;
            }
        }
        let is_quoted = match byte {
            b'\t' | b' ' => wants(TABS) || next.is_none(),
            b'\n' | b'\r' => !wants(TEXT),
            b'.' if width == 0 => matches!(next, None | Some(b'\r' | b'\n' | 0)),
            b'_' => wants(HEADER),
            _ => !plain[usize::from(byte)],
        };
        at += 1;
        if is_quoted {
            if width + 3 >= LONGEST {
                break_line(&mut out);
                width = 0;
            }
            out.extend_from_slice(&quoted(byte));
            width += 3;
        } else if wants(TEXT) && (byte == b'\n' || byte == b'\r' && next == Some(b'\n')) {
            // Nobody could see a blank at the end of a line.
            if let Some(blank) = out.pop_if(|last| matches!(last, b' ' | b'\t')) {
                out.extend_from_slice(&quoted(blank));
            }
            out.extend_from_slice(end);
            width = 0;
            at += usize::from(byte == b'\r');
        } else {
            if width + 1 >= LONGEST && next.is_some_and(|next| next != b'\n') {
                break_line(&mut out);
                width = 0;
            }
            out.push(if byte == b' ' && wants(HEADER) { b'_' } else { byte });
            width += 1;
        }
    }
    bytes::new(cx, out.len(), |to| to.copy_from_slice(&out))
}

pub fn read(cx: &mut Context, data: List, is_header: i64) -> Ref {
    let mut rest = data.bytes(cx);
    let digit = |byte: Option<&u8>| char::from(*byte?).to_digit(16);
    let is_special = |byte: &u8| *byte == b'=' || *byte == b'_' && is_header != 0;
    let mut out = Vec::with_capacity(rest.len());
    while let Some(place) = rest.iter().position(is_special) {
        let (plain, special) = rest.split_at(place);
        out.extend_from_slice(plain);
        rest = &special[1..];
        match rest {
            _ if special[0] == b'_' => out.push(b' '),
            // The line goes on.
            [b'\r' | b'\n', ..] => {
                let end = rest.iter().position(|&byte| byte == b'\n').map_or(rest.len(), |end| end + 1);
                rest = &rest[end..];
            }
            [b'=', more @ ..] => {
                out.push(b'=');
                rest = more;
            }
            [] => {}
            _ => match digit(rest.first()).zip(digit(rest.get(1))) {
                Some((high, low)) => {
                    out.push((high << 4 | low) as u8);
                    rest = &rest[2..];
                }
                None => out.push(b'='),
            },
        }
    }
    out.extend_from_slice(rest);
    bytes::new(cx, out.len(), |to| to.copy_from_slice(&out))
}
