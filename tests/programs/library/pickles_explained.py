"""What is in a pickle, one operation after the other, and pickles without needless ones."""
import io
import pickle
from pickletools import code2op, dis, genops, opcodes, optimize


class Point:
    def __init__(self, x: int, y: float) -> None:
        self.x = x
        self.y = y


word = "word"
shared: list[int | float | str | None] = [1, 300, 70000, 2**40, -5, "yes", None, 1.5]
values: dict[str, list[int | float | str | None]] = {word: shared, "again": shared}
for protocol in (2, 3, 4, 5):
    data = pickle.dumps(values, protocol)
    dis(data)
    small = optimize(data)
    print(len(data), len(small), small)
    found: dict[str, list[int | float | str | None]] = pickle.loads(small)
    print(found == values, found[word] is found["again"])
dis(pickle.dumps((Point(1, 2.5), {"a"}, b"bytes", ("t",), ("t", 1), (1, 2, True), bytearray(b"x"))), annotate=1)
dis(pickle.dumps([[1, [2]], {}]), indentlevel=1, annotate=30)

# What older versions of Python wrote, with a text for each operation.
old = (
    b"(lp0\nI1\naI01\naL5L\naS'a\\n\\x41'\np1\naVb\\u20ac\naF1.5\na(dp2\nS\"k\"\nI00\nsa(I1\nI2\nt(I1\n1c__main__\nPoint\n0g1\n"
    b"(i__main__\nPoint\n2QPid\n(cos\nsystem\noNRb."
)
for data in [
    old,
    b"T\x02\x00\x00\x00\xe9aU\x01b\x8b\x02\x00\x00\x00\x01\x02\x8a\x00\x82\x01\x83\x01\x00\x84\x01\x00\x00\x00.",
    b"\x80\x02]q\x00r\x01\x00\x00\x00j\x01\x00\x00\x00.",
    b"\x96\x01\x00\x00\x00\x00\x00\x00\x00x\x97\x98.",
    b"q\x00.",
    b"(p0\n.",
    b"h\x05.",
    b"N",
    b"",
    b"\xff",
    b"1.",
    b"0.",
    b"N.",
    b"NN.",
    b"K",
    b"M\x01",
    b"J\x01",
    b"G123",
    b"I1",
    b"Ix\n.",
    b"S1\n.",
    b"S'1\n.",
    b"V1",
    b"T\xff\xff\xff\xff",
    b"T\x05\x00\x00\x00abc",
    b"U\x05abc",
    b"C\x05abc",
    b"B\xff\xff\xff\xffabc",
    b"\x8e\xff\xff\xff\xff\xff\xff\xff\xffabc",
    b"\x96\x09\x00\x00\x00\x00\x00\x00\x00abc",
    b"X\x05\x00\x00\x00abc",
    b"\x8c\x05abc",
    b"\x8d\xff\xff\xff\xff\xff\xff\xff\x7fabc",
    b"\x8a\x05abc",
    b"\x8b\xff\xff\xff\xff",
    b"\x8b\xff\xff\xff\x7fa",
]:
    print("--", data[:30])
    try:
        dis(data)
    except ValueError as error:
        print(type(error).__name__, error)

out = io.StringIO()
file = io.BytesIO(pickle.dumps(1) + pickle.dumps("two"))
dis(file, out)
dis(file, out)
print(out.getvalue(), file.read())
for opcode, value, at in genops(pickle.dumps(["x", 7])):
    print(opcode.name, repr(opcode.code), opcode.proto, value, at, opcode.stack_before, opcode.stack_after,
          None if opcode.arg is None else (opcode.arg.name, opcode.arg.n))
print(len(opcodes), code2op["."].name, sorted(code2op) == sorted(opcode.code for opcode in opcodes))

# Large values have no frame around them.
large = ["a" * 70000, "b" * 40000, "c" * 40000, "d"]
data = pickle.dumps(large)
small = optimize(data)
print(len(data), len(small), [(opcode.name, at) for opcode, _, at in genops(small)])
print(optimize(pickle.dumps(large, 2))[:9], optimize(b"I1\np0\n0g0\n."), optimize(b"N\x80\x02."))
