"""Lists whose items are known where a function is called with them again and again. The function
may count on them only if nobody changes such a list in the meantime.
"""

from dataclasses import dataclass


@dataclass
class Body:
    x: float
    speed: float
    hits: int = 0


def move(bodies: list[Body], time: float) -> None:
    for i in range(len(bodies)):
        a = bodies[i]
        for j in range(i + 1, len(bodies)):
            b = bodies[j]
            far = a.x - b.x
            a.speed -= far * time
            b.speed += far * time
        a.hits += 1
    for body in bodies:
        body.x += body.speed * time


def seen(bodies: list[Body]) -> str:
    return " ".join(f"{b.x:.6f}/{b.speed:.6f}/{b.hits}" for b in bodies)


def plain() -> None:
    bodies = [Body(0.0, 0.5), Body(3.0, -1.0), Body(-2.0, 0.0)]
    for _ in range(50):
        move(bodies, 0.01)
    print(seen(bodies))


def one_twice() -> None:
    a, b = Body(1.0, 2.0), Body(2.0, 0.0)
    bodies = [a, b, a]
    for _ in range(50):
        move(bodies, 0.01)
    print(seen(bodies), a.hits)


def seen_from_outside() -> None:
    a = Body(1.0, 0.0)
    b = a
    bodies = [a, Body(2.0, 0.0)]
    for _ in range(3):
        b.x += 1.0
        move(bodies, 0.5)
        print(b.x, a.speed, bodies[0].hits)


# Everything below changes a list between two calls.


def swap(bodies: list[Body]) -> None:
    bodies[0], bodies[1] = bodies[1], bodies[0]


def swapped() -> None:
    bodies = [Body(1.0, 0.0), Body(2.0, 0.0), Body(4.0, 0.0)]
    for _ in range(3):
        move(bodies, 0.5)
        swap(bodies)
    print(seen(bodies))


def set_here() -> None:
    bodies = [Body(1.0, 0.0), Body(2.0, 0.0)]
    for i in range(4):
        move(bodies, 0.5)
        bodies[i % 2] = Body(float(i), 1.0)
    print(seen(bodies))


def longer_here() -> None:
    bodies = [Body(1.0, 0.0), Body(2.0, 0.0)]
    for i in range(3):
        move(bodies, 0.5)
        bodies.append(Body(float(i), 1.0))
    print(seen(bodies))


def shorter_here() -> None:
    bodies = [Body(1.0, 0.0), Body(2.0, 0.0), Body(3.0, 0.0)]
    while bodies:
        move(bodies, 0.5)
        print(bodies.pop().x, end=" ")
    print()


class Holder:
    def __init__(self, bodies: list[Body]) -> None:
        self.bodies = bodies

    def add(self) -> None:
        self.bodies.append(Body(9.0, 0.0))


def known_to_another() -> None:
    bodies = [Body(1.0, 0.0), Body(2.0, 0.0)]
    holder = Holder(bodies)
    for _ in range(3):
        move(bodies, 0.5)
        holder.add()
    print(seen(bodies))


def reversed_here() -> None:
    bodies = [Body(1.0, 0.0), Body(2.0, 5.0), Body(7.0, 0.0)]
    for _ in range(3):
        move(bodies, 0.5)
        bodies.reverse()
    print(seen(bodies))


kept: list[Body] = []


def total(bodies: list[Body]) -> float:
    global kept
    kept = bodies
    result = 0.0
    for body in bodies:
        result += body.x
    return result


def kept_outside() -> None:
    bodies = [Body(1.0, 0.0), Body(2.0, 0.0)]
    for _ in range(3):
        print(total(bodies), end=" ")
        kept.append(Body(10.0, 0.0))
    print()


# A list that a function makes itself is another one.
def spread(bodies: list[Body]) -> float:
    others = [Body(b.x * 2.0, 0.0) for b in bodies]
    others.append(Body(1.0, 0.0))
    others[0] = Body(100.0, 0.0)
    result = 0.0
    for i in range(len(bodies)):
        result += bodies[i].x + others[i].x
    return result + len(others)


def makes_others() -> None:
    bodies = [Body(1.0, 0.0), Body(2.0, 0.0), Body(3.0, 0.0)]
    result = 0.0
    for _ in range(4):
        result += spread(bodies)
        bodies[0].x += 1.0
    print(result)


# A method that `in` asks changes the list.
class Sly:
    def __init__(self, value: int) -> None:
        self.value = value

    def __eq__(self, other: object) -> bool:
        kept.append(Body(100.0, 0.0))
        return isinstance(other, Sly) and self.value == other.value


def changed_by_a_question() -> None:
    bodies = [Body(1.0, 0.0), Body(2.0, 0.0)]
    others = [Sly(7), Sly(8)]
    for _ in range(3):
        print(total(bodies), Sly(8) in others, end=" ")
    print(len(bodies))


# Numbers, and a sum that needs more than 64 bits, so that the wide version goes on with the list.
def weigh(weights: list[int], start: int) -> int:
    result = start
    for i in range(len(weights)):
        result += weights[i] * (i + 1)
    return result


def numbers() -> None:
    weights = [3, 1, 4, 1, 5]
    result = 0
    for i in range(10):
        result += weigh(weights, i)
    print(result)
    large = [2**62, 5, 2**62, 2**61]
    for i in range(3):
        print(weigh(large, i), end=" ")
    print()


def in_order(low: list[float], high: list[float]) -> float:
    result = 0.0
    for i in range(len(low)):
        result = result * 2.0 + high[i] - low[i]
    return result


def two_lists() -> None:
    low, high = [1.0, 2.0, 3.0], [10.0, 20.0, 30.0]
    print([in_order(low, high) for _ in range(2)], [in_order(low, low) for _ in range(2)])
    for _ in range(2):
        print(in_order(low, high), in_order(high, low), in_order(high, high), end=" ")
    print()


# Only a number of more than 64 bits gets to where this changes the list.
def rarely(count: int, items: list[int]) -> int:
    if count * 3 > 9223372036854775807:
        items[1] = 1000
        return 1
    return count * 3


def seldom_changed() -> None:
    items, count = [1, 2, 3], 2**59
    for i in range(6):
        print(weigh(items, 0), end=" ")
        count = rarely(count, items)
    print(count)


def with_none(bodies: list[Body | None]) -> int:
    count = 0
    for i in range(len(bodies)):
        body = bodies[i]
        if body is None:
            count += 100
        else:
            count += body.hits
            body.hits += 1
    return count


def some_missing() -> None:
    bodies: list[Body | None] = [Body(1.0, 1.0), None, Body(2.0, 2.0)]
    print([with_none(bodies) for _ in range(3)])
    for _ in range(3):
        print(with_none(bodies), end=" ")
    print()


# A function that handles errors always stays a function of its own.
def pull(bodies: list[Body], time: float) -> float:
    total = 0.0
    try:
        for i in range(len(bodies)):
            for j in range(i + 1, len(bodies)):
                far = bodies[i].x - bodies[j].x
                bodies[i].speed -= far * time
                bodies[j].speed += far * time
                total += 1.0 / far
        for body in bodies:
            body.x += body.speed * time
            body.hits += 1
    except ZeroDivisionError:
        total = -1.0
    return total


def careful_change(bodies: list[Body], how: int) -> None:
    try:
        if how == 1:
            bodies[0] = Body(5.0, 0.0)
        elif how == 2:
            bodies.append(Body(float(int("6")), 0.0))
        elif how == 3:
            careful_change(bodies, 1)
    except ValueError:
        print("no number")


def pulled() -> None:
    bodies = [Body(1.0, 0.0), Body(2.5, 0.0), Body(4.0, 1.0)]
    result = 0.0
    for _ in range(20):
        result += pull(bodies, 0.01)
    print(result, seen(bodies))
    equal = [Body(1.0, 0.0), Body(1.0, 0.0)]
    for _ in range(3):
        print(pull(equal, 0.5), end=" ")
    print(seen(equal))
    for how in range(4):
        changed = [Body(1.0, 0.0), Body(2.5, 0.0), Body(4.0, 1.0)]
        for _ in range(3):
            result = pull(changed, 0.01)
            careful_change(changed, how)
        print(result, seen(changed))
    changed = [Body(1.0, 0.0), Body(2.5, 0.0)]
    for i in range(3):
        print(pull(changed, 0.01), end=" ")
        if i == 1:
            changed[1] = Body(20.0, 0.0)
    print(seen(changed))


# The sum in here can need more than 64 bits, and then its wide version goes on with the list.
def careful_weigh(weights: list[int], start: int) -> int:
    result = start
    try:
        for i in range(len(weights)):
            result += weights[i] * (i + 1)
            if result == 77:
                result += int("1")
    except ValueError:
        return -1
    return result


def careful_rarely(count: int, items: list[int]) -> int:
    try:
        if count * 3 > 9223372036854775807:
            items[1] = int("1000")
            return 1
    except ValueError:
        return 0
    return count * 3


def weighed() -> None:
    items, count = [1, 2, 3], 2**59
    for i in range(6):
        print(careful_weigh(items, i), end=" ")
        count = careful_rarely(count, items)
    print(count)
    large = [2**62, 5, 2**62, 2**61]
    for i in range(3):
        print(careful_weigh(large, i), end=" ")
    print()


pulled()
weighed()
for test in [plain, one_twice, seen_from_outside, swapped, set_here, longer_here, shorter_here]:
    test()
known_to_another()
reversed_here()
kept_outside()
makes_others()
changed_by_a_question()
numbers()
two_lists()
seldom_changed()
some_missing()
