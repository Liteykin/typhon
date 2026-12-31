"""A list that a loop fills is only given to other code on one way. On the other way it is gone, and the next list gets
its memory."""


def rest(count: int) -> list[int]:
    match [number * 3 for number in range(count) if number]:
        case [*first, _, 12]:
            print(first)
            found = first
        case _:
            found = [count]
    return found


def quarters(count: int) -> list[float]:
    numbers: list[float] = []
    while len(numbers) < count:
        numbers.append(len(numbers) / 4)
        if len(numbers) == 3:
            break
    else:
        fresh = [0.5]
        print(fresh)
        return fresh
    result = numbers
    del numbers
    return result


def last(count: int) -> list[int]:
    found = [7]
    for i in range(3):
        numbers: list[int] = []
        for j in range(count):
            numbers.append(i * j)
        if i == 1:
            found = numbers[::-1]
        else:
            found = [len(numbers), i]
        print(found)
    return found


def fails(count: int, by: int) -> list[int]:
    numbers = [number for number in range(count)]
    size = len(numbers)
    if by > 5:
        print(numbers)
    fresh = [size]
    try:
        fresh.append(size // by)
    except ZeroDivisionError:
        fresh.append(-1)
    return fresh


print(rest(5), rest(4), rest(9), rest(0))
print(quarters(0), quarters(2), quarters(5))
print(last(4), last(0))
print(fails(4, 2), fails(5, 0), fails(3, 6))
