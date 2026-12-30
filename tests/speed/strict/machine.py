"""A small interpreter: a chain of comparisons for each step, and a stack in a list."""

PUSH, ADD, MUL, LESS, JUMP_IF, LOAD, STORE, STOP = 0, 1, 2, 3, 4, 5, 6, 7


def run(code: list[tuple[int, int]], count: int) -> int:
    stack: list[int] = []
    places = [0, 0, count]
    at = 0
    while True:
        assert 0 <= at < len(code)
        op, value = code[at]
        at += 1
        if op == PUSH:
            stack.append(value)
        elif op == ADD:
            assert len(stack) > 1
            right, left = stack.pop(), stack[-1]
            assert -1_000_000_000_000 <= right <= 1_000_000_000_000 and -1_000_000_000_000 <= left <= 1_000_000_000_000
            stack[-1] = left + right
        elif op == MUL:
            assert len(stack) > 1
            right, left = stack.pop(), stack[-1]
            assert -1_000_000_000 <= right <= 1_000_000_000 and -1_000_000_000 <= left <= 1_000_000_000
            stack[-1] = left * right % 1_000_003
        elif op == LESS:
            assert len(stack) > 1
            right = stack.pop()
            stack[-1] = 1 if stack[-1] < right else 0
        elif op == JUMP_IF:
            assert stack
            if stack.pop() != 0:
                at = value
        elif op == LOAD:
            assert 0 <= value < len(places)
            stack.append(places[value])
        elif op == STORE:
            assert stack and 0 <= value < len(places)
            places[value] = stack.pop()
        else:
            return places[1]


code = [
    (LOAD, 1), (PUSH, 3), (MUL, 0), (LOAD, 0), (ADD, 0), (STORE, 1),
    (LOAD, 0), (PUSH, 1), (ADD, 0), (STORE, 0),
    (LOAD, 0), (LOAD, 2), (LESS, 0), (JUMP_IF, 0), (STOP, 0),
]  # fmt: skip
print(run(code, 2_000_000))
