from typing import Any

one: Any = ValueError
several = (ValueError, KeyError)
kinds: tuple[type[Exception], ...] = (ValueError, KeyError)


def pick() -> type[Exception]:
    return ValueError


try:
    raise ValueError("a")
except one as error:
    print(error)
try:
    raise ValueError("a")
except several as error:
    print(error)
try:
    raise ValueError("a")
except kinds:
    print("one of them")
try:
    raise ValueError("a")
except pick():
    print("this one")
try:
    raise ValueError("a")
except 5:
    print("no class")
