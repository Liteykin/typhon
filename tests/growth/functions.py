"""Many small functions that read variables of the module and call each other."""

total = 0


def step(number: int) -> int:
    return number + 1


# Repeated:
name_0 = "row 0"
pair_0 = (0, "zero")


def value_0(number: int) -> int:
    if number > pair_0[0]:
        return step(number) * 3
    return len(name_0)


total += value_0(0)
# Once:
print(total)
