"""A reused object can have several children with shared owners and different lifetimes."""


class Item:
    def __init__(self, value: int):
        self.value = value


class Group:
    def __init__(self, item: Item, words: list[str], title: str):
        self.item = item
        self.words = words
        self.title = title


def make(n: int) -> Group:
    title = str(n) + "日"
    words = [title, str(n + 1)]
    return Group(Item(n), words, title)


def collect(n: int) -> int:
    saved: list[str] = []
    total = 0
    for i in range(n):
        group = make(i)
        if i % 3 == 0:
            saved.append(group.words[0])
        total += group.item.value + ord(group.title[-1])
    return total + sum(len(word) for word in saved)


print(collect(500), collect(1000))

first = Item(3)
second = Item(5)
for i in range(50):
    first.value += second.value
    second.value = i - 1
print(first.value, second.value)
