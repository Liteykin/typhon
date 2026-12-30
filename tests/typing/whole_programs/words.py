"""Counts the words of a file that is named on the command line, or of a text."""

import sys


STOP = {"the", "a", "of"}


def read(path):
    with open(path) as f:
        return f.read()


def count_words(text, stop=STOP, minimum=2):
    counts = {}
    for raw in text.lower().split():
        word = raw.strip(".,;:!?()\"'")
        if len(word) < minimum or word in stop:
            continue
        counts[word] = counts.get(word, 0) + 1
    return counts


def top(counts, n=5):
    return sorted(counts.items(), key=lambda pair: (-pair[1], pair[0]))[:n]


def histogram(pairs, width=20):
    most = max(count for _, count in pairs)
    for word, count in pairs:
        bar = "#" * int(width * count / most)
        yield f"{word:<10} {bar} {count}"


def main(argv=None):
    if argv is None:
        argv = sys.argv[1:]
    if argv:
        try:
            text = read(argv[0])
        except FileNotFoundError:
            print("no such file:", argv[0], file=sys.stderr)
            return 1
    else:
        text = "The cat and the dog. The dog and a bird; the bird sings, and sings of a cat and dog."
    counts = count_words(text)
    for line in histogram(top(counts)):
        print(line)
    total = sum(counts.values())
    print("{} words, {} different, {:.1%} are the first".format(total, len(counts), top(counts, 1)[0][1] / total))
    return 0


if __name__ == "__main__":
    sys.exit(main())
