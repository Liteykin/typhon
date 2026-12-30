"""An inner function reads a variable that the function around it hasn't set."""


def outer(n: int) -> int:
    def inner() -> int:
        return chosen + n

    if n > 1:
        chosen = 5
    return inner()


print(outer(2))
print(outer(1))
