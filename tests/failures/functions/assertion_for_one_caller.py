"""Most calls keep a promise that an `assert` asks for. The last one doesn't."""
def share(whole: int, parts: int) -> int:
    assert 1 <= parts <= 100, "that many parts"
    return whole // parts


def total(items: list[int]) -> int:
    result = 0
    for item in items:
        assert 0 <= item <= 1000
        result += item
    return result


print(share(10, 2), share(1000, 100))
numbers = [1, 2, 3]
print(total(numbers))
numbers.append(1000)
print(total(numbers))
try:
    print(total([5, -1]))
except AssertionError as error:
    print("no", error)
for parts in (3, 2, 1, 0):
    print(share(6, parts))
