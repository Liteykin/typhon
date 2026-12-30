"""`range` with a step of zero."""


def loop(step: int) -> None:
    for i in range(0, 10, step):
        print(i)


for step in [5, 0]:
    loop(step)
