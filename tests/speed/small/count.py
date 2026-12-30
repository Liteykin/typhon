"""Counts words in a dictionary."""


def main() -> None:
    words = [f"w{i * 7919 % 5003}" for i in range(20000)]
    counts: dict[str, int] = {}
    for _ in range(60):
        for word in words:
            counts[word] = counts.get(word, 0) + 1
    print(len(counts), counts["w1"], sum(counts.values()))


main()
