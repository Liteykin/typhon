//! Sockets, and the names of computers and services.

use super::processes::set_flags;
use super::{Path, text_at};
use crate::late::late;
use alloc::{string::String, vec, vec::Vec};
use core::ffi::{CStr, c_char, c_int, c_uint};
use core::ptr::{self, NonNull};

/// The most bytes that an address has.
const LARGEST: usize = 128;

/// Someone who has gone is a failure of the call, and not a signal that ends the program.
#[cfg(target_os = "macos")]
const QUIET: c_int = 0;
#[cfg(target_os = "linux")]
const QUIET: c_int = 0x4000;

/// The address of the other side, or of the socket itself, in the format of the system.
pub struct Address {
    all: [u8; LARGEST],
    size: c_uint,
}

impl Address {
    pub fn new() -> Address {
        Address { all: [0; LARGEST], size: LARGEST as c_uint }
    }

    pub fn bytes(&self) -> &[u8] {
        &self.all[..(self.size as usize).min(LARGEST)]
    }

    /// Gets ready for another address. Returns where its bytes and its size go.
    fn room(&mut self) -> (*mut u8, *mut c_uint) {
        self.size = LARGEST as c_uint;
        (self.all.as_mut_ptr(), &raw mut self.size)
    }
}

/// What a lookup finds: one of several ways to get to a computer. The two texts have different
/// places in different systems.
#[repr(C)]
struct Found {
    flags: c_int,
    family: c_int,
    kind: c_int,
    protocol: c_int,
    size: c_uint,
    #[cfg(target_os = "macos")]
    name: *const c_char,
    address: *const u8,
    #[cfg(target_os = "linux")]
    name: *const c_char,
    next: *const Found,
}

/// A service with a name, such as `http`.
#[repr(C)]
struct Service {
    name: *const c_char,
    others: *const *const c_char,
    port: c_int,
    protocol: *const c_char,
}

late! {
    pub safe fn listen(file: c_int, waiting: c_int) -> c_int;
    pub safe fn shutdown(file: c_int, how: c_int) -> c_int;
    safe fn socket(family: c_int, kind: c_int, protocol: c_int) -> c_int;
    safe fn socketpair(family: c_int, kind: c_int, protocol: c_int, files: &mut [c_int; 2]) -> c_int;
    safe fn gai_strerror(number: c_int) -> *const c_char;
}

late! {
    fn bind(file: c_int, address: *const u8, size: c_uint) -> c_int;
    fn connect(file: c_int, address: *const u8, size: c_uint) -> c_int;
    fn accept(file: c_int, address: *mut u8, size: *mut c_uint) -> c_int;
    fn getsockname(file: c_int, address: *mut u8, size: *mut c_uint) -> c_int;
    fn getpeername(file: c_int, address: *mut u8, size: *mut c_uint) -> c_int;
    fn getsockopt(file: c_int, level: c_int, option: c_int, value: *mut u8, size: *mut c_uint) -> c_int;
    fn setsockopt(file: c_int, level: c_int, option: c_int, value: *const u8, size: c_uint) -> c_int;
    fn sendto(file: c_int, data: *const u8, size: usize, flags: c_int, to: *const u8, length: c_uint) -> isize;
    fn recvfrom(file: c_int, data: *mut u8, size: usize, flags: c_int, from: *mut u8, length: *mut c_uint) -> isize;
    fn getaddrinfo(
        host: *const c_char,
        service: *const c_char,
        wanted: &Found,
        found: &mut Option<NonNull<Found>>,
    ) -> c_int;
    fn freeaddrinfo(found: NonNull<Found>);
    fn getnameinfo(
        address: *const u8,
        size: c_uint,
        host: *mut u8,
        host_size: c_uint,
        service: *mut u8,
        service_size: c_uint,
        flags: c_int,
    ) -> c_int;
    fn gethostname(name: *mut u8, size: usize) -> c_int;
    fn getservbyname(name: Path, protocol: *const c_char) -> *const Service;
    fn getservbyport(port: c_int, protocol: *const c_char) -> *const Service;
    fn inet_pton(family: c_int, text: Path, to: *mut u8) -> c_int;
    fn inet_ntop(family: c_int, address: *const u8, to: *mut u8, size: c_uint) -> *const c_char;
    fn inet_aton(text: Path, to: *mut u8) -> c_int;
}

/// Makes sure that programs that this one starts don't get a new socket.
fn own(file: c_int) -> c_int {
    if file >= 0 {
        set_flags(file, 1);
        #[cfg(target_os = "macos")]
        set_option(file, 0xFFFF, 0x1022, &1i32.to_ne_bytes());
    }
    file
}

pub fn new(family: c_int, kind: c_int, protocol: c_int) -> c_int {
    own(socket(family, kind, protocol))
}

/// Two sockets that are connected.
pub fn new_pair(family: c_int, kind: c_int, protocol: c_int) -> Option<[c_int; 2]> {
    let mut files = [0; 2];
    (socketpair(family, kind, protocol, &mut files) == 0).then(|| files.map(own))
}

pub fn bind_to(file: c_int, address: &[u8]) -> c_int {
    // SAFETY: the pointer and the size describe the address.
    unsafe { bind(file, address.as_ptr(), address.len() as c_uint) }
}

pub fn connect_to(file: c_int, address: &[u8]) -> c_int {
    // SAFETY: the pointer and the size describe the address.
    unsafe { connect(file, address.as_ptr(), address.len() as c_uint) }
}

pub fn accept_from(file: c_int, from: &mut Address) -> c_int {
    let (address, size) = from.room();
    // SAFETY: there is room for every address.
    own(unsafe { accept(file, address, size) })
}

pub fn own_address(file: c_int) -> Option<Address> {
    let mut found = Address::new();
    let (address, size) = found.room();
    // SAFETY: there is room for every address.
    (unsafe { getsockname(file, address, size) } >= 0).then_some(found)
}

pub fn other_address(file: c_int) -> Option<Address> {
    let mut found = Address::new();
    let (address, size) = found.room();
    // SAFETY: there is room for every address.
    (unsafe { getpeername(file, address, size) } >= 0).then_some(found)
}

/// The value of an option, which has at most `size` bytes.
pub fn option(file: c_int, level: c_int, option: c_int, size: usize) -> Option<Vec<u8>> {
    let (mut found, mut length) = (vec![0; size], size as c_uint);
    // SAFETY: the pointer and the size describe `found`.
    let result = unsafe { getsockopt(file, level, option, found.as_mut_ptr(), &raw mut length) };
    found.truncate(length as usize);
    (result >= 0).then_some(found)
}

pub fn set_option(file: c_int, level: c_int, option: c_int, value: &[u8]) -> c_int {
    // SAFETY: the pointer and the size describe the value.
    unsafe { setsockopt(file, level, option, value.as_ptr(), value.len() as c_uint) }
}

/// Sends some bytes to an address, or to the other side if the address is empty.
pub fn send_to(file: c_int, data: &[u8], flags: c_int, to: &[u8]) -> isize {
    let address = if to.is_empty() { ptr::null() } else { to.as_ptr() };
    // SAFETY: the pointers and the sizes describe the bytes.
    unsafe { sendto(file, data.as_ptr(), data.len(), flags | QUIET, address, to.len() as c_uint) }
}

pub fn receive_from(file: c_int, data: &mut [u8], flags: c_int, from: &mut Address) -> isize {
    let (address, size) = from.room();
    // SAFETY: the pointers and the sizes describe the bytes, and there is room for every address.
    unsafe { recvfrom(file, data.as_mut_ptr(), data.len(), flags, address, size) }
}

/// Reads the text of an address.
pub fn read_address(family: c_int, text: &CStr) -> Option<Vec<u8>> {
    let mut found = vec![0; 16];
    // SAFETY: there is room for every address that can be written.
    let result = unsafe { inet_pton(family, text.into(), found.as_mut_ptr()) };
    found.truncate(if text.to_bytes().contains(&b':') { 16 } else { 4 });
    (result == 1).then_some(found)
}

/// The same for the older texts of four numbers.
pub fn read_old_address(text: &CStr) -> Option<Vec<u8>> {
    let mut found = vec![0; 4];
    // SAFETY: there is room for four bytes.
    (unsafe { inet_aton(text.into(), found.as_mut_ptr()) } == 1).then_some(found)
}

/// The text of an address, which has 4 or 16 bytes.
pub fn write_address(family: c_int, address: &[u8]) -> Option<String> {
    let mut bytes = [0; 16];
    let size = address.len().min(16);
    bytes[..size].copy_from_slice(&address[..size]);
    let mut text = [0u8; LARGEST];
    // SAFETY: no address needs more bytes, and there is room for every text, which ends with a zero.
    unsafe { text_at(inet_ntop(family, bytes.as_ptr(), text.as_mut_ptr(), LARGEST as c_uint)) }
}

/// One of the ways to get to a computer.
pub struct Way {
    /// The family of the address, the kind of the socket and its protocol.
    pub numbers: [c_int; 3],
    pub address: Vec<u8>,
    /// The name of the computer, if the program asked for it.
    pub name: String,
}

/// The address of a text, or a null pointer.
fn address_of(text: Option<&CStr>) -> *const c_char {
    text.map_or(ptr::null(), CStr::as_ptr)
}

/// The ways to a host and a service, or the number of a failure. `numbers` are the family, the kind,
/// the protocol and the flags.
pub fn ways(host: Option<&CStr>, service: Option<&CStr>, numbers: [c_int; 4]) -> Result<Vec<Way>, c_int> {
    let [family, kind, protocol, flags] = numbers;
    let (name, address, next) = (ptr::null(), ptr::null(), ptr::null());
    let wanted = Found { flags, family, kind, protocol, size: 0, name, address, next };
    let mut found = None;
    // SAFETY: the texts end with a zero.
    let result = unsafe { getaddrinfo(address_of(host), address_of(service), &wanted, &mut found) };
    if result != 0 {
        return Err(result);
    }
    let (mut all, mut way) = (vec![], found.map_or(ptr::null(), |found| found.as_ptr().cast_const()));
    // SAFETY: the list ends with a null pointer. Everything in it is copied before it is freed.
    unsafe {
        while let Some(one) = way.as_ref() {
            all.push(Way {
                numbers: [one.family, one.kind, one.protocol],
                address: core::slice::from_raw_parts(one.address, one.size as usize).to_vec(),
                name: text_at(one.name).unwrap_or_default(),
            });
            way = one.next;
        }
        found.into_iter().for_each(|found| freeaddrinfo(found));
    }
    Ok(all)
}

/// The names of a computer and a service at an address, or the number of a failure.
pub fn names(address: &[u8], flags: c_int) -> Result<[String; 2], c_int> {
    let (mut host, mut service) = ([0u8; 1025], [0u8; 32]);
    // SAFETY: the pointers and the sizes describe the bytes.
    let result = unsafe {
        let size = address.len() as c_uint;
        getnameinfo(address.as_ptr(), size, host.as_mut_ptr(), 1025, service.as_mut_ptr(), 32, flags)
    };
    let text = |all: &[u8]| CStr::from_bytes_until_nul(all).unwrap_or_default().to_string_lossy().into_owned();
    if result == 0 { Ok([text(&host), text(&service)]) } else { Err(result) }
}

/// What the number of a failed lookup means.
pub fn explain_lookup(number: c_int) -> String {
    // SAFETY: there is a text for any number, and it stays.
    unsafe { text_at(gai_strerror(number)) }.unwrap_or_default()
}

/// The name of this computer.
pub fn own_name() -> Option<String> {
    let mut name = [0u8; 1024];
    // SAFETY: the pointer and the size describe `name`. Its last byte stays 0.
    let result = unsafe { gethostname(name.as_mut_ptr(), name.len() - 1) };
    let name = CStr::from_bytes_until_nul(&name).unwrap_or_default();
    (result == 0).then(|| name.to_string_lossy().into_owned())
}

/// The port and the name of a service.
pub fn service_with_name(name: &CStr, protocol: Option<&CStr>) -> Option<(u16, String)> {
    // SAFETY: the texts end with a zero, and the service stays until the next call.
    unsafe { service(getservbyname(name.into(), address_of(protocol))) }
}

/// The same for a port.
pub fn service_at(port: u16, protocol: Option<&CStr>) -> Option<(u16, String)> {
    // SAFETY: the text ends with a zero, and the service stays until the next call.
    unsafe { service(getservbyport(port.to_be().into(), address_of(protocol))) }
}

/// # Safety
/// It must be null, or what the system says about a service.
unsafe fn service(at: *const Service) -> Option<(u16, String)> {
    // SAFETY: the caller promises this.
    unsafe { at.as_ref().map(|found| (u16::from_be(found.port as u16), text_at(found.name).unwrap_or_default())) }
}
