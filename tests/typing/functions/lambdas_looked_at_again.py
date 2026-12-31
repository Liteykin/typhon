"""A function without a type gets a type parameter, and the last function has the names of variables."""


def attempt(name: str, what) -> None:
    print(name, what())


for name, value in [("b", True), ("e", False)]:
    attempt(name, lambda: value)
limit = 5
attempt("limit", lambda: limit)


def setting(name: str, value: int, limit: int) -> str:
    return f"{name}={value + limit}"


print(setting("x", 1, 2))
