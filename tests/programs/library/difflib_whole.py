"""Everything in `difflib`, for random changes of a text."""

import difflib
import random
from difflib import (
    IS_CHARACTER_JUNK, IS_LINE_JUNK, Differ, SequenceMatcher, context_diff, get_close_matches, ndiff, restore,
    unified_diff,
)


def lines(seed: random.Random, count: int) -> list[str]:
    words = ["alpha", "beta", "gamma", "", "  delta", "x = 1", "y = 2\t", "# note"]
    return [" ".join(seed.choices(words, k=seed.randint(0, 3))) + "\n" for _ in range(count)]


def changed(seed: random.Random, text: list[str]) -> list[str]:
    out: list[str] = []
    for line in text:
        what = seed.randint(0, 9)
        if what == 0:
            continue
        if what == 1:
            out.append("new line\n")
        if what == 2 and len(line) > 3:
            line = line[:2] + "Q" + line[3:]
        out.append(line)
    return out


def main() -> None:
    match = SequenceMatcher(None, "private Thread currentThread;", "private volatile Thread currentThread;")
    print(round(match.ratio(), 3), match.quick_ratio(), match.real_quick_ratio())
    for block in match.get_matching_blocks():
        print(block, block.a, block.b, block.size)
    for tag, i1, i2, j1, j2 in SequenceMatcher(None, "qabxcd", "abycdf").get_opcodes():
        print(f"{tag:7} a[{i1}:{i2}] b[{j1}:{j2}]")
    print(SequenceMatcher(lambda x: x == " ", " abcd", "abcd abcd").find_longest_match(0, 5, 0, 9))
    print(SequenceMatcher(None, [1, 2, 3, 4], [2, 3, 5, 4]).get_opcodes(), SequenceMatcher(None, "", "").ratio())
    print(get_close_matches("appel", ["ape", "apple", "peach", "puppy"]), get_close_matches("ape", ["a", "b"], n=1))
    print("".join(ndiff("one\ntwo\nthree\n".splitlines(keepends=True), "ore\ntree\nemu\n".splitlines(keepends=True))))
    print(IS_LINE_JUNK("  # \n"), IS_LINE_JUNK("x"), IS_CHARACTER_JUNK(" "), IS_CHARACTER_JUNK("a"))
    seed = random.Random(5)
    total = 0
    for count in range(60):
        a = lines(seed, count)
        b = changed(seed, a)
        for text in (list(ndiff(a, b)), list(Differ().compare(a, b)), list(unified_diff(a, b, "old", "new", "1", "2")),
                     list(context_diff(a, b, "old", "new", n=1)), list(unified_diff(a, b, n=0, lineterm=""))):
            shown = "".join(text)
            total += len(shown)
            if count < 14 or count == 59:
                print(shown)
        delta = list(ndiff(a, b))
        assert list(restore(delta, 1)) == a and list(restore(delta, 2)) == b
    for wrong in (lambda: get_close_matches("a", ["a"], n=0), lambda: get_close_matches("a", ["a"], cutoff=1.5), lambda: list(restore(["- a"], 3))):
        try:
            print(wrong())
        except ValueError as error:
            print(error)
    print(total)
    letters = "".join(seed.choices("ab cdefgh", k=300))
    other = "".join(seed.choices("ab cdefgh", k=280))
    for auto in (True, False):
        both = SequenceMatcher(None, letters, other, auto)
        print(both.ratio(), both.quick_ratio(), len(both.get_opcodes()), sorted(both.bpopular), len(both.b2j))


main()


def almost_the_same() -> None:
    matcher = difflib.SequenceMatcher(None, "abxcd", "abcd")
    print(matcher.get_opcodes() == matcher.get_opcodes(), matcher.get_opcodes() is matcher.get_opcodes())
    before = ["one\n", "  the same line here\n", "two\n", "three and more\n"]
    after = ["ones\n", "x\n", "  the same line here\n", "three and mores\n"]
    print("".join(difflib.ndiff(before, after)))
    print(
        "".join(difflib.ndiff(["aaaa bbbb cccc\n", "same\n"], ["zzz\n", "aaaa bbbb cccd\n", "aaaa bbbb cccc\n", "yyy\n"])),
    )


almost_the_same()
