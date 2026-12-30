"""The ciphers of Caesar and Vigenère, and a way to break the first."""

import sys

ALPHABET = "abcdefghijklmnopqrstuvwxyz"
FREQUENT = "etaoinshrdlu"


def shift_letter(c, by):
    if c.isupper():
        return shift_letter(c.lower(), by).upper()
    if c not in ALPHABET:
        return c
    return ALPHABET[(ALPHABET.index(c) + by) % 26]


def encrypt(text, key):
    return "".join(shift_letter(c, key) for c in text)


def decrypt(text, key):
    return encrypt(text, -key)


def score(text):
    return sum(text.lower().count(c) for c in FREQUENT)


def crack(text):
    options = [(score(decrypt(text, key)), key) for key in range(26)]
    best = max(options)
    return best[1], decrypt(text, best[1])


def vigenere(text, word, sign=1):
    out = []
    i = 0
    for c in text:
        if c.lower() in ALPHABET:
            by = ALPHABET.index(word[i % len(word)].lower())
            out.append(shift_letter(c, sign * by))
            i += 1
        else:
            out.append(c)
    return "".join(out)


def rot13(text):
    table = {c: encrypt(c, 13) for c in ALPHABET + ALPHABET.upper()}
    return "".join(table.get(c, c) for c in text)


secret = encrypt("Attack the eastern entrance at noon, not later!", 7)
print(secret)
print(crack(secret))
hidden = vigenere("Hello, World", "Key")
print(hidden, vigenere(hidden, "Key", sign=-1), rot13("Uryyb"))
if len(sys.argv) > 2:
    print(encrypt(sys.argv[1], int(sys.argv[2])))
