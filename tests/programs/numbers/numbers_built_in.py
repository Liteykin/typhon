"""`divmod`, and `pow` with two and three numbers."""

for a in [-7, 0, 7, 2**62]:
    for b in [-3, 2, 5]:
        print(divmod(a, b), divmod(a + 0.5, b), )
        q, r = divmod(a * 2**70, b)
        print(q, r)
        q, r = divmod(a, b * 3**60)
        print(q, r)
        print(pow(a, 3), pow(a, 0.0), pow(2, abs(b)), pow(a, abs(b), b), pow(base=a, exp=100, mod=2**61 - 1))
        try:
            print(pow(a, -b, 97), pow(a, b, 12))
        except ValueError as error:
            print(error)
print(pow(2, 0.5), pow(True, True), divmod(True, 2), divmod(1e300, 1e-5))
print(pow(3, 5, 1), pow(3, 5, -1), pow(3**100, 5**40, 7**50), pow(5, -1, 7**50))
z = 0
for z in [0, 1]:
    try:
        print(divmod(3, z))
        print(divmod(3.0, z))
        print(pow(2, 5, z))
        print(pow(2.0, 5, ))
    except (ZeroDivisionError, ValueError) as error:
        print(type(error).__name__, error)
try:
    print(divmod(2.5, float(z - 1)))
except ZeroDivisionError as error:
    print(error)
