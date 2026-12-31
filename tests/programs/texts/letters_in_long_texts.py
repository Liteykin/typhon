"""Changing the case of long texts, and asking for the kind of their letters. Letters with one to four
bytes stand next to each other there, and some of them become longer, shorter, or several."""

PARTS = [
    "a", "B", "word", "Two words, ", " ", "'", "7", "_",
    "é", "Straße", "ŉ", "İ", "ı", "ǆ", "ǅ", "Ǆ", "ÿ", "µ", "ª",
    "Σ", "σ", "ς", "ΐ", "γράμμα", "ΌΛΟΣ", "ΑΣ.", "ж", "ПРИВЕТ", "\u0301", "\u00ad",
    "ﬃ", "K", "Å", "ẞ", "ᾳ", "ᾼ", "Ⱥ", "ⱥ", "Ɐ", "Ა", "ა", "中文", "가", "\u2028",
    "𐐀", "𐐨", "𝐀", "😀", "\x00",
]  # fmt: skip


def number_of(text: str) -> int:
    number = len(text)
    for letter in text:
        number = (number * 31 + ord(letter)) % 1000003
    return number


def facts(text: str) -> int:
    number = 0
    for changed in [
        text.upper(),
        text.lower(),
        text.title(),
        text.casefold(),
        text.swapcase(),
        text.capitalize(),
        repr(text),
    ]:
        number = (number * 7 + number_of(changed)) % 1000000007
    for flag in [
        text.isalnum(),
        text.isalpha(),
        text.isdecimal(),
        text.isdigit(),
        text.isidentifier(),
        text.islower(),
        text.isnumeric(),
        text.isprintable(),
        text.isspace(),
        text.istitle(),
        text.isupper(),
    ]:
        number = (number * 2 + flag) % 1000000007
    return number


def mixed() -> None:
    state, total = 1, 0
    for turn in range(1500):
        parts: list[str] = []
        for _ in range(turn % 50):
            state = (state * 1103515245 + 12345) % 2147483648
            parts.append(PARTS[(state >> 16) % len(PARTS)])
        total = (total * 5 + facts("".join(parts))) % 1000000007
        if turn % 100 == 99:
            print(turn, total)


def alike() -> None:
    """The same letter many times, with others before it, so that it starts everywhere."""
    for part in PARTS:
        total = 0
        for times in range(1, 130, 3):
            total = (total * 5 + facts("x" * (times % 9) + part * times)) % 1000000007
        print(ascii(part), total)


def one_kind() -> None:
    small, large = "αβγδж" * 30, "ΑΒΓΔЖ" * 30
    for text in [small, large, small + "Α", large + "α", small + "1", large + " ", small + "ǅ", "1 2", "", "中文" * 40]:
        print(text.islower(), text.isupper(), text.istitle(), text.isalpha(), text.isalnum(), text.isidentifier())
    print(small.upper() == large, large.lower() == small, large.casefold() == small, small.swapcase() == large)
    for text in ["Αβγ Δεζ", "Αβγ δεζ", "ǅa Bc", "Ab Cd" * 9, "Ab cD" * 9, "É É", "ÉÉ", "Aé1É 中A"]:
        print(text.istitle(), text.title().istitle(), end=" ")
    print()


def short_ones() -> None:
    """A short text is compared with another one as a whole, with what comes after its letters."""
    counts: dict[str, int] = {}
    for word in "É é Éa éA K k K İ i̇ Ä ä ẞ ß ss SS Σ σ ΑΣ ας ασ ﬁ fi FI ŉ ʼn ʼN".split():
        for changed in [word.lower(), word.upper(), word.casefold(), word.title(), word.swapcase()]:
            counts[changed] = counts.get(changed, 0) + 1
    print(counts)
    print("K".lower() == "k", "ﬁ".upper() == "FI", "ẞ".casefold() == "ss", "ŉ".upper() == "ʼN")


mixed()
alike()
one_kind()
short_ones()
