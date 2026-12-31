"""`marshal` with data that is damaged, or made to do harm: an error of Python each time, and never more."""
import marshal
import random
from typing import Any


class Own:
    pass


def show(data: bytes) -> None:
    try:
        print(data[:20], marshal.loads(data))
    except (ValueError, EOFError, TypeError) as error:
        print(data[:20], type(error).__name__, error)


for text in (
    b"", b"[", b"(\1\0\0\0", b"{", b"{N", b"{NN", b"{0", b"{N0", b"0", b"[\1\0\0\x000", b"(\1\0\0\x000",
    b"<\1\0\0\x000", b"l\1\0\0\0\0\0", b"l\1\0\0\0\xff\xff", b"l\0\0\0\x80", b"l\0\0\0\0", b"l\2\0\0\0\1\0\0\0",
    b"l\xff\xff\xff\xff\1\0", b"u\1\0\0\0\xff", b"u\2\0\0\0\xc3\xa9", b"a\1\0\0\0\xff", b"z\1\xe9", b"t\1\0\0\0a",
    b"A\1\0\0\0b", b"Z\1c", b"f\3abc", b"f\x031.5", b"f\1", b"Q", b"?", b"(\xff\xff\xff\xff", b"[\xff\xff\xff\xff",
    b"<\xff\xff\xff\xff", b">\xff\xff\xff\xff", b"s\xff\xff\xff\xff", b"s\xff\xff\xff\x7f",
    b"I\1\0\0\0\0\0\0\x80", b"i\1", b"\xe9\1", b"g1", b"z", b"r\0\0\0\0", b"[\2\0\0\0\xe9\1\0\0\0r\1\0\0\0",
    b"[\2\0\0\0\xe9\1\0\0\0r\0\0\0\0", b")\2TF", b"[\1\0\0\0" * 3000,
):
    show(text)
try:
    marshal.loads(b"c", allow_code=False)
except ValueError as error:
    print(error)
for value in (Own(), [1, Own()], {"a": Own()}):
    try:
        marshal.dumps(value)
    except ValueError as error:
        print(error)
deep: list[Any] = []
for _ in range(2500):
    deep = [deep]
try:
    marshal.dumps(deep)
except ValueError as error:
    print(error)


def is_large(data: bytes) -> bool:
    """Whether there could be so many items that Python would take all memory for them."""
    kinds = b"[(<>"
    return any(
        data[at] & 0x7F in kinds and int.from_bytes(data[at + 1:at + 5], "little") > 1000 for at in range(len(data))
    )


# Each byte changed at random: something comes out, or one of three errors.
whole = marshal.dumps({"a": [1, 2.5, "text", None], "b": (True, b"bytes", {1, 2}), "c": 2**70}, 4)
made = random.Random(5)
for _ in range(500):
    damaged = bytearray(whole)
    for _ in range(made.randrange(1, 4)):
        # Not the kinds that Typhon doesn't read.
        damaged[made.randrange(len(damaged))] = made.choice(b"\0\1\2NTFilgsuaz()[{<0Q\x80\xff\xe9\xfa")
    cut = bytes(damaged[:made.randrange(len(damaged) + 1)])
    try:
        if not is_large(cut):
            marshal.loads(cut)
    except (ValueError, EOFError, TypeError):
        pass
print("done")
