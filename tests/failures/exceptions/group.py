"""A group of exceptions shows all of them as a tree, with where each comes from."""


def fails(number: int) -> None:
    raise ValueError(f"number {number}\nin two lines")


def collect() -> None:
    errors: list[Exception] = []
    for number in range(2):
        try:
            fails(number)
        except ValueError as error:
            errors.append(error)
    try:
        {"a": 1}["b"]
    except KeyError:
        try:
            print([1][len(errors)])
        except IndexError as other:
            errors.append(other)
    raise ExceptionGroup("all", [*errors, ExceptionGroup("inner", [KeyError(3), AssertionError()])])


collect()
