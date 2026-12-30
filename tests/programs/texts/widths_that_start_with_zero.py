"""A width with a zero in front, with and without a sign for the free places."""

for number in (5, -5, 123456):
    print(f"{number:05}|{number:*>05}|{number:*<05}|{number:*^09}|{number:=+06}")
print(f"{'a':05}|{'a':>05}|{'a':*^05}|{2.5:07.2f}|{True:03}")
