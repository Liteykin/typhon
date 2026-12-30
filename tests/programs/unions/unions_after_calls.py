"""What is known about a value stays known if nothing that runs can change it."""


class Counter:
    def __init__(self) -> None:
        self.state: int | str = 0
        self.log: list[int] = []

    def note(self) -> int:
        self.log.append(len(self.log))
        return len(self.log)

    def reset(self) -> None:
        self.state = "none"

    def __len__(self) -> int:
        return self.note()

    @property
    def size(self) -> int:
        return self.note()


def work(counter: Counter) -> int:
    if not isinstance(counter.state, int):
        return -1
    total = counter.state + counter.note()
    for i in range(3):
        total += counter.state + len(counter) + counter.size
        print(f"{i} {counter.state + 1}", [counter.state + x for x in range(counter.note() % 3)])
    if counter.size > 2 and counter.state < 5:
        total += counter.state
    try:
        total += counter.state + counter.log[99]
    except IndexError:
        total += counter.state
    finally:
        counter.note()
    return total + counter.state


counter = Counter()
print(work(counter))
counter.state = 7
print(work(counter))
counter.reset()
print(work(counter))


def sometimes(set_it: bool) -> None:
    value: int | str = 1
    if set_it and (value := "text"):
        print("set")
    print(value, isinstance(value, str))
    other: int | str = 5
    print([(str(other), (other := "x" * n)) for n in range(3)], other)


sometimes(False)
sometimes(True)
