"""Makes and sorts many texts."""


def names(count: int) -> list[str]:
    state = 42
    out: list[str] = []
    for _ in range(count):
        state = (state * 1_103_515_245 + 12_345) % 2_147_483_648
        out.append("user" + str(state))
    return out


people = names(200_000)
total = 0
for _ in range(5):
    found = sorted(people)
    assert len(found) > 1000
    total += len(found[1000])
print(total, 1 if "user5" in people else 0)
