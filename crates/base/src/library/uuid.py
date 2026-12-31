# Numbers with 128 bits that nobody else has.
import os
from argparse import ArgumentParser
from enum import Enum
from subprocess import DEVNULL, PIPE, run
from hashlib import md5, sha1
from time import time_ns

def SystemText(what: int, number: int) -> str: ...

type int_ = int
type bytes_ = bytes

RESERVED_NCS = "reserved for NCS compatibility"
RFC_4122 = "specified in RFC 4122"
RESERVED_MICROSOFT = "reserved for Microsoft compatibility"
RESERVED_FUTURE = "reserved for future definition"

class SafeUUID(Enum):
    safe = 0
    unsafe = -1
    unknown = None

_SIZES = (32, 16, 16, 8, 8, 48)

def _of_hex(text: str) -> int:
    digits = text.replace("urn:", "").replace("uuid:", "").strip("{}").replace("-", "")
    if len(digits) != 32:
        raise ValueError("badly formed hexadecimal UUID string")
    return int(digits, 16)

def _of_bytes(data: bytes) -> int:
    if len(data) != 16:
        raise ValueError("bytes is not a 16-char string")
    return int.from_bytes(data)

# The first three parts have their bytes the other way round.
def _turned(data: bytes) -> bytes:
    return data[3::-1] + data[5:3:-1] + data[7:5:-1] + data[8:]

def _of_turned(data: bytes) -> int:
    if len(data) != 16:
        raise ValueError("bytes_le is not a 16-char string")
    return int.from_bytes(_turned(data))

def _of_fields(fields: tuple[int, ...]) -> int:
    if len(fields) != 6:
        raise ValueError("fields is not a 6-tuple")
    whole = 0
    for place, (value, size) in enumerate(zip(fields, _SIZES), 1):
        if not 0 <= value < 1 << size:
            article = "an" if size == 8 else "a"
            raise ValueError(f"field {place} out of range (need {article} {size}-bit value)")
        whole = whole << size | value
    return whole

# The bits for the version, and those that say who made these rules.
def _marked(whole: int, version: int) -> int:
    whole &= ~(0xF000 << 64 | 0xC000 << 48)
    return whole | version << 76 | 0x8000 << 48

class UUID:
    def __init__(
        self, hex: str | None = None, bytes: bytes_ | None = None, bytes_le: bytes_ | None = None,
        fields: tuple[int_, ...] | None = None, int: int_ | None = None, version: int_ | None = None,
        *, is_safe: SafeUUID = SafeUUID.unknown,
    ) -> None:
        self.is_safe = is_safe
        given = [hex is not None, bytes is not None, bytes_le is not None, fields is not None, int is not None]
        if given.count(True) != 1:
            raise TypeError("one of the hex, bytes, bytes_le, fields, or int arguments must be given")
        whole = 0
        if hex is not None:
            whole = _of_hex(hex)
        elif bytes_le is not None:
            whole = _of_turned(bytes_le)
        elif bytes is not None:
            whole = _of_bytes(bytes)
        elif fields is not None:
            whole = _of_fields(fields)
        elif int is not None:
            whole = int
            if not 0 <= whole < 1 << 128:
                raise ValueError("int is out of range (need a 128-bit value)")
        if version is not None:
            if not 1 <= version <= 8:
                raise ValueError("illegal version number")
            whole = _marked(whole, version)
        self._whole = whole

    def __eq__(self, other: object) -> bool:
        return isinstance(other, UUID) and self._whole == other._whole

    def __lt__(self, other: "UUID") -> bool:
        return self._whole < other._whole

    def __le__(self, other: "UUID") -> bool:
        return self._whole <= other._whole

    def __gt__(self, other: "UUID") -> bool:
        return self._whole > other._whole

    def __ge__(self, other: "UUID") -> bool:
        return self._whole >= other._whole

    def __hash__(self) -> int_:
        return hash(self._whole)

    def __int__(self) -> int_:
        return self._whole

    def __repr__(self) -> str:
        return f"UUID({str(self)!r})"

    def __str__(self) -> str:
        digits = f"{self._whole:032x}"
        return f"{digits[:8]}-{digits[8:12]}-{digits[12:16]}-{digits[16:20]}-{digits[20:]}"

    # Some bits of the number.
    def _part(self, start: int_, size: int_) -> int_:
        return self._whole >> start & (1 << size) - 1

    @property
    def int(self) -> int_:
        return self._whole

    @property
    def bytes(self) -> bytes_:
        return self._whole.to_bytes(16)

    @property
    def bytes_le(self) -> bytes_:
        return _turned(self._whole.to_bytes(16))

    @property
    def fields(self) -> tuple[int_, int_, int_, int_, int_, int_]:
        return (
            self.time_low, self.time_mid, self.time_hi_version, self.clock_seq_hi_variant, self.clock_seq_low, self.node
        )

    @property
    def time_low(self) -> int_:
        return self._part(96, 32)

    @property
    def time_mid(self) -> int_:
        return self._part(80, 16)

    @property
    def time_hi_version(self) -> int_:
        return self._part(64, 16)

    @property
    def clock_seq_hi_variant(self) -> int_:
        return self._part(56, 8)

    @property
    def clock_seq_low(self) -> int_:
        return self._part(48, 8)

    @property
    def time(self) -> int_:
        version = self._part(76, 4)
        if version == 6:
            return self._part(80, 48) << 12 | self._part(64, 12)
        if version == 7:
            return self._part(80, 48)
        return self._part(64, 12) << 48 | self._part(80, 16) << 32 | self._part(96, 32)

    @property
    def clock_seq(self) -> int_:
        return self._part(48, 14)

    @property
    def node(self) -> int_:
        return self._part(0, 48)

    @property
    def hex(self) -> str:
        return f"{self._whole:032x}"

    @property
    def urn(self) -> str:
        return f"urn:uuid:{self}"

    @property
    def variant(self) -> str:
        if not self._part(63, 1):
            return RESERVED_NCS
        if not self._part(62, 1):
            return RFC_4122
        return RESERVED_FUTURE if self._part(61, 1) else RESERVED_MICROSOFT

    @property
    def version(self) -> int_ | None:
        return self._part(76, 4) if self._part(62, 2) == 2 else None

NIL = UUID("00000000-0000-0000-0000-000000000000")
MAX = UUID("ffffffff-ffff-ffff-ffff-ffffffffffff")
NAMESPACE_DNS = UUID("6ba7b810-9dad-11d1-80b4-00c04fd430c8")
NAMESPACE_URL = UUID("6ba7b811-9dad-11d1-80b4-00c04fd430c8")
NAMESPACE_OID = UUID("6ba7b812-9dad-11d1-80b4-00c04fd430c8")
NAMESPACE_X500 = UUID("6ba7b814-9dad-11d1-80b4-00c04fd430c8")

def _random(size: int) -> int:
    return int.from_bytes(os.urandom(size // 8 + 1)) & (1 << size) - 1

class _Clock:
    def __init__(self) -> None:
        self.ticks = 0
        self.node = 0
        self.moment = 0
        self.count = 0

    # Each moment since October 1582, in steps of 100 nanoseconds, comes only once.
    def next_ticks(self) -> int:
        self.ticks = max(time_ns() // 100 + 0x01B21DD213814000, self.ticks + 1)
        return self.ticks

    # Something random stands for this computer, which can't be the address of a real network card.
    def own_node(self) -> int:
        if not self.node:
            self.node = _random(48) | 1 << 40
        return self.node

    # The milliseconds, and a count that goes up as long as they are the same.
    def next_count(self) -> tuple[int, int]:
        moment = time_ns() // 1000000
        if moment > self.moment:
            self.moment = moment
            self.count = _random(41)
        else:
            self.count += 1
            if self.count >> 42:
                self.moment += 1
                self.count = _random(41)
        return self.moment, self.count

_clock = _Clock()

_NODES: list[int] = []

# The address of a network card, as the system's own programs show it, or something random.
def getnode() -> int:
    if not _NODES:
        found = int(SystemText(10, 0), 16) if os.name == "nt" else 0
        for words in (["ifconfig"], ["ip", "link"]):
            found = found or _find_address(words)
        _NODES.append(found or _random(48) | 1 << 40)
    return _NODES[0]

def _find_address(command: list[str]) -> int:
    try:
        text = run(command, stdout=PIPE, stderr=DEVNULL, text=True).stdout
    except OSError:
        return 0
    made_up = 0
    for line in text.lower().splitlines():
        words = line.split()
        for word, address in zip(words, words[1:]):
            if word in ("ether", "hwaddr", "address:", "lladdr", "link/ether"):
                try:
                    found = int(address.replace(":", ""), 16)
                except ValueError:
                    continue
                # Somebody has made up an address with this bit, so others can have it too.
                if not found & 1 << 41:
                    return found
                made_up = made_up or found
    return made_up

def main() -> None:
    parser = ArgumentParser(description="Generate a UUID using the selected UUID function.")
    names = ["uuid1", "uuid3", "uuid4", "uuid5", "uuid6", "uuid7", "uuid8"]
    parser.add_argument("-u", "--uuid", choices=names, default="uuid4", help="the function that makes it")
    parser.add_argument("-n", "--namespace", help="the namespace for uuid3 and uuid5: a UUID, @dns, @url, @oid or @x500")
    parser.add_argument("-N", "--name", help="the name for uuid3 and uuid5")
    parser.add_argument("-C", "--count", metavar="NUM", type=int, default=1, help="how many")
    args = parser.parse_args()
    if args.uuid in ("uuid3", "uuid5"):
        if not args.namespace or not args.name:
            parser.error(f"Incorrect number of arguments. {args.uuid} requires a namespace and a name.")
        known = {"@dns": NAMESPACE_DNS, "@url": NAMESPACE_URL, "@oid": NAMESPACE_OID, "@x500": NAMESPACE_X500}
        space = known.get(args.namespace) or UUID(args.namespace)
        for _ in range(args.count):
            print(uuid3(space, args.name) if args.uuid == "uuid3" else uuid5(space, args.name))
        return
    for _ in range(args.count):
        match args.uuid:
            case "uuid1":
                print(uuid1())
            case "uuid6":
                print(uuid6())
            case "uuid7":
                print(uuid7())
            case "uuid8":
                print(uuid8())
            case _:
                print(uuid4())

def uuid1(node: int | None = None, clock_seq: int | None = None) -> UUID:
    ticks = _clock.next_ticks()
    if node is None:
        node = _clock.own_node()
    order = _random(14) if clock_seq is None else clock_seq
    parts = (ticks & 0xFFFFFFFF, ticks >> 32 & 0xFFFF, ticks >> 48 & 0x0FFF, order >> 8 & 0x3F, order & 0xFF, node)
    return UUID(fields=parts, version=1)

def uuid3(namespace: UUID, name: str | bytes) -> UUID:
    data = name.encode() if isinstance(name, str) else name
    return UUID(bytes=md5(namespace.bytes + data).digest(), version=3)

def uuid4() -> UUID:
    return UUID(bytes=os.urandom(16), version=4)

def uuid5(namespace: UUID, name: str | bytes) -> UUID:
    data = name.encode() if isinstance(name, str) else name
    return UUID(bytes=sha1(namespace.bytes + data).digest()[:16], version=5)

def uuid6(node: int | None = None, clock_seq: int | None = None) -> UUID:
    ticks = _clock.next_ticks()
    own = getnode() if node is None else node
    order = _random(14) if clock_seq is None else clock_seq
    whole = (ticks >> 12 & (1 << 48) - 1) << 80 | (ticks & 0xFFF) << 64
    return UUID(int=whole | (order & 0x3FFF) << 48 | own & (1 << 48) - 1, version=6)

def uuid7() -> UUID:
    moment, count = _clock.next_count()
    whole = (moment & (1 << 48) - 1) << 80 | (count >> 30) << 64 | (count & (1 << 30) - 1) << 32
    return UUID(int=whole | _random(32), version=7)

def uuid8(a: int | None = None, b: int | None = None, c: int | None = None) -> UUID:
    first = _random(48) if a is None else a & (1 << 48) - 1
    second = _random(12) if b is None else b & 0xFFF
    third = _random(62) if c is None else c & (1 << 62) - 1
    return UUID(int=first << 80 | second << 64 | third, version=8)
