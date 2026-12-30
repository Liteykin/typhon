# Addresses of the Internet, and networks of them.
from typing import Iterable, Iterator

def RefuseLater(allowed: bool, text: str) -> None: ...

IPV4LENGTH = 32
IPV6LENGTH = 128

class AddressValueError(ValueError): pass
class NetmaskValueError(ValueError): pass

# What the registries of the Internet say about networks: the first address, and how many bits of it count.
_PRIVATE_4 = (
    (0x00000000, 8), (0x0A000000, 8), (0x7F000000, 8), (0xA9FE0000, 16), (0xAC100000, 12), (0xC0000000, 24), (0xC0000200, 24),
    (0xC0A80000, 16), (0xC6120000, 15), (0xC6336400, 24), (0xCB007100, 24), (0xF0000000, 4),
)
_PUBLIC_4 = ((0xC0000009, 32), (0xC000000A, 32))
_PRIVATE_6 = (
    (0x1, 128), (0x0, 128), (0xFFFF << 32, 96), (0x0064FF9B0001 << 80, 48), (0x0100 << 112, 64), (0x2001 << 112, 23),
    (0x20010DB8 << 96, 32), (0x2002 << 112, 16), (0x3FFF << 112, 20), (0xFC00 << 112, 7), (0xFE80 << 112, 10),
)
_PUBLIC_6 = (
    ((0x20010001 << 96) + 1, 128), ((0x20010001 << 96) + 2, 128), (0x20010003 << 96, 32), (0x200100040112 << 80, 48),
    (0x20010020 << 96, 28), (0x20010030 << 96, 28),
)
_RESERVED_6 = (
    (0x0000, 8), (0x0100, 8), (0x0200, 7), (0x0400, 6), (0x0800, 5), (0x1000, 4), (0x4000, 3), (0x6000, 3), (0x8000, 3), (0xA000, 3),
    (0xC000, 3), (0xE000, 4), (0xF000, 5), (0xF800, 6), (0xFE00, 9),
)

# Whether a network with so many bits is inside of another one.
def _is_inside(number: int, size: int, network: tuple[int, int], bits: int) -> bool:
    return size >= network[1] and number >> bits - network[1] == network[0] >> bits - network[1]

def _is_in_any(number: int, size: int, networks: tuple[tuple[int, int], ...], bits: int) -> bool:
    for network in networks:
        if _is_inside(number, size, network, bits):
            return True
    return False

def _octet(text: str) -> int:
    if not text:
        raise ValueError("Empty octet not permitted")
    if not (text.isascii() and text.isdigit()):
        raise ValueError(f"Only decimal digits permitted in {text!r}")
    if len(text) > 3:
        raise ValueError(f"At most 3 characters permitted in {text!r}")
    if text != "0" and text[0] == "0":
        raise ValueError(f"Leading zeros are not permitted in {text!r}")
    if int(text) > 255:
        raise ValueError(f"Octet {text} (> 255) not permitted")
    return int(text)

def _read_4(text: str) -> int:
    if not text:
        raise AddressValueError("Address cannot be empty")
    octets = text.split(".")
    if len(octets) != 4:
        raise AddressValueError(f"Expected 4 octets in {text!r}")
    number = 0
    for octet in octets:
        try:
            number = number * 256 + _octet(octet)
        except ValueError as error:
            raise AddressValueError(f"{error} in {text!r}") from None
    return number

def _show_4(number: int) -> str:
    return f"{number >> 24}.{number >> 16 & 255}.{number >> 8 & 255}.{number & 255}"

def _hextet(text: str) -> int:
    for digit in text:
        if digit not in "0123456789abcdefABCDEF":
            raise ValueError(f"Only hex digits permitted in {text!r}")
    if len(text) > 4:
        raise ValueError(f"At most 4 characters permitted in {text!r}")
    return int(text, 16)

def _read_6(text: str) -> int:
    if not text:
        raise AddressValueError("Address cannot be empty")
    if len(text) > 45:
        shown = text if len(text) <= 100 else text[:45] + "({} chars elided)".replace("{}", str(len(text) - 90)) + text[-45:]
        raise AddressValueError(f"At most 45 characters expected in {shown!r}")
    parts = text.split(":")
    if len(parts) < 3:
        raise AddressValueError(f"At least 3 parts expected in {text!r}")
    if "." in parts[-1]:
        try:
            last = _read_4(parts.pop())
        except AddressValueError as error:
            raise AddressValueError(f"{error} in {text!r}") from None
        parts += [f"{last >> 16:x}", f"{last & 0xFFFF:x}"]
    if len(parts) > 9:
        raise AddressValueError(f"At most 8 colons permitted in {text!r}")
    gap = -1
    for place in range(1, len(parts) - 1):
        if not parts[place]:
            if gap >= 0:
                raise AddressValueError(f"At most one '::' permitted in {text!r}")
            gap = place
    if gap < 0 and len(parts) != 8:
        raise AddressValueError(f"Exactly 8 parts expected without '::' in {text!r}")
    first, last = parts[:gap] if gap >= 0 else parts, parts[gap + 1:] if gap >= 0 else []
    if not parts[0]:
        if gap != 1:
            raise AddressValueError(f"Leading ':' only permitted as part of '::' in {text!r}")
        first = []
    if not parts[-1]:
        if gap != len(parts) - 2 or gap < 0:
            raise AddressValueError(f"Trailing ':' only permitted as part of '::' in {text!r}")
        last = []
    if gap >= 0 and len(first) + len(last) > 7:
        raise AddressValueError(f"Expected at most 7 other parts with '::' in {text!r}")
    number = 0
    try:
        for part in first:
            number = number << 16 | _hextet(part)
        number <<= 16 * (8 - len(first) - len(last)) if gap >= 0 else 0
        for part in last:
            number = number << 16 | _hextet(part)
    except ValueError as error:
        raise AddressValueError(f"{error} in {text!r}") from None
    return number

def _show_6(number: int) -> str:
    if number >> 32 == 0xFFFF:
        return "::ffff:" + _show_4(number & 0xFFFFFFFF)
    return _show_parts(number)

def _show_parts(number: int) -> str:
    parts = [f"{number >> shift & 0xFFFF:x}" for shift in range(112, -1, -16)]
    # The first of the longest rows of zeros gets short.
    start, size = 0, 0
    at = 0
    while at < 8:
        end = at
        while end < 8 and parts[end] == "0":
            end += 1
        if end - at > size:
            start, size = at, end - at
        at = end + 1
    if size < 2:
        return ":".join(parts)
    return ":".join(parts[:start]) + "::" + ":".join(parts[start + size:])

def _show_all_6(number: int) -> str:
    return ":".join([f"{number >> shift & 0xFFFF:04x}" for shift in range(112, -1, -16)])

def _backwards(text: str, between: str) -> str:
    return ".".join(reversed(text.split(between) if between else list(text.replace(":", ""))))

def _check_number(number: int, bits: int, version: int) -> int:
    if number < 0:
        raise AddressValueError(f"{number} (< 0) is not permitted as an IPv{version} address")
    if number >> bits:
        raise AddressValueError(f"{number} (>= 2**{bits}) is not permitted as an IPv{version} address")
    return number

def _check_bytes(data: bytes, bits: int, version: int) -> int:
    if len(data) != bits // 8:
        raise AddressValueError(f"{data!r} (len {len(data)} != {bits // 8}) is not permitted as an IPv{version} address")
    return int.from_bytes(data, "big")

class _Address:
    version: int = 0
    max_prefixlen: int = 0

    def __init__(self, _ip: int) -> None:
        self._ip = _ip

    def _zone(self) -> str:
        return ""

    def _is_like(self, other: _Address) -> bool:
        return self.version == other.version and self._ip == other._ip and self._zone() == other._zone()

    def __int__(self) -> int:
        return self._ip

    def __eq__(self, other: object) -> bool:
        return isinstance(other, _Address) and self._is_like(other)

    def __hash__(self) -> int:
        return hash((self._ip, self._zone()))

    def _is_below(self, other: _Address) -> bool:
        if self.version != other.version:
            raise TypeError(f"{self} and {other} are not of the same version")
        return self._ip < other._ip

    def __lt__(self, other: _Address) -> bool:
        return self._is_below(other)

    def __le__(self, other: _Address) -> bool:
        return self._is_below(other) or self == other

    def __gt__(self, other: _Address) -> bool:
        return not self._is_below(other) and self != other

    def __ge__(self, other: _Address) -> bool:
        return not self._is_below(other)

    def __str__(self) -> str:
        return ""

    def __format__(self, spec: str) -> str:
        if not spec or spec[-1] == "s":
            return _padded(str(self), spec)
        kind = spec[-1]
        rest = spec[:-1]
        if rest not in ("", "#", "_", "#_") or kind not in "xbnX":
            raise TypeError(f"unsupported format string passed to {type(self).__name__}.__format__")
        if kind == "n":
            kind = "b" if self.version == 4 else "x"
        digits = f"{self._ip:b}" if kind == "b" else f"{self._ip:x}" if kind == "x" else f"{self._ip:X}"
        digits = digits.rjust(self.max_prefixlen // (1 if kind == "b" else 4), "0")
        if "_" in rest:
            digits = "_".join([digits[at:at + 4] for at in range(0, len(digits), 4)])
        return ("0" + kind if "#" in rest else "") + digits

def _padded(text: str, spec: str) -> str:
    spec = spec.removesuffix("s")
    fill, align = " ", "<"
    if spec[1:2] and spec[1:2] in "<>^":
        fill, align, spec = spec[0], spec[1], spec[2:]
    elif spec[:1] and spec[:1] in "<>^":
        align, spec = spec[0], spec[1:]
    width, _, size = spec.partition(".")
    RefuseLater(not width.startswith("0") and (width + size).isdecimal() == bool(width + size), "this format of an address is not supported yet")
    if size:
        text = text[:int(size)]
    missing = max(int(width or "0") - len(text), 0)
    if align == "<":
        return text + fill * missing
    if align == ">":
        return fill * missing + text
    return fill * (missing // 2) + text + fill * (missing - missing // 2)

class IPv4Address(_Address):
    version: int = 4
    max_prefixlen: int = 32

    def __init__(self, address: str | int | bytes | _Address) -> None:
        if isinstance(address, bytes):
            number = _check_bytes(address, 32, 4)
        elif isinstance(address, int):
            number = _check_number(int(address), 32, 4)
        else:
            text = str(address)
            if "/" in text:
                raise AddressValueError(f"Unexpected '/' in {text!r}")
            number = _read_4(text)
        super().__init__(number)

    def __repr__(self) -> str:
        return f"IPv4Address({str(self)!r})"

    def __str__(self) -> str:
        return _show_4(self._ip)

    def __add__(self, other: int) -> IPv4Address:
        return IPv4Address(self._ip + other)

    def __sub__(self, other: int) -> IPv4Address:
        return IPv4Address(self._ip - other)

    @property
    def exploded(self) -> str:
        return str(self)

    @property
    def compressed(self) -> str:
        return str(self)

    @property
    def packed(self) -> bytes:
        return self._ip.to_bytes(4, "big")

    @property
    def reverse_pointer(self) -> str:
        return _backwards(str(self), ".") + ".in-addr.arpa"

    @property
    def ipv6_mapped(self) -> IPv6Address:
        return IPv6Address(0xFFFF << 32 | self._ip)

    @property
    def is_multicast(self) -> bool:
        return self._ip >> 28 == 0xE

    @property
    def is_reserved(self) -> bool:
        return self._ip >> 28 == 0xF

    @property
    def is_unspecified(self) -> bool:
        return self._ip == 0

    @property
    def is_loopback(self) -> bool:
        return self._ip >> 24 == 127

    @property
    def is_link_local(self) -> bool:
        return self._ip >> 16 == 0xA9FE

    @property
    def is_private(self) -> bool:
        return _is_in_any(self._ip, 32, _PRIVATE_4, 32) and not _is_in_any(self._ip, 32, _PUBLIC_4, 32)

    @property
    def is_global(self) -> bool:
        return self._ip >> 22 != 0x64400000 >> 22 and not self.is_private

class IPv6Address(_Address):
    version: int = 6
    max_prefixlen: int = 128

    def __init__(self, address: str | int | bytes | _Address) -> None:
        self._scope: str | None = None
        if isinstance(address, bytes):
            number = _check_bytes(address, 128, 6)
        elif isinstance(address, int):
            number = _check_number(int(address), 128, 6)
        else:
            text = str(address)
            if "/" in text:
                raise AddressValueError(f"Unexpected '/' in {text!r}")
            whole, has_scope, scope = text.partition("%")
            if has_scope:
                if not scope or "%" in scope:
                    raise AddressValueError(f'Invalid IPv6 address: "{text!r}"')
                self._scope = scope
            number = _read_6(whole)
        super().__init__(number)

    @property
    def scope_id(self) -> str | None:
        return self._scope

    def _zone(self) -> str:
        return "" if self._scope is None else "%" + self._scope

    def __repr__(self) -> str:
        return f"IPv6Address({str(self)!r})"

    def __str__(self) -> str:
        return _show_6(self._ip) + self._zone()

    def __add__(self, other: int) -> IPv6Address:
        return IPv6Address(self._ip + other)

    def __sub__(self, other: int) -> IPv6Address:
        return IPv6Address(self._ip - other)

    @property
    def exploded(self) -> str:
        return self._exploded()

    def _exploded(self) -> str:
        if self._ip >> 32 == 0xFFFF:
            return "0000:0000:0000:0000:0000:ffff:" + _show_4(self._ip & 0xFFFFFFFF)
        return _show_all_6(self._ip) + self._zone()

    @property
    def compressed(self) -> str:
        return str(self)

    @property
    def packed(self) -> bytes:
        return self._ip.to_bytes(16, "big")

    @property
    def reverse_pointer(self) -> str:
        shown = _show_all_6(self._ip) if self._ip >> 32 == 0xFFFF else self.exploded
        return _backwards(shown, "") + ".ip6.arpa"

    @property
    def ipv4_mapped(self) -> IPv4Address | None:
        return IPv4Address(self._ip & 0xFFFFFFFF) if self._ip >> 32 == 0xFFFF else None

    @property
    def sixtofour(self) -> IPv4Address | None:
        return IPv4Address(self._ip >> 80 & 0xFFFFFFFF) if self._ip >> 112 == 0x2002 else None

    @property
    def teredo(self) -> tuple[IPv4Address, IPv4Address] | None:
        if self._ip >> 96 != 0x20010000:
            return None
        return IPv4Address(self._ip >> 64 & 0xFFFFFFFF), IPv4Address(~self._ip & 0xFFFFFFFF)

    @property
    def is_multicast(self) -> bool:
        mapped = self.ipv4_mapped
        return self._ip >> 120 == 0xFF if mapped is None else mapped.is_multicast

    @property
    def is_reserved(self) -> bool:
        mapped = self.ipv4_mapped
        return _is_in_any(self._ip >> 112, 16, _RESERVED_6, 16) if mapped is None else mapped.is_reserved

    @property
    def is_unspecified(self) -> bool:
        mapped = self.ipv4_mapped
        return self._ip == 0 if mapped is None else mapped.is_unspecified

    @property
    def is_loopback(self) -> bool:
        mapped = self.ipv4_mapped
        return self._ip == 1 if mapped is None else mapped.is_loopback

    @property
    def is_link_local(self) -> bool:
        mapped = self.ipv4_mapped
        return self._ip >> 118 == 0xFE80 >> 6 if mapped is None else mapped.is_link_local

    @property
    def is_site_local(self) -> bool:
        return self._ip >> 118 == 0xFEC0 >> 6

    @property
    def is_private(self) -> bool:
        mapped = self.ipv4_mapped
        if mapped is not None:
            return mapped.is_private
        return _is_in_any(self._ip, 128, _PRIVATE_6, 128) and not _is_in_any(self._ip, 128, _PUBLIC_6, 128)

    @property
    def is_global(self) -> bool:
        mapped = self.ipv4_mapped
        return not self.is_private if mapped is None else mapped.is_global

def ip_address(address: str | int | bytes | _Address) -> IPv4Address | IPv6Address:
    try:
        return IPv4Address(address)
    except AddressValueError:
        pass
    try:
        return IPv6Address(address)
    except AddressValueError:
        pass
    raise ValueError(f"{address!r} does not appear to be an IPv4 or IPv6 address")

# The part of an address with a mask before and after the `/`.
def _split(text: str) -> tuple[str, str | None]:
    parts = text.split("/")
    if len(parts) > 2:
        raise AddressValueError(f"Only one '/' permitted in {text!r}")
    return parts[0], parts[1] if len(parts) == 2 else None

def _wrong_mask(shown: str) -> NetmaskValueError:
    return NetmaskValueError(f"{shown} is not a valid netmask")

# How many bits of a mask are set, if all of them are at its start.
def _bits_of(mask: int) -> int:
    size = f"{mask:032b}".find("0")
    size = 32 if size < 0 else size
    return size if mask == (1 << 32) - (1 << 32 - size) else -1

def _prefix(mask: str | int | None, bits: int) -> int:
    if mask is None:
        return bits
    if isinstance(mask, int):
        if not 0 <= int(mask) <= bits:
            raise _wrong_mask(str(int(mask)))
        return int(mask)
    if mask.isascii() and mask.isdigit():
        if int(mask) > bits:
            raise _wrong_mask(repr(mask))
        return int(mask)
    if bits == 128:
        raise _wrong_mask(repr(mask))
    try:
        number = _read_4(mask)
    except AddressValueError:
        raise _wrong_mask(repr(mask)) from None
    found = _bits_of(number)
    if found < 0:
        found = _bits_of(number ^ 0xFFFFFFFF)
    if found < 0:
        raise _wrong_mask(repr(mask))
    return found

class _Network:
    version: int = 0
    max_prefixlen: int = 0

    def __init__(self, _first: int, _prefixlen: int) -> None:
        self._first = _first
        self._prefixlen = _prefixlen

    @property
    def prefixlen(self) -> int:
        return self._prefixlen

    @property
    def num_addresses(self) -> int:
        return 1 << self.max_prefixlen - self._prefixlen

    def _last(self) -> int:
        return self._first + self.num_addresses - 1

    def _check(self, other: _Network) -> None:
        if self.version != other.version:
            raise TypeError(f"{self} and {other} are not of the same version")

    def __str__(self) -> str:
        return ""

    def __eq__(self, other: object) -> bool:
        if not isinstance(other, _Network):
            return False
        return self.version == other.version and self._first == other._first and self._prefixlen == other._prefixlen

    def __hash__(self) -> int:
        return hash((self._first, self._prefixlen))

    def _is_below(self, other: _Network) -> bool:
        self._check(other)
        return (self._first, self._prefixlen) < (other._first, other._prefixlen)

    def __lt__(self, other: _Network) -> bool:
        return self._is_below(other)

    def __le__(self, other: _Network) -> bool:
        return self._is_below(other) or self == other

    def __gt__(self, other: _Network) -> bool:
        return not self._is_below(other) and self != other

    def __ge__(self, other: _Network) -> bool:
        return not self._is_below(other)

    def __contains__(self, other: _Address) -> bool:
        return self.version == other.version and self._first <= other._ip <= self._last()

    def overlaps(self, other: _Network) -> bool:
        return self.version == other.version and self._first <= other._last() and other._first <= self._last()

    def subnet_of(self, other: _Network) -> bool:
        self._check(other)
        return other._first <= self._first and self._last() <= other._last()

    def supernet_of(self, other: _Network) -> bool:
        self._check(other)
        return self._first <= other._first and other._last() <= self._last()

    def compare_networks(self, other: _Network) -> int:
        self._check(other)
        a, b = (self._first, self._prefixlen), (other._first, other._prefixlen)
        return (a > b) - (a < b)

    def _at(self, place: int) -> int:
        number = self._first + place if place >= 0 else self._last() + place + 1
        if not self._first <= number <= self._last():
            raise IndexError("address out of range")
        return number

    # The first and the last address for something in the network.
    def _ends(self) -> tuple[int, int]:
        size = self.max_prefixlen - self._prefixlen
        first, last = self._first, self._last()
        if size > 1:
            return first + 1, last - 1 if self.version == 4 else last
        return first, last

    def _size_of_parts(self, prefixlen_diff: int, new_prefix: int | None) -> int:
        if new_prefix is not None:
            if new_prefix < self._prefixlen:
                raise ValueError("new prefix must be longer")
            if prefixlen_diff != 1:
                raise ValueError("cannot set prefixlen_diff and new_prefix")
            prefixlen_diff = new_prefix - self._prefixlen
        if prefixlen_diff < 0:
            raise ValueError("prefix length diff must be > 0")
        size = self._prefixlen + prefixlen_diff
        if size > self.max_prefixlen:
            raise ValueError(f"prefix length diff {size} is invalid for netblock {self}")
        return size

    def _size_above(self, prefixlen_diff: int, new_prefix: int | None) -> int:
        if self._prefixlen == 0:
            return 0
        if new_prefix is not None:
            if new_prefix > self._prefixlen:
                raise ValueError("new prefix must be shorter")
            if prefixlen_diff != 1:
                raise ValueError("cannot set prefixlen_diff and new_prefix")
            prefixlen_diff = self._prefixlen - new_prefix
        if self._prefixlen < prefixlen_diff:
            raise ValueError(f"current prefixlen is {self._prefixlen}, cannot have a prefixlen_diff of {prefixlen_diff}")
        return self._prefixlen - prefixlen_diff

    # The networks that are left without another one, as their first addresses and sizes.
    def _without(self, other: _Network) -> list[tuple[int, int]]:
        self._check(other)
        if not other.subnet_of(self):
            raise ValueError(f"{other} not contained in {self}")
        found: list[tuple[int, int]] = []
        for size in range(self._prefixlen + 1, other._prefixlen + 1):
            bit = 1 << self.max_prefixlen - size
            found.append((other._first & -bit ^ bit, size))
        return found

    # Whether all of it is in one of some networks, and its ends in none of some others.
    def _is_private(self, private: tuple[tuple[int, int], ...], public: tuple[tuple[int, int], ...]) -> bool:
        bits = self.max_prefixlen
        for number in (self._first, self._last()):
            if _is_in_any(number, bits, public, bits):
                return False
        return _is_in_any(self._first, self._prefixlen, private, bits)

def _start_of(number: int, size: int, strict: bool, bits: int, text: str) -> int:
    start = number >> bits - size << bits - size
    if strict and start != number:
        raise ValueError(f"{text}/{size} has host bits set")
    return start

class IPv4Network(_Network):
    version: int = 4
    max_prefixlen: int = 32

    def __init__(self, address: str | int | bytes | _Address | tuple[str | int, str | int], strict: bool = True) -> None:
        size = 32
        if isinstance(address, tuple):
            at, mask = address
            first = IPv4Address(at)
            size = _prefix(mask, 32)
        elif isinstance(address, (int, bytes)):
            first = IPv4Address(address)
        else:
            text, end = _split(str(address))
            first = IPv4Address(text)
            size = _prefix(end, 32)
        super().__init__(_start_of(int(first), size, strict, 32, str(first)), size)

    def __repr__(self) -> str:
        return f"IPv4Network({str(self)!r})"

    def __str__(self) -> str:
        return f"{_show_4(self._first)}/{self._prefixlen}"

    @property
    def network_address(self) -> IPv4Address:
        return IPv4Address(self._first)

    @property
    def broadcast_address(self) -> IPv4Address:
        return IPv4Address(self._last())

    @property
    def netmask(self) -> IPv4Address:
        return IPv4Address((1 << 32) - self.num_addresses)

    @property
    def hostmask(self) -> IPv4Address:
        return IPv4Address(self.num_addresses - 1)

    @property
    def with_prefixlen(self) -> str:
        return str(self)

    @property
    def with_netmask(self) -> str:
        return f"{self.network_address}/{self.netmask}"

    @property
    def with_hostmask(self) -> str:
        return f"{self.network_address}/{self.hostmask}"

    @property
    def exploded(self) -> str:
        return str(self)

    @property
    def compressed(self) -> str:
        return str(self)

    @property
    def reverse_pointer(self) -> str:
        return _backwards(str(self), ".") + ".in-addr.arpa"

    def __iter__(self) -> Iterator[IPv4Address]:
        for number in range(self._first, self._last() + 1):
            yield IPv4Address(number)

    def hosts(self) -> Iterator[IPv4Address]:
        first, last = self._ends()
        for number in range(first, last + 1):
            yield IPv4Address(number)

    def __getitem__(self, place: int) -> IPv4Address:
        return IPv4Address(self._at(place))

    def subnets(self, prefixlen_diff: int = 1, new_prefix: int | None = None) -> Iterator[IPv4Network]:
        if self._prefixlen == 32:
            yield self
            return
        size = self._size_of_parts(prefixlen_diff, new_prefix)
        for first in range(self._first, self._last() + 1, 1 << 32 - size):
            yield IPv4Network((first, size))

    def supernet(self, prefixlen_diff: int = 1, new_prefix: int | None = None) -> IPv4Network:
        return IPv4Network((self._first, self._size_above(prefixlen_diff, new_prefix)), False)

    def address_exclude(self, other: IPv4Network) -> Iterator[IPv4Network]:
        for part in self._without(other):
            yield IPv4Network(part)

    @property
    def is_multicast(self) -> bool:
        return self.network_address.is_multicast and self.broadcast_address.is_multicast

    @property
    def is_reserved(self) -> bool:
        return self.network_address.is_reserved and self.broadcast_address.is_reserved

    @property
    def is_unspecified(self) -> bool:
        return self.network_address.is_unspecified and self.broadcast_address.is_unspecified

    @property
    def is_loopback(self) -> bool:
        return self.network_address.is_loopback and self.broadcast_address.is_loopback

    @property
    def is_link_local(self) -> bool:
        return self.network_address.is_link_local and self.broadcast_address.is_link_local

    @property
    def is_private(self) -> bool:
        return self._is_private(_PRIVATE_4, _PUBLIC_4)

    @property
    def is_global(self) -> bool:
        return not _is_inside(self._first, self._prefixlen, (0x64400000, 10), 32) and not self.is_private

class IPv6Network(_Network):
    version: int = 6
    max_prefixlen: int = 128

    def __init__(self, address: str | int | bytes | _Address | tuple[str | int, str | int], strict: bool = True) -> None:
        size = 128
        if isinstance(address, tuple):
            at, mask = address
            first = IPv6Address(at)
            size = _prefix(mask, 128)
        elif isinstance(address, (int, bytes)):
            first = IPv6Address(address)
        else:
            text, end = _split(str(address))
            first = IPv6Address(text)
            size = _prefix(end, 128)
        super().__init__(_start_of(int(first), size, strict, 128, str(first)), size)
        self._scope = first._zone() if self._first == int(first) else ""

    def __repr__(self) -> str:
        return f"IPv6Network({str(self)!r})"

    def __str__(self) -> str:
        return f"{_show_6(self._first)}{self._scope}/{self._prefixlen}"

    @property
    def network_address(self) -> IPv6Address:
        return IPv6Address(_show_6(self._first) + self._scope)

    @property
    def broadcast_address(self) -> IPv6Address:
        return IPv6Address(self._last())

    @property
    def netmask(self) -> IPv6Address:
        return IPv6Address((1 << 128) - self.num_addresses)

    @property
    def hostmask(self) -> IPv6Address:
        return IPv6Address(self.num_addresses - 1)

    @property
    def with_prefixlen(self) -> str:
        return str(self)

    @property
    def with_netmask(self) -> str:
        return f"{self.network_address}/{self.netmask}"

    @property
    def with_hostmask(self) -> str:
        return f"{self.network_address}/{self.hostmask}"

    @property
    def exploded(self) -> str:
        return f"{_show_all_6(self._first)}{self._scope}/{self._prefixlen}"

    @property
    def compressed(self) -> str:
        return str(self)

    @property
    def reverse_pointer(self) -> str:
        return _backwards(self.exploded, "") + ".ip6.arpa"

    def __iter__(self) -> Iterator[IPv6Address]:
        number = self._first
        while number <= self._last():
            yield IPv6Address(number)
            number += 1

    def hosts(self) -> Iterator[IPv6Address]:
        number, last = self._ends()
        while number <= last:
            yield IPv6Address(number)
            number += 1

    def __getitem__(self, place: int) -> IPv6Address:
        return IPv6Address(self._at(place))

    def subnets(self, prefixlen_diff: int = 1, new_prefix: int | None = None) -> Iterator[IPv6Network]:
        if self._prefixlen == 128:
            yield self
            return
        size = self._size_of_parts(prefixlen_diff, new_prefix)
        first = self._first
        while first <= self._last():
            yield IPv6Network((first, size))
            first += 1 << 128 - size

    def supernet(self, prefixlen_diff: int = 1, new_prefix: int | None = None) -> IPv6Network:
        return IPv6Network((self._first, self._size_above(prefixlen_diff, new_prefix)), False)

    def address_exclude(self, other: IPv6Network) -> Iterator[IPv6Network]:
        for part in self._without(other):
            yield IPv6Network(part)

    @property
    def is_multicast(self) -> bool:
        return self.network_address.is_multicast and self.broadcast_address.is_multicast

    @property
    def is_reserved(self) -> bool:
        return self.network_address.is_reserved and self.broadcast_address.is_reserved

    @property
    def is_unspecified(self) -> bool:
        return self.network_address.is_unspecified and self.broadcast_address.is_unspecified

    @property
    def is_loopback(self) -> bool:
        return self.network_address.is_loopback and self.broadcast_address.is_loopback

    @property
    def is_link_local(self) -> bool:
        return self.network_address.is_link_local and self.broadcast_address.is_link_local

    @property
    def is_site_local(self) -> bool:
        return self.network_address.is_site_local and self.broadcast_address.is_site_local

    @property
    def is_private(self) -> bool:
        return self._is_private(_PRIVATE_6, _PUBLIC_6)

    @property
    def is_global(self) -> bool:
        return not self.is_private

def ip_network(
    address: str | int | bytes | _Address | tuple[str | int, str | int], strict: bool = True
) -> IPv4Network | IPv6Network:
    try:
        return IPv4Network(address, strict)
    except (AddressValueError, NetmaskValueError):
        pass
    try:
        return IPv6Network(address, strict)
    except (AddressValueError, NetmaskValueError):
        pass
    raise ValueError(f"{address!r} does not appear to be an IPv4 or IPv6 network")

class IPv4Interface(IPv4Address):
    def __init__(self, address: str | int | bytes | _Address | tuple[str | int, str | int]) -> None:
        self.network = IPv4Network(address, False)
        if isinstance(address, tuple):
            super().__init__(address[0])
        elif isinstance(address, (int, bytes)):
            super().__init__(address)
        else:
            super().__init__(str(address).partition("/")[0])

    def __repr__(self) -> str:
        return f"IPv4Interface({str(self)!r})"

    def __str__(self) -> str:
        return f"{_show_4(self._ip)}/{self.network.prefixlen}"

    @property
    def ip(self) -> IPv4Address:
        return IPv4Address(self._ip)

    @property
    def netmask(self) -> IPv4Address:
        return self.network.netmask

    @property
    def hostmask(self) -> IPv4Address:
        return self.network.hostmask

    @property
    def with_prefixlen(self) -> str:
        return str(self)

    @property
    def with_netmask(self) -> str:
        return f"{self.ip}/{self.netmask}"

    @property
    def with_hostmask(self) -> str:
        return f"{self.ip}/{self.hostmask}"

    def _is_like(self, other: _Address) -> bool:
        return isinstance(other, IPv4Interface) and self._ip == other._ip and self.network == other.network

    def _is_below(self, other: _Address) -> bool:
        if isinstance(other, IPv4Interface):
            return self.network < other.network or self.network == other.network and self._ip < other._ip
        return super()._is_below(other) and False

class IPv6Interface(IPv6Address):
    def __init__(self, address: str | int | bytes | _Address | tuple[str | int, str | int]) -> None:
        network = IPv6Network(address, False)
        if isinstance(address, tuple):
            super().__init__(address[0])
        elif isinstance(address, (int, bytes)):
            super().__init__(address)
        else:
            super().__init__(str(address).partition("/")[0])
        self.network = network

    def __repr__(self) -> str:
        return f"IPv6Interface({str(self)!r})"

    def __str__(self) -> str:
        return f"{_show_6(self._ip)}{self._zone()}/{self.network.prefixlen}"

    @property
    def exploded(self) -> str:
        shown = self._exploded()
        return shown if self._ip >> 32 == 0xFFFF else f"{shown}/{self.network.prefixlen}"

    @property
    def ip(self) -> IPv6Address:
        return IPv6Address(self._ip)

    @property
    def netmask(self) -> IPv6Address:
        return self.network.netmask

    @property
    def hostmask(self) -> IPv6Address:
        return self.network.hostmask

    @property
    def with_prefixlen(self) -> str:
        return f"{_show_parts(self._ip)}/{self.network.prefixlen}"

    @property
    def with_netmask(self) -> str:
        return f"{_show_parts(self._ip)}/{self.netmask}"

    @property
    def with_hostmask(self) -> str:
        return f"{_show_parts(self._ip)}/{self.hostmask}"

    def _is_like(self, other: _Address) -> bool:
        if not isinstance(other, IPv6Interface):
            return False
        return self._ip == other._ip and self._zone() == other._zone() and self.network == other.network

    def _is_below(self, other: _Address) -> bool:
        if isinstance(other, IPv6Interface):
            return self.network < other.network or self.network == other.network and self._ip < other._ip
        return super()._is_below(other) and False

def ip_interface(address: str | int | bytes | _Address | tuple[str | int, str | int]) -> IPv4Interface | IPv6Interface:
    try:
        return IPv4Interface(address)
    except (AddressValueError, NetmaskValueError):
        pass
    try:
        return IPv6Interface(address)
    except (AddressValueError, NetmaskValueError):
        pass
    raise ValueError(f"{address!r} does not appear to be an IPv4 or IPv6 interface")

def v4_int_to_packed(address: int) -> bytes:
    return IPv4Address(address).packed

def v6_int_to_packed(address: int) -> bytes:
    return IPv6Address(address).packed

# The largest networks between two addresses, as their first addresses and sizes.
def _between(first: int, last: int, bits: int) -> list[tuple[int, int]]:
    found: list[tuple[int, int]] = []
    while first <= last:
        free = bits if first == 0 else (first & -first).bit_length() - 1
        size = min(free, (last - first + 1).bit_length() - 1)
        found.append((first, bits - size))
        first += 1 << size
    return found

def summarize_address_range(first: IPv4Address, last: IPv4Address) -> Iterator[IPv4Network]:
    if first > last:
        raise ValueError("last IP address must be greater than first")
    for part in _between(int(first), int(last), 32):
        yield IPv4Network(part)

def summarize_address_range(first: IPv6Address, last: IPv6Address) -> Iterator[IPv6Network]:
    if first > last:
        raise ValueError("last IP address must be greater than first")
    for part in _between(int(first), int(last), 128):
        yield IPv6Network(part)

def _joined(ranges: list[tuple[int, int]], bits: int) -> list[tuple[int, int]]:
    ranges.sort()
    found: list[tuple[int, int]] = []
    start, end = 0, -1
    for first, last in ranges:
        if first > end + 1 or end < 0:
            found += _between(start, end, bits)
            start, end = first, last
        else:
            end = max(end, last)
    return found + _between(start, end, bits)

def collapse_addresses(addresses: Iterable[IPv4Network]) -> Iterator[IPv4Network]:
    return iter([IPv4Network(part) for part in _joined([(network._first, network._last()) for network in addresses], 32)])

def collapse_addresses(addresses: Iterable[IPv6Network]) -> Iterator[IPv6Network]:
    return iter([IPv6Network(part) for part in _joined([(network._first, network._last()) for network in addresses], 128)])

def collapse_addresses(addresses: Iterable[IPv4Address]) -> Iterator[IPv4Network]:
    return iter([IPv4Network(part) for part in _joined([(int(address), int(address)) for address in addresses], 32)])

def collapse_addresses(addresses: Iterable[IPv6Address]) -> Iterator[IPv6Network]:
    return iter([IPv6Network(part) for part in _joined([(int(address), int(address)) for address in addresses], 128)])

def get_mixed_type_key(obj: _Address) -> tuple[int, _Address]:
    return obj.version, obj

def get_mixed_type_key(obj: IPv4Network) -> tuple[int, IPv4Address, IPv4Address]:
    return obj.version, obj.network_address, obj.netmask

def get_mixed_type_key(obj: IPv6Network) -> tuple[int, IPv6Address, IPv6Address]:
    return obj.version, obj.network_address, obj.netmask
