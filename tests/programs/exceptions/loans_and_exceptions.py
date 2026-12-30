"""Objects that are only on loan while exceptions come and go. Everything is made while the program
runs, so that an object that went away too early would be something else by now.
"""


class Trouble(Exception):
    def __init__(self, text: str, items: list[str]) -> None:
        super().__init__(text)
        self.text = text
        self.items = items


class Box:
    def __init__(self, trouble: Trouble | None) -> None:
        self.trouble = trouble
        self.name = "box " + str(trouble is None)


def fresh(n: int) -> str:
    return "text number " + str(n) + " " + "." * (n % 5)


def noise(n: int) -> int:
    # Takes the memory of whatever went away.
    return sum(len(text) for text in [fresh(n + i) for i in range(6)])


def own(n: int) -> str:
    error = Trouble(fresh(n), [fresh(n + 1), fresh(n + 2)])
    text, items = error.text, error.items
    first = items[0]
    try:
        raise error
    except Trouble:
        noise(n)
    return text + first + items[-1]


def made(n: int, depth: int) -> Trouble:
    return Trouble(fresh(n), [fresh(n + 1), fresh(n + 2)]) if depth == 0 else made(n + 1, depth - 1)


def own_of_others(n: int) -> str:
    error = made(n, 2)
    text, items = error.text, error.items
    first = items[0]
    try:
        raise error
    except Trouble:
        noise(n)
    return text + first + items[-1]


def handled(n: int) -> str:
    text = ""
    items: list[str] = []
    try:
        raise made(n, 1)
    except Trouble as error:
        text, items = error.text, error.items
    noise(n)
    return text + items[0]


def replaced(n: int) -> str:
    error = Trouble(fresh(n), [fresh(n + 1)])
    text = error.text
    try:
        try:
            raise error
        except Trouble:
            raise ValueError(fresh(n + 5)) from None
    except ValueError as other:
        noise(n)
        return text + "/" + str(other)


def again(n: int) -> str:
    text = "nothing"
    try:
        try:
            raise Trouble(fresh(n), [fresh(n + 7)])
        except Trouble as error:
            text = error.items[0]
            raise
    except Trouble:
        noise(n)
    return text


def throw(error: Trouble) -> None:
    raise error


def by_call(n: int) -> str:
    error = Trouble(fresh(n), [fresh(n + 3)])
    text, items = error.text, error.items
    try:
        throw(error)
    except Trouble:
        noise(n)
    return text + items[0]


def out_of(box: Box) -> None:
    error = box.trouble
    box.trouble = None
    if error is not None:
        raise error


def from_box(box: Box, n: int) -> str:
    error = box.trouble
    if error is None:
        return box.name
    items = error.items
    text = items[0]
    try:
        out_of(box)
    except Trouble:
        noise(n)
    return text + str(len(items)) + items[-1]


def number(text: str) -> int:
    try:
        return int(text)
    except ValueError:
        return -1


def look(known: dict[str, list[str]], words: list[str]) -> str:
    result = ""
    for word in words:
        try:
            items = known[word]
            result += items[number(items[0]) + 1]
        except KeyError:
            result += "?" + word
        except IndexError:
            result += "!" + word
        noise(len(result))
        result += word[-1]
    return result


def messages(words: list[str]) -> list[str]:
    found: list[str] = []
    for word in words:
        try:
            found.append(str(int(word)))
        except ValueError as error:
            text = str(error)
            noise(len(word))
            found.append(text + word)
    return found


def last(words: list[str]) -> str:
    try:
        word = words.pop()
        noise(3)
        return word + str(number(word))
    except IndexError:
        return "empty"


def finally_(n: int, words: list[str]) -> str:
    word = words[0]
    try:
        try:
            if n % 2:
                raise Trouble(word, words)
            words.clear()
            return word + words[n]
        finally:
            words.append(fresh(n))
            noise(n)
    except (Trouble, IndexError):
        noise(n)
        return word + str(len(words))


for i in range(4):
    print(own(i), own_of_others(i), handled(i), replaced(i), again(i), by_call(i), sep=" | ")
    box = Box(Trouble(fresh(i), [fresh(i + 1), fresh(i + 2)]))
    print(from_box(box, i), from_box(box, i), finally_(i, [fresh(9), fresh(8)]), sep=" | ")
words = [fresh(i) for i in range(3)] + [str(i) + "x"[: i % 2] for i in range(4)]
print(look({fresh(1): ["1", "a", "b"], fresh(2): ["4"], "2": ["x", fresh(4)]}, words))
print(messages(words), [last(words) for _ in range(9)], words)
