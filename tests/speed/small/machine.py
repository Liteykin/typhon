"""A small interpreter: a chain of comparisons for each step, and a stack in a list."""

PUSH, ADD, MUL, LESS, JUMP_IF, LOAD, STORE, STOP = 0, 1, 2, 3, 4, 5, 6, 7


def run(code: list[tuple[int, int]], count: int) -> int:
    stack: list[int] = []
    places = [0, 0, count]
    at = 0
    while True:
        op, value = code[at]
        at += 1
        if op == PUSH:
            stack.append(value)
        elif op == ADD:
            right = stack.pop()
            stack[-1] += right
        elif op == MUL:
            right = stack.pop()
            stack[-1] = stack[-1] * right % 1_000_003
        elif op == LESS:
            right = stack.pop()
            stack[-1] = 1 if stack[-1] < right else 0
        elif op == JUMP_IF:
            if stack.pop() != 0:
                at = value
        elif op == LOAD:
            stack.append(places[value])
        elif op == STORE:
            places[value] = stack.pop()
        else:
            return places[1]


code = [
    (LOAD, 1), (PUSH, 3), (MUL, 0), (LOAD, 0), (ADD, 0), (STORE, 1),
    (LOAD, 0), (PUSH, 1), (ADD, 0), (STORE, 0),
    (LOAD, 0), (LOAD, 2), (LESS, 0), (JUMP_IF, 0), (STOP, 0),
]  # fmt: skip
print(run(code, 2_000_000))
