"""`uuid`: all versions, their parts, wrong ones, and its command."""

import io
import sys
import uuid
from collections.abc import Callable
from contextlib import redirect_stdout


def said(of: Callable[[], object]) -> str:
    try:
        return repr(of())
    except (ValueError, TypeError, AttributeError) as error:
        return f"{type(error).__name__}: {error}"


print("== written")
text = "12345678-1234-5678-1234-567812345678"
for written in (text, "{" + text + "}", "urn:uuid:" + text, text.replace("-", "").upper(), "", "12", text + "0", "g" * 32):
    print(said(lambda: uuid.UUID(written)))
same = uuid.UUID(text)
print(same == uuid.UUID(bytes=same.bytes), same == uuid.UUID(bytes_le=same.bytes_le), same == uuid.UUID(int=same.int), same == uuid.UUID(fields=same.fields), same.fields, same.hex, same.urn, hash(same) == hash(uuid.UUID(text)))
print(said(lambda: uuid.UUID(bytes=b"short")), said(lambda: uuid.UUID(bytes_le=b"short")), said(lambda: uuid.UUID(int=-1)), said(lambda: uuid.UUID(int=1 << 128)), said(lambda: uuid.UUID(fields=(1 << 40, 0, 0, 0, 0, 0))), said(lambda: uuid.UUID(fields=(0, 0, 0, 0, 0, 1 << 48))), said(lambda: uuid.UUID(int=5, version=9)))
print([uuid.UUID(int=same.int, version=version).version for version in range(1, 9)], same.variant, uuid.UUID(int=0).variant, uuid.UUID(int=0xC << 60).variant, uuid.UUID(int=0xE << 60).variant, same.version, uuid.UUID(int=0).version)
print(uuid.NIL, uuid.MAX, uuid.NIL < same < uuid.MAX, sorted([uuid.MAX, same, uuid.NIL])[0], str(same), repr(same), int(same) == same.int, same.is_safe)

print("== made")
print(uuid.uuid3(uuid.NAMESPACE_DNS, "python.org"), uuid.uuid5(uuid.NAMESPACE_URL, "python.org"), uuid.uuid3(uuid.NAMESPACE_OID, b"bytes"), uuid.uuid5(uuid.NAMESPACE_X500, ""))
known = uuid.uuid1(0x123456789ABC, 77)
print(known.node == 0x123456789ABC, known.clock_seq, known.version, known.time > 0, known.time_low == known.fields[0], known.time_mid == known.fields[1], known.time_hi_version == known.fields[2], known.clock_seq_hi_variant, known.clock_seq_low)
sixth = uuid.uuid6(0x123456789ABC, 77)
print(sixth.node == 0x123456789ABC, sixth.clock_seq, sixth.version, sixth.time >= known.time, uuid.uuid6() < uuid.uuid6())
several = [uuid.uuid7() for _ in range(50)]
print(several == sorted(several), len(set(several)), {one.version for one in several}, several[0].time > 0, uuid.uuid8(1, 2, 3), uuid.uuid8().version, uuid.uuid4().version, uuid.uuid4() != uuid.uuid4())
print(0 < uuid.getnode() < 1 << 48, uuid.getnode() == uuid.getnode(), uuid.uuid1().version)

print("== as a command")
for words in (["-u", "uuid3", "-n", "@dns", "-N", "python.org"], ["-u", "uuid5", "-n", text, "-N", "name", "-C", "2"]):
    sys.argv[1:] = words
    uuid.main()
for kind in ("uuid1", "uuid4", "uuid6", "uuid7", "uuid8"):
    sys.argv[1:] = ["--uuid", kind, "-C", "3"]
    with redirect_stdout(io.StringIO()) as out:
        uuid.main()
    print(kind, [uuid.UUID(line).version for line in out.getvalue().split()])
sys.argv[1:] = []
with redirect_stdout(io.StringIO()) as out:
    uuid.main()
print(uuid.UUID(out.getvalue().strip()).version)


def in_one_moment() -> None:
    made = [uuid.uuid7() for _ in range(2000)]
    print(made == sorted(made), len(set(made)), {one.version for one in made})


in_one_moment()
