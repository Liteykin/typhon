"""UUIDs: how they are read, shown and made."""

import sys
import uuid
from collections.abc import Callable
from uuid import UUID

wanted = len(sys.argv) - 1
known = UUID("12345678-1234-5678-1234-567812345678")
print(known, repr(known), int(known) == known.int, known.hex, known.urn)
print(known.fields, known.time_low, known.time_mid, known.time_hi_version)
print(known.clock_seq_hi_variant, known.clock_seq_low, known.clock_seq, known.node, known.time)
print(known.bytes, known.bytes_le, UUID(bytes=known.bytes) == known, UUID(bytes_le=known.bytes_le) == known)
print(known.variant, known.version, UUID(fields=known.fields) == known, UUID(int=known.int) == known)

for text in (
    "{12345678-1234-5678-1234-567812345678}",
    "urn:uuid:12345678-1234-5678-1234-567812345678",
    "12345678123456781234567812345678",
    "ABCDEFAB-CDEF-4BCD-8FAB-CDEFABCDEFAB",
    "1-2345678123456781234567812345678",
    "+1111111111111111111111111111111",
    "0" * 32,
    "f" * 32,
    "zz" * 16,
    "_" * 32,
    "1234",
    "",
):
    try:
        found = UUID(text)
        print(found, found.variant, found.version)
    except ValueError as error:
        print(type(error).__name__, error)


def attempt(make: Callable[[], UUID]) -> None:
    try:
        print(make())
    except (TypeError, ValueError) as error:
        print(type(error).__name__, error)


attempt(lambda: UUID())
attempt(lambda: UUID(hex="1" * 32, int=wanted))
attempt(lambda: UUID(int=wanted - 1))
attempt(lambda: UUID(int=1 << 128 + wanted))
attempt(lambda: UUID(int=wanted, version=4))
attempt(lambda: UUID(int=wanted, version=9))
attempt(lambda: UUID(int=wanted, version=0))
attempt(lambda: UUID(bytes=b"1" * (wanted + 1)))
attempt(lambda: UUID(bytes_le=b"1" * (wanted + 1)))
attempt(lambda: UUID(fields=(1, 2, 3, 4, 5, 6)))
attempt(lambda: UUID(fields=(1 << 32, 0, 0, 0, 0, 0)))
attempt(lambda: UUID(fields=(0, 1 << 16, 0, 0, 0, 0)))
attempt(lambda: UUID(fields=(0, 0, 0, 0, -1, 0)))
attempt(lambda: UUID(fields=(0, 0, 0, 0, 0, 1 << 48)))

for name in ("python.org", "", "ä", "a" * 200):
    print(uuid.uuid3(uuid.NAMESPACE_DNS, name), uuid.uuid5(uuid.NAMESPACE_URL, name))
print(uuid.uuid3(uuid.NAMESPACE_OID, b"\xff"), uuid.uuid5(uuid.NAMESPACE_X500, b"\xff"))

print(uuid.NIL, uuid.MAX, uuid.NIL.version, uuid.MAX.variant, UUID(int=0xC << 60).variant)
print(uuid.uuid8(1, 2, 3), uuid.uuid8(1 << 50, 1 << 13, 1 << 63))
for made in (uuid.uuid1(), uuid.uuid4(), uuid.uuid6(), uuid.uuid7(), uuid.uuid8()):
    print(made.version, made.variant, len(str(made)), UUID(str(made)) == made)
first, second = uuid.uuid1(5, 6), uuid.uuid6(5, 6)
print(first.node, first.clock_seq, second.node, second.clock_seq, first.time < second.time)
attempt(lambda: uuid.uuid1(1 << 48))
print(uuid.uuid1(1, 1 << 14).clock_seq)

ordered = [uuid.uuid7() for _ in range(2000)]
print(ordered == sorted(ordered), len(set(ordered)), len({uuid.uuid4() for _ in range(2000)}))
times = [uuid.uuid1().time for _ in range(2000)]
print(times == sorted(times), len(set(times)))

names = {known: "known", uuid.NIL: "nothing"}
print(names[UUID(int=known.int)], uuid.NIL in names, uuid.MAX in names, hash(known) == hash(known.int))
print(known < uuid.MAX, known <= known, known > uuid.MAX, known >= uuid.NIL, known != uuid.NIL)
print(sorted([uuid.MAX, known, uuid.NIL]), f"{known}", f"{known!s:>40}")
