"""Functions and methods as keys of a dictionary or items of a set."""


def greet() -> None:
    print("hello")


print({greet: 1})
print({greet})
