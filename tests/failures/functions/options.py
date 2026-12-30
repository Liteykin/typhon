"""`**options` that has a parameter's own name in it."""


def show(title: str, **options: int) -> None:
    print(title, options)


def main() -> None:
    d = {"title": 5}
    show("a", x=1)
    show("a", **d)


main()
