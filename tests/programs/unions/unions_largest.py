"""Numbers of an `int | float` next to plain ones: `min`, `max`, and everything else that takes both."""


def u(x: int | float) -> int | float:
    return x


print(min(1e-5, u(1)), max(1e-5, u(1)), min(u(1), 1e-5), max(u(1), 1e-5), min(1, u(1.5)), max(1, u(1.5)))
print(min(u(3), u(2.5)), max(u(3), u(2.5)), min(u(1), u(1.0)), min(u(1.0), u(1)), max(2, u(2.0)), max(u(2.0), 2, u(2)))
print(min([u(3), u(2.5)]), max([u(3), 2.5, 4]), min(1, 2, u(0.5), 0))
xs: list[int | float] = [3, 2.5, 7]
print(min(xs), max(xs), min(*xs), max(1.5, *xs), max(8, *xs), sorted(xs), min(xs, default=0), min(xs, default=0.5))
print(1.5 if xs else u(1), u(1) if xs else 1.5, xs[0] or 2.5, 0 or xs[1], (u(1) and 2.5), (0.5 and u(2)))
for v in [u(1), 2.5]:
    print(v)
print({1: u(1), 2: 2.5}, {u(1), 2.5}, (u(1), 2.5), [2.5, u(1)], [u(1), 2])
print(u(1) + 0.5, 0.5 * u(3), u(2) ** 2, 2 ** u(0.5), u(7) // 2, u(7) % 2.5, -u(3), abs(u(-3)), round(u(2.5)))
