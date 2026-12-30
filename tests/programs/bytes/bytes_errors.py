"""What goes wrong with bytes, and what Python says about it."""


numbers = [300, 9]


def failing(which: int) -> None:
    big, missing = numbers
    data, grown = b"abc", bytearray(b"abc")
    match which:
        case 0:
            print(bytes([1, big]))
        case 1:
            print(bytearray([big]))
        case 2:
            grown.append(big)
        case 3:
            grown.insert(1, -big)
        case 4:
            grown.extend([1, big])
        case 5:
            grown[0] = big
        case 6:
            print(big in data)
        case 7:
            print(data.find(big))
        case 8:
            print(bytes(-big))
        case 9:
            print(data[missing])
        case 10:
            print(grown[missing])
        case 11:
            grown[missing] = 1
        case 12:
            grown.remove(1)
        case 13:
            grown.remove(big)
        case 14:
            print(grown.pop(missing))
        case 15:
            print(bytearray().pop())
        case 16:
            print(data.index(b"x"))
        case 17:
            print(data.rindex(b"x"))
        case 18:
            print(b"\xff".decode())
        case 19:
            print(b"ab\xe2\x98".decode())
        case 20:
            print(b"\xf0\x9fab".decode("utf-8"))
        case 21:
            print(b"\xed\xa0\x80".decode())
        case 22:
            print(b"ok\xe9".decode("ascii"))
        case 23:
            print("aé".encode("ascii"))
        case 24:
            print("a☃☃b".encode("latin-1"))
        case 25:
            print("a".encode("foo"))
        case 26:
            print(b"\xff".decode("utf-8", "foo"))
        case 27:
            print(bytes.fromhex("0g"))
        case 28:
            print(bytes.fromhex("abc"))
        case 29:
            print((-big).to_bytes(2, "big"))
        case 30:
            print(big.to_bytes(1, "big"))
        case 31:
            print(big.to_bytes(-1, "big"))
        case 32:
            print(big.to_bytes(2, "middle"))
        case 33:
            print(data.split(b""))
        case 34:
            print(data.hex("ab"))
        case 35:
            print(bytes.maketrans(b"ab", b"a"))
        case 36:
            print("x".translate(str.maketrans("ab", "a" * (big - 299))))
        case 37:
            print("a".translate({97: 0x110000 + big}))
        case 38:
            print(data.translate(b"ab"))
        case 39:
            print(int.from_bytes([1, big], "big"))
        case 40:
            grown[0] += big
        case 41:
            del grown[missing]
        case 42:
            print(data.center(5, b"ab"))
        case 43:
            grown[1:] = [1, -big]
        case 44:
            grown[0:1] = [big]
        case 45:
            print("x".translate(str.maketrans({"ab": "c"})))
        case 46:
            print((40000).to_bytes(2, "big", signed=True))
        case 47:
            print(data.partition(b""))
        case 48:
            print(data.count(big))
        case _:
            print("done")


for which in range(50):
    try:
        failing(which)
    except (ValueError, IndexError, OverflowError, LookupError, TypeError) as error:
        print(which, type(error).__name__, error)
for text in ("é", "ab"):
    try:
        print(text.encode("ascii"))
    except UnicodeEncodeError as error:
        print("can't:", error)
try:
    b"\xff\xff".decode()
except UnicodeDecodeError as error:
    print("can't:", error)
except UnicodeError:
    print("never")
