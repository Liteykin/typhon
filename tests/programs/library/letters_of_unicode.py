"""What the module unicodedata knows about letters: properties, numbers, names and normal forms."""

import sys
import unicodedata
from typing import Callable

n = len(sys.argv)


def said(of: Callable[[], object]) -> str:
    try:
        return ascii(of())
    except (KeyError, TypeError, ValueError) as error:
        return f"{type(error).__name__}: {error}"


print(unicodedata.unidata_version, unicodedata.ucd_3_2_0.unidata_version)
letters = "aZ5 _\n\x00é½²Ⅷ٣ǅß中각\u0301\u200d\U0001f600\U0001f1e9(«\u2028\u00a0\u0660\u0e01\ufb01\u1e9b\U000e0101\ud7ff\uffff"
for letter in letters:
    print(ascii(letter), unicodedata.category(letter), unicodedata.bidirectional(letter), unicodedata.combining(letter), end=" ")
    print(unicodedata.east_asian_width(letter), unicodedata.mirrored(letter), unicodedata.decomposition(letter), end=" ")
    print(unicodedata.numeric(letter, None), unicodedata.digit(letter, -1), unicodedata.decimal(letter, "none"), end=" ")
    print(unicodedata.name(letter, "?"), unicodedata.block(letter), unicodedata.grapheme_cluster_break(letter), end=" ")
    print(unicodedata.indic_conjunct_break(letter), unicodedata.extended_pictographic(letter), end=" ")
    print(unicodedata.isxidstart(letter), unicodedata.isxidcontinue(letter))
    old = unicodedata.ucd_3_2_0
    print(old.category(letter), old.bidirectional(letter), old.name(letter, "-"), old.numeric(letter, None), old.mirrored(letter))
for text in ("", "ab" * n):
    print(said(lambda: unicodedata.category(text)), said(lambda: unicodedata.numeric(text)), said(lambda: unicodedata.name(text)))
print(said(lambda: unicodedata.numeric("a" * n)), said(lambda: unicodedata.digit("½"[:n])), said(lambda: unicodedata.decimal("²"[:n])))
print(said(lambda: unicodedata.name("\n" * n)))
for name in (
    "LATIN SMALL LETTER A", "latin small letter e with acute", "no", "", "x" * 300, "LATIN SMALL LETTER GHA", "LF",
    "CJK UNIFIED IDEOGRAPH-4E00", "CJK UNIFIED IDEOGRAPH-04E00", "HANGUL SYLLABLE GAG", "HANGUL SYLLABLE A", "NULL",
    "GRINNING FACE", "TAMIL SYLLABLE LII", "LATIN  SMALL LETTER A", "SNOWMAN",
):
    print(name[:30], said(lambda: unicodedata.lookup(name)))
text = "e\u0301 \u00e9 \ufb01 \uac01 \u1100\u1161\u11a8 \u1e9b\u0323 \u0344 \u2126 \uff21 q\u0307\u0323 \u0958 \u00bd" * n
for form in ("NFC", "NFD", "NFKC", "NFKD"):
    print(form, ascii(unicodedata.normalize(form, text)), unicodedata.is_normalized(form, text), unicodedata.is_normalized(form, "a"))
print(said(lambda: unicodedata.normalize("nfc", "a")))
for text in ("ab", "e\u0301x\r\n", "\U0001f1e9\U0001f1ea\U0001f1eb", "\U0001f468\u200d\U0001f469\u200d\U0001f466!", "\u0915\u094d\u0937", ""):
    print([(ascii(str(part)), part.start, part.end) for part in unicodedata.iter_graphemes(text)])
print(list(unicodedata.iter_graphemes("abcde", 1, -1)), [str(part) for part in unicodedata.iter_graphemes("abc", -2)])
