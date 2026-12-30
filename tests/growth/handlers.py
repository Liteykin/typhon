"""Handlers outside of functions, also inside of others, which give their exceptions the same names."""

counts: list[int] = []


# Repeated:
def check_0(number: int) -> int:
    if number > 2:
        raise ValueError(f"{number} is wrong")
    return number


try:
    counts.append(check_0(3))
except ValueError as wrong:
    counts.append(len(str(wrong)))
    try:
        counts.append(int("a"))
    except ValueError as wrong:
        counts.append(len(str(wrong)))
# Once:
print(sum(counts))
