"""Every method of `bytes` and `bytearray`, and how text and numbers become bytes."""


def looks(data: bytes) -> None:
    print("--", data)
    print(data.find(b"b"), data.find(98), data.find(b"zz"), data.find(b""), data.find(b"b", 2), data.find(b"b", -3, -1))
    print(data.rfind(b"b"), data.rfind(98), data.rfind(b""), data.rfind(b"b", 0, 2), data.rfind(b"ab"))
    print(data.count(b"b"), data.count(98), data.count(b""), data.count(b"b", 1, 4), data.count(b"bb"))
    print(data.startswith(b"ab"), data.startswith((b"x", b"a")), data.startswith(b"b", 1), data.startswith(b""))
    print(data.endswith(b"ab"), data.endswith((b"x", b"b")), data.endswith(b"b", 0, 2), data.endswith(b"", 9))
    print(data.removeprefix(b"ab"), data.removesuffix(b"b"), data.removeprefix(b"q"), data.removesuffix(b""))
    print(data.replace(b"b", b"--"), data.replace(b"b", b"", 1), data.replace(b"", b"."), data.replace(b"a", b"x", 0))
    print(data.partition(b"b"), data.rpartition(b"b"), data.partition(b"zz"), data.rpartition(b"zz"))
    print(data.center(10), data.center(9, b"*"), data.ljust(8, b"."), data.rjust(8, b"."), data.zfill(8), data.ljust(1))
    print(data.upper(), data.lower(), data.title(), data.capitalize(), data.swapcase())
    print(data.isalpha(), data.isdigit(), data.isalnum(), data.isspace(), data.isupper(), data.islower())
    print(data.istitle(), data.isascii())
    print(data.hex(), data.hex("-"), data.hex(":", 2), data.hex(":", -2))
    print(data.translate(None, b"b"), data.expandtabs(), data.expandtabs(4))


def cuts() -> None:
    for data in (b"a,b,,c,", b"", b",", b"abc"):
        print(data.split(b","), data.split(b",", 1), data.rsplit(b",", 1), data.rsplit(b","), data.split(b",", 0))
    for data in (b"  a b  ", b"", b"  ", b"one two\tthree\n four", b"x"):
        print(data.split(), data.split(None, 1), data.rsplit(None, 1), data.rsplit(), data.split(maxsplit=0))
        print(data.strip(), data.lstrip(), data.rstrip(), data.strip(b" ax"), data.lstrip(b"o "), data.rstrip(b"r "))
    for data in (b"a\nb\r\nc\rd", b"", b"\n", b"a\n\nb\n", b"\r\n\r"):
        print(data.splitlines(), data.splitlines(True), data.splitlines(keepends=True))
    print(b", ".join([b"a", b"b"]), b"".join([]), b"-".join((b"x",)), b"/".join(part for part in (b"p", b"q")))


def arrays() -> None:
    data = bytearray(b"hello")
    data.append(33)
    data.extend(b" yo")
    data.extend([1, 2])
    data.insert(0, 62)
    data.insert(-1, 63)
    print(data, len(data), data.pop(), data.pop(0), data)
    data.remove(108)
    data.reverse()
    print(data, data[::-1], data[1:4], data[-2:], data.copy())
    data[1:3] = b"XYZ"
    data[0] = 65
    data[-1] += 1
    del data[2]
    print(data, 65 in data, b"XZ" in data, bytearray(b"o") in data)
    del data[1:3]
    print(data, data * 2, 2 * data, data + b"!", b"!" + data)
    data += b"more"
    data += bytearray(b"!")
    data *= 2
    print(data)
    data[::2] = b"-" * len(data[::2])
    print(data)
    other = data
    other.clear()
    print(data, bool(data), other is data)
    print(bytearray(b"a b").split(), bytearray(b"a,b").partition(b","), bytearray(b"ab").upper(), bytearray(b"x").hex())
    print(bytearray(b"ab").replace(b"a", b"c"), bytearray(b" ab ").strip(), bytearray(b"-").join([b"a", b"b"]))
    print(
        bytearray(b"ab").find(b"b"),
        bytearray(b"ab").index(98),
        bytearray(b"abab").count(b"ab"),
        bytearray(b"b").decode(),
    )
    for place, byte in enumerate(bytearray(b"ab")):
        print(place, byte)


def makes() -> None:
    print(
        bytes(),
        bytes(4),
        bytes([1, 2, 255]),
        bytes((7, 8)),
        bytes({9}),
        bytes(range(5)),
        bytes(b"ab"),
        bytes(bytearray(b"cd")),
    )
    print(bytearray(), bytearray(4), bytearray([1, 2, 255]), bytearray(x * 2 for x in range(4)), bytearray(b"ab"))
    print(
        bytes("hé", "utf-8"), bytes("hé", encoding="latin-1"), bytearray("hé", "utf-8"), bytes("aé", "ascii", "ignore")
    )
    print(bytes.fromhex("00 ff 7F"), bytes.fromhex(""), bytearray.fromhex("0aB1"), bytes.fromhex(" 12\n34 "))
    print(
        list(b"abc"),
        tuple(b"abc"),
        set(b"aa"),
        sorted(b"cba"),
        sum(b"ab"),
        max(b"ab"),
        min(b"ab"),
        any(b"\0"),
        all(b""),
    )
    print([b"a", b"b"], (b"x",), {b"k": bytearray(b"v")}, {b"one"}, b"it's", b'say "hi"', b"both ' and \"")
    print(b"\x00\x1f\x7f\x80\xff\t\r\n\\", str(b"abc"), repr(bytearray(b"'")), f"{b'x'}", len(b"\x00\x00"))
    print(
        b"abc" == b"abc",
        b"abc" != b"abd",
        b"ab" < b"abc",
        b"b" >= b"abc",
        bytearray(b"a") < b"b",
        b"a" == bytearray(b"a"),
    )
    print(
        bool(b""),
        bool(b"\0"),
        not b"",
        b"" or b"other",
        hash(b"abc") == hash(b"abc"),
        b"abc"[1],
        b"abc"[-1],
        b"abc"[::-1],
    )
    print(b"one" b"two", rb"\n", b"\x41\101", b"""a
b""")


def text() -> None:
    word = "naïve ☃ 😀"
    for codec in ("utf-8", "UTF8", "utf_8"):
        print(word.encode(codec), word.encode(codec).decode(codec) == word)
    print("abc".encode("ascii"), "é".encode("latin-1"), "é".encode("iso-8859-1"), "abc".encode("utf-8-sig"))
    for errors in ("replace", "ignore", "backslashreplace", "xmlcharrefreplace"):
        print(word.encode("ascii", errors), word.encode("latin-1", errors), word.encode(errors=errors) == word.encode())
    broken = b"ok \xff\xfe \xe2\x98 \xf0\x9f\x98\x80 \xc3"
    for errors in ("replace", "ignore", "backslashreplace"):
        print(
            ascii(broken.decode("utf-8", errors)),
            ascii(broken.decode("ascii", errors)),
            ascii(broken.decode(errors=errors)),
        )
    print(ascii(broken.decode("latin-1")), b"\xef\xbb\xbfhi".decode("utf-8-sig"), b"hi".decode("utf-8-sig"))
    print(b"".decode(), "".encode(), bytes(b"caf\xc3\xa9").decode("utf-8"))


def numbers() -> None:
    for number in (0, 1, 255, 256, 65535, 1 << 40):
        size = (number.bit_length() + 7) // 8 or 1
        big, little = number.to_bytes(size, "big"), number.to_bytes(size, "little")
        print(big, little, int.from_bytes(big, "big") == number, int.from_bytes(little, "little") == number)
    print(
        (5).to_bytes(), (5).to_bytes(4), (-2).to_bytes(2, "big", signed=True), (-2).to_bytes(3, "little", signed=True)
    )
    print(int.from_bytes(b"\xff\xfe", "big", signed=True), int.from_bytes(b"\xff\xfe", "little"), int.from_bytes(b""))
    print(int.from_bytes([1, 2, 3], "big"), int.from_bytes(bytearray(b"\x01\x00"), "little"), int.from_bytes(b"\x07"))
    large = 2 ** 100 + 12345
    print(large.to_bytes(13, "big"), int.from_bytes(large.to_bytes(13, "big"), "big") == large)


def tables() -> None:
    print("hello".translate(str.maketrans("el", "ip")), "hello".translate(str.maketrans("el", "ip", "o")))
    print("hello".translate({104: "J", 108: None}), "hello".translate({ord("h"): 72, ord("e"): 69}))
    print("a-b".translate(str.maketrans({"-": "+", "a": ""})))
    table = bytes.maketrans(b"abc", b"xyz")
    print(len(table), b"aabbcc".translate(table), b"aabbcc".translate(table, b"b"), bytearray(b"cab").translate(table))


looks(b"abab")
looks(b"")
looks(b"a\tb")
cuts()
arrays()
makes()
text()
numbers()
tables()
