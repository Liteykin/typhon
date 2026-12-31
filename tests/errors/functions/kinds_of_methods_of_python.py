"""Python has another name for the type of its own methods."""


class Wrong(ValueError):
    pass


print(type(Wrong("a").add_note).__name__)
