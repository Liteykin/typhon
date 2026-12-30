"""Many exceptions of the program, and what catches them."""

total = 0
counts: list[int] = []


# Repeated:
class Wrong_0(Exception):
    pass


def check_0(number: int) -> int:
    if number > 2:
        raise Wrong_0(f"{number} is wrong")
    return number


def tried_0(number: int) -> int:
    try:
        return check_0(number)
    except Wrong_0 as wrong:
        return len(str(wrong))
    finally:
        counts.append(number)


total += tried_0(3)
# Once:
print(total, len(counts))
