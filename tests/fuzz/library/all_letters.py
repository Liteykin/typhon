"""All letters of Unicode, and random texts in their normal forms."""

import random
import sys
import unicodedata

seed = int(sys.argv[1])
random.seed(seed)
old = unicodedata.ucd_3_2_0
for code in range(seed * 16384, min(seed * 16384 + 16384, 0x110000)):
    if 0xD800 <= code < 0xE000:
        continue
    c = chr(code)
    print(hex(code), unicodedata.category(c), unicodedata.bidirectional(c), unicodedata.combining(c), end=" ")
    print(unicodedata.east_asian_width(c), unicodedata.mirrored(c), unicodedata.decomposition(c), end=" ")
    print(unicodedata.numeric(c, None), unicodedata.digit(c, None), unicodedata.decimal(c, None), end=" ")
    name = unicodedata.name(c, "")
    print(name, unicodedata.block(c), unicodedata.grapheme_cluster_break(c), unicodedata.indic_conjunct_break(c), end=" ")
    print(unicodedata.extended_pictographic(c), unicodedata.isxidstart(c), unicodedata.isxidcontinue(c))
    if name and code % 7 == 0 and unicodedata.lookup(name) != c:
        print("another letter")
    print(old.category(c), old.bidirectional(c), old.east_asian_width(c), old.mirrored(c), old.combining(c), end=" ")
    print(old.numeric(c, None), old.digit(c, None), old.decimal(c, None), old.name(c, ""), old.decomposition(c))
    if code % 3 == 0 or unicodedata.decomposition(c):
        for form in ("NFC", "NFD", "NFKC", "NFKD"):
            print(ascii(unicodedata.normalize(form, c)), ascii(old.normalize(form, c)), end=" ")
        print()
marks = [chr(code) for code in range(0x110000) if not 0xD800 <= code < 0xE000 and unicodedata.combining(chr(code))]
parts = [
    chr(code) for code in range(0x110000) if not 0xD800 <= code < 0xE000
    and (unicodedata.decomposition(chr(code)) or unicodedata.grapheme_cluster_break(chr(code)) != "Other")
]
for _ in range(3000):
    text = "".join([
        random.choice(random.choice([marks, parts, parts, ["a", "e", "\u1100", "\u1161", "\u11a8", "\u0915", "\u094d"]]))
        for _ in range(random.randrange(7))
    ])
    for form in ("NFC", "NFD", "NFKC", "NFKD"):
        print(ascii(unicodedata.normalize(form, text)), unicodedata.is_normalized(form, text), end=" ")
        print(ascii(old.normalize(form, text)), end=" ")
    print([(part.start, part.end) for part in unicodedata.iter_graphemes(text)])
