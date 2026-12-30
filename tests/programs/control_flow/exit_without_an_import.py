"""`exit` ends the program, and nothing after it runs."""


def told(text: str) -> None:
    print(text)


told("before")
if len("ab") == 2:
    exit()
told("after")
