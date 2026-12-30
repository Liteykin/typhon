"""`secrets` and `SystemRandom`, of which only the limits and lengths are known."""

import random
import secrets

print(
    all(0 <= secrets.randbelow(7) < 7 for _ in range(100)),
    secrets.choice([4]),
    len(secrets.token_hex(5)),
    len(secrets.token_bytes()),
)
print(len(secrets.token_urlsafe(16)), secrets.compare_digest("a", "a"), secrets.compare_digest(b"a", b"b"))
print(len({secrets.randbits(60) for _ in range(50)}))
alphabet = "abc"
print(len("".join(secrets.choice(alphabet) for i in range(10))))
r = random.SystemRandom()
print(0 <= r.random() < 1, r.choice("a"), 1 <= r.randint(1, 3) <= 3, r.seed(4), len(r.sample(range(10), 3)))
items = [1, 2, 3]
r.shuffle(items)
print(sorted(items))
try:
    secrets.randbelow(0)
except ValueError as e:
    print(e)
