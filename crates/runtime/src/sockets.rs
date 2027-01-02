//! Connections to other programs and computers.
//!
//! The library knows what the bytes of an address mean. A call that fails returns less than 0 or no
//! bytes at all, and [`crate::calls::last_failure`] says why.

use crate::calls::{clear_failure, noted, noted_text};
use crate::lists::List;
use crate::objects::Ref;
use crate::os::signals::wait_until_signal;
use crate::os::sockets::{self, Address, Way};
use crate::text::{self, Text};
use crate::{Context, bytes};
use alloc::{ffi::CString, format, string::String, vec, vec::Vec};
use core::ffi::c_int;

/// 0 makes a socket, 1 lets others connect to it, 2 ends one direction or both, 3 makes two that
/// are connected, whose numbers are in the two halves of the result.
pub fn call(_: &mut Context, what: i64, first: i64, second: i64, third: i64) -> i64 {
    let [first, second, third] = [first, second, third].map(|number| number as c_int);
    noted(match what {
        0 => sockets::new(first, second, third).into(),
        1 => sockets::listen(first, second).into(),
        2 => sockets::shutdown(first, second).into(),
        _ => sockets::new_pair(first, second, third).map_or(-1, |[one, other]| i64::from(one) | i64::from(other) << 32),
    })
}

/// New `bytes`, or empty ones for a failure.
fn answer(cx: &mut Context, all: Option<Vec<u8>>) -> Ref {
    clear_failure();
    let all = all.unwrap_or_else(|| {
        noted(-1);
        vec![]
    });
    bytes::new(cx, all.len(), |to| to.copy_from_slice(&all))
}

/// The bytes of an address. There is one even if a socket has no address.
fn some_bytes(address: Address) -> Vec<u8> {
    if address.bytes().is_empty() { vec![0] } else { address.bytes().to_vec() }
}

/// 0 gives a socket its address, 1 connects it to one, 2 returns its own address, 3 the one of the
/// other side, and 4 waits for someone: the first four bytes are the number of the new socket.
/// Then 5 reads the text of an address of the family `file`, 6 writes one, and 7 reads one the way
/// it was done before.
pub fn address(cx: &mut Context, what: i64, file: i64, data: List) -> Ref {
    let data = data.bytes(cx);
    let file = file as c_int;
    let written = CString::new(data).unwrap_or_default();
    let found = match what {
        0 => (sockets::bind_to(file, data) >= 0).then(|| vec![0]),
        1 => (sockets::connect_to(file, data) >= 0).then(|| vec![0]),
        2 => sockets::own_address(file).map(some_bytes),
        3 => sockets::other_address(file).map(some_bytes),
        4 => {
            let mut from = Address::new();
            let new = wait_until_signal(|| sockets::accept_from(file, &mut from) as isize) as c_int;
            (new >= 0).then(|| [&new.to_le_bytes()[..], from.bytes()].concat())
        }
        5 => sockets::read_address(file, &written),
        6 => sockets::write_address(file, data).map(String::into_bytes),
        _ => sockets::read_old_address(&written),
    };
    answer(cx, found)
}

/// Sets an option to the bytes of `data`, or reads the `size` bytes of it.
pub fn option(cx: &mut Context, file: i64, level: i64, option: i64, data: List, size: i64) -> Ref {
    let data = data.bytes(cx);
    let [file, level, option] = [file, level, option].map(|number| number as c_int);
    let found = match size {
        1.. => sockets::option(file, level, option, size as usize),
        _ => (sockets::set_option(file, level, option, data) >= 0).then(|| vec![0]),
    };
    answer(cx, found)
}

/// Sends the bytes from `start` on, to an address if there is one. Returns how many went out.
pub fn send(cx: &mut Context, file: i64, data: List, start: i64, flags: i64, to: List) -> i64 {
    let (data, to) = (data.bytes(cx), to.bytes(cx));
    let data = &data[(start as usize).min(data.len())..];
    noted(wait_until_signal(|| sockets::send_to(file as c_int, data, flags as c_int, to)) as i64)
}

/// Only recvfrom needs the length and bytes of the address in front of the answer.
pub fn receive(cx: &mut Context, file: i64, size: i64, flags: i64, address: i64) -> Ref {
    let mut data = Vec::new();
    if data.try_reserve_exact(size as usize).is_err() {
        return crate::lists::no_memory(cx);
    }
    data.resize(size as usize, 0);
    let mut from = Address::new();
    clear_failure();
    let count = wait_until_signal(|| sockets::receive_from(file as c_int, &mut data, flags as c_int, &mut from));
    if noted(count as i64) < 0 {
        return bytes::new(cx, 0, |_| ());
    }
    // A truncated datagram can report more than fits in the buffer.
    data.truncate(count as usize);
    let from = from.bytes();
    let prefix = if address == 0 { 0 } else { 1 + from.len() };
    bytes::fill(cx, prefix + data.len(), |room| {
        if prefix != 0 {
            room.push(&[from.len() as u8]);
            room.push(from);
        }
        room.push(&data);
        true
    })
    .expect("the address and data fill the answer")
}

/// Looks something up. The first line of the result is the number of a failure and its text.
///
/// 0 finds the ways to a host and a service, with a line for each. 1 finds the names for an
/// address, whose bytes are the numbers in `host`. 2 is the name of this computer, 3 the port of a
/// service and 4 the service of a port. A text that starts with a zero is one that isn't there.
pub fn look_up(cx: &mut Context, what: i64, host: Text, service: Text, numbers: Text) -> Ref {
    let mut given = numbers.str().split(' ').map(|number| number.parse().unwrap_or(0));
    let mut number = || given.next().unwrap_or(0);
    let found = match what {
        0 => {
            let (host, service) = (some(host.str()), some(service.str()));
            let wanted = [number(), number(), number(), number()];
            sockets::ways(host.as_deref(), service.as_deref(), wanted).map(|ways| {
                let lines = ways.iter().map(line);
                [String::from("0")].into_iter().chain(lines).collect::<Vec<_>>().join("\n")
            })
        }
        1 => {
            let address: Vec<u8> = host.str().split(' ').filter_map(|byte| byte.parse().ok()).collect();
            sockets::names(&address, number()).map(|[host, service]| format!("0\n{host}\n{service}"))
        }
        2 => Ok(match sockets::own_name() {
            Some(name) => format!("0\n{name}"),
            None => format!("-1\n{}", noted_text(None)),
        }),
        _ => {
            let (name, kind) = (some(host.str()).unwrap_or_default(), some(service.str()));
            let found = match what {
                3 => sockets::service_with_name(&name, kind.as_deref()),
                _ => sockets::service_at(number() as u16, kind.as_deref()),
            };
            Ok(found.map_or("1\n".into(), |(port, name)| format!("0\n{port} {name}")))
        }
    };
    let found = found.unwrap_or_else(|failure| {
        noted(-1);
        format!("{failure}\n{}", sockets::explain_lookup(failure))
    });
    text::new(cx, &[&found])
}

fn some(text: &str) -> Option<CString> {
    if text.starts_with('\0') { None } else { Some(CString::new(text).unwrap_or_default()) }
}

fn line(way: &Way) -> String {
    let address: Vec<String> = way.address.iter().map(|byte| format!("{byte:02x}")).collect();
    let [family, kind, protocol] = way.numbers;
    format!("{family} {kind} {protocol} {} {}", address.concat(), way.name)
}
