"""`UserString`: a class around a text, with everything that a text can do."""
from collections import UserString


class Name(UserString):
    def shout(self) -> str:
        return self.data.upper() + "!"


a = UserString("abc")
print(a, repr(a), a + "d", a * 2, a.upper(), a[1], a[::-1], len(a), "b" in a, a == "abc", a < "b",
      hash(a) == hash("abc"))
print([c for c in a], a.split("b"), a.replace("a", "x"), a.find("c"), int(UserString("12")))
n = Name("bob")
print(n.shout(), n.upper().shout(), (n + "x").shout(), type(n.title()).__name__, n.center(7, "*"),
      sorted([n, Name("al")]))
