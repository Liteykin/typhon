input = [1, 2]
hash = "one"
format = 5


def show() -> str:
    return f"{input} {hash} {format} {type}"


def change() -> None:
    global format
    format += 1


type = "A"
