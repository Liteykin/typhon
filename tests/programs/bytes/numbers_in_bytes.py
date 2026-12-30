"""`int` and `float` read numbers in bytes too."""

print(
    int(b"12"),
    int(b" 1_2\n"),
    int(bytearray(b"7")),
    float(b"1e3"),
    float(bytearray(b" 2.5 ")),
    int(b"ff", 16),
    int(b"0x1f", base=0),
)
for text in [b"x", b"", b"\xa01", b"1\x00", b"a" * 300]:
    try:
        print(int(text))
    except ValueError as e:
        print(e)
    try:
        print(float(text[:9]))
    except ValueError as e:
        print(e)
try:
    print(float(bytearray(b"x")))
except ValueError as e:
    print(e)
try:
    print(int(b"1", 99))
except ValueError as e:
    print(e)
print(list(map(int, b"3 4 5".split())), sum(float(x) for x in b"1.5,2".split(b",")))
