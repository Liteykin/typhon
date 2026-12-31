"""Objects that are still in use when the place that they came from lets go of them."""

import sys

ONE = len(sys.argv)


class Box:
    def __init__(self, text: str, inside: list[str]) -> None:
        self.text = text
        self.inside = inside

    def swap(self, text: str) -> str:
        old = self.text
        self.text = text
        return old

    def empty(self) -> list[str]:
        old = self.inside
        self.inside = []
        return old


def made(name: str) -> str:
    """A text that isn't a part of the program."""
    return name * ONE + str(ONE)


def taken_by_a_method() -> str:
    box = Box(made("a"), [made("b"), made("c")])
    text, first = box.text, box.inside[0]
    gone = box.swap(made("d"))
    size = len(gone)
    del gone
    others = box.empty()
    size += len(others)
    del others
    return text + first + made("e") + str(size) + box.text


def taken_out_of_a_list() -> str:
    words = [made(name) for name in "fghij"]
    word = words[1]
    gone = words.pop(1)
    size = len(gone)
    del gone
    other = words[0]
    words.clear()
    return made("k") + word + other + str(size)


def one_of_two(words: list[str], wants_first: bool) -> str:
    """The text is one of two others, or a new one."""
    text = words.pop() if wants_first else made("l")
    kept = words[0] if words else text
    if len(text) > 100:
        text = made("m")
    shorter = kept if len(kept) < len(text) else text
    del text
    words.clear()
    return made("n") + shorter


def in_a_loop(words: list[str]) -> list[int]:
    sizes: list[int] = []
    last = words[0]
    while words:
        gone = words.pop(0)
        shown = "<" + last + gone + ">"
        sizes.append(len(shown))
        last = words[0] if words else gone
    sizes.append(len(last))
    return sizes


def grown(words: list[str]) -> str:
    """What grows can be the text of a place."""
    first = words[0]
    text = words.pop(0)
    for i in range(3 * ONE):
        text += str(i)
    return first + " " + text


for _ in range(3):
    print(taken_by_a_method(), taken_out_of_a_list())
    print(one_of_two([made("o")], True), one_of_two([made("p"), made("q")], True), one_of_two([made("r")], False))
    print(in_a_loop([made(name) for name in "stuv"]), grown([made("w"), made("x")]))
