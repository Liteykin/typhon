"""Functions replace a module variable while another one still uses its old list."""

state = [1, 2, 3]


def change() -> int:
    global state
    state = state[1:]
    return len(state)


def use() -> int:
    mine = state
    a = change()
    b = change()
    return mine[0] + a + b


def none() -> None:
    global state
    state = []


print(use(), state)
none()
print(state[0])
