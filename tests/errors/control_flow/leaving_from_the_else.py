"""`continue` in the `else` of a loop with `:=`, for the loop around it."""


def show(xs: list[int]) -> None:
    for _ in range(2):
        while (count := len(xs)) > 0:
            xs.pop()
        else:
            print(count)
            continue


show([1, 2])
