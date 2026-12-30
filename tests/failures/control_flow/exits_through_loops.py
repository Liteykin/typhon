"""`return`, `raise` and `sys.exit` leave loops from any depth."""

import sys


def leave(count: int) -> int:
    if count:
        sys.exit(3)
    try:
        sys.exit("the end")
    except SystemExit as error:
        print(error.code)
        raise
    finally:
        print("finally")


def up_to(count: int) -> int:
    while True:
        if count > 5:
            return count
        count += 1


def out_of_two() -> None:
    while True:
        try:
            while True:
                raise ValueError
        except ValueError:
            return
        finally:
            print("out")


def first(items: list[int]) -> int:
    for item in items:
        raise ValueError(item)
    else:
        raise KeyError


print(up_to(1), out_of_two())
for items in ([], [1]):
    try:
        first(items)
    except KeyError:
        print("nothing there")
    except ValueError as error:
        print(error)
leave(0)
