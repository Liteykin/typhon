"""Counts words in a dictionary."""


def main() -> None:
    words = [f"w{i * 7919 % 5003}" for i in range(20000)]
    counts: dict[str, int] = {}
    for _ in range(60):
        for word in words:
            before = counts.get(word, 0)
            assert 0 <= before <= 1_000_000_000
            counts[word] = before + 1
    total = 0
    for times in counts.values():
        assert 0 <= times <= 1_000_000
        total += times
    print(len(counts), counts.get("w1", 0), total)


main()
