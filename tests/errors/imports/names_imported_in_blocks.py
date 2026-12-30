"""An import inside of a block for a name that is something else before it."""

def show(name: str) -> None:
    path = "a"
    if name:
        from os import path

        print(path.join(name, "b"))
    print(path)


show("a")
