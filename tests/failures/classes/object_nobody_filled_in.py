"""An object that `__new__` made has nothing in it before `__init__` runs."""

import sys


class Account:
    waiting: "list[Account]" = []

    def __new__(cls, name: str) -> "Account":
        made = super().__new__(cls)
        cls.waiting.append(made)
        return made

    def __init__(self, name: str) -> None:
        if len(name) < len(sys.argv):
            raise ValueError("a name is needed")
        self.name = name


for name in ("Ann", ""):
    try:
        Account(name)
    except ValueError as error:
        print(error)
for account in Account.waiting:
    print(account.name)
