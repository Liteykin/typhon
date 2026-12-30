"""Parts of `and` and `or` can set variables, also those that later parts read."""


def longest(items: list[int]) -> int:
    if (count := len(items)) > 2 and (twice := count * 2) > 5 or (count := 7) == 8:
        return count
    return count


def either(number: int) -> int:
    found = (first := number) and (second := number + 1) or (first := 9)
    return found + first


def down(number: int) -> int:
    while (number := number - 1) and (twice := number * 2) > 2:
        print(number, twice)
    return number


def is_long(text: str) -> bool:
    return bool((short := text.strip()) and (loud := short.upper()) and len(loud) > 1)


print(longest([1, 2, 3]), longest([]), either(0), either(1), down(5), is_long("ab "), is_long(" "))
print([twice for number in range(5) if (twice := number * 2) and (same := twice) > 2])
print(not ((last := 5) and (last := 0)), last)
