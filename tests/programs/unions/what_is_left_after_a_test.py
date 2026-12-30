"""What a variable can be after tests that give another one a value."""


def assigned(number: int | None, numbers: list[int | None]) -> None:
    if (found := number) is not None:
        print(found + 1)
    if (found := number) is not None and found > 1:
        print("more than one:", found)
    if [last for each in numbers if (last := each) is not None]:
        print("some are there")
    while (left := number) is not None:
        print(left + 1)
        number = None


def of_two(value: int | str | None) -> None:
    if isinstance(value, (int, str)):
        print("one of them:", value)
    else:
        print(value is None)
    if not isinstance(value, int | str):
        print("none:", value)


def either(first: int, second: int) -> None:
    if not (first and (number := second)):
        print("no")
    else:
        print(number)
    if (one := first) or (one := second):
        print(one)
    while not ((round := first) and round > 1):
        first += 1
    print(round)


def in_a_dictionary(numbers: dict[int | None, int | None]) -> None:
    numbers[None] = 5
    first, numbers[1] = 1, 2
    if numbers[1] is not None:
        print(numbers[1] + first)
    while True:
        value = numbers[1]
        if value is None:
            break
        numbers[1] = None
    print(value, numbers)


assigned(1, [1, None])
assigned(None, [None])
of_two(1)
of_two(None)
either(0, 1)
either(1, 0)
in_a_dictionary({})
