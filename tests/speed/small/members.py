"""What two sets have in common, and whether a number is in them."""


def main() -> None:
    a = {i * 3 for i in range(50_000)}
    b = {i * 5 for i in range(50_000)}
    total = 0
    for _ in range(10):
        total += len(a & b) + len(a | b) + len(a - b)
        for i in range(100_000):
            if i in a and i not in b:
                total += 1
    print(total)


main()
