"""Padding goes after the sign and base prefix for '=' and before grouping for zero fill."""

for n in [0, 7, -15, 99999999, 100000000, -(2**63), 2**64 - 1, 2**80]:
    print(f"|{n:+#012x}|{n: #12X}|{n:#015_b}|{n:#o}|")
    print(f"|{n: 010d}|{n:+013,d}|{n:*^35d}|{n:·=+12d}|{n:>69d}|")
for value in [-0.0, 0.0, -12.375, 1234.5]:
    print(f"|{value:+010.2f}|{value: =12.3e}|{value:0=+13,.2f}|")
