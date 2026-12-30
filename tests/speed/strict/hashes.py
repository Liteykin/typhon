"""Hashes and random numbers: masks, shifts and products that nearly fill a register."""


def fnv(text: str) -> int:
    value = 2_166_136_261
    for letter in text:
        value = ((value ^ ord(letter)) * 16_777_619) & 0xFFFF_FFFF
    return value


def mix(state: int) -> int:
    assert -1_000_000_000_000_000 <= state <= 1_000_000_000_000_000
    state ^= (state << 13) & 0xFFFF_FFFF
    state ^= state >> 17
    state ^= (state << 5) & 0xFFFF_FFFF
    return state


text = "the quick brown fox jumps over the lazy dog" * 100
total = 0
for i in range(500):
    total ^= fnv(text) + i
state = 2_463_534_242
for _ in range(20_000_000):
    state = mix(state)
    assert total <= 1_000_000_000_000
    total += state & 7
print(total, state)
