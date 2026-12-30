"""Exceptions with a `__del__`."""


class Failing(Exception):
    def __init__(self, code: int) -> None:
        super().__init__(f"code {code}")
        self.code = code

    def __del__(self) -> None:
        print("  - failing", self.code)


class Usage(Exception):
    def __del__(self) -> None:
        print("  - usage")


def go(n: int) -> int:
    if n == 1:
        raise Failing(n)
    if n == 2:
        raise Usage("two")
    return n


for n in range(3):
    try:
        print(go(n))
    except Failing as e:
        print(e, e.code)
    except Usage as e:
        print(e)
    print("after", n)

kept: list[Failing] = []
for n in range(3):
    try:
        go(1)
    except Failing as e:
        e.code += n
        kept.append(e)
print(len(kept))
kept.pop()
print("popped")
try:
    try:
        go(1)
    except Failing:
        raise Usage("other")
except Usage as e:
    print("got", e)
print("end")
