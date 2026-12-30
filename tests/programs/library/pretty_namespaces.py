"""`pprint` with a `SimpleNamespace` and a `MappingProxyType`."""

import pprint, sys
from types import SimpleNamespace, MappingProxyType
class Mine(SimpleNamespace):
    pass
n = SimpleNamespace(a=1, b=[2], text="a long text for this line of the program", more=["another one", "and one more of them"])
pprint.pprint(n)
pprint.pprint([n, 1])
print(pprint.pformat(SimpleNamespace(x=1)))
m = Mine(first=n, second={"key": "a value that is quite long for one line" * 2}, third=(n,))
pprint.pprint(m)
pprint.pprint(m, width=40, indent=3, compact=True)
pprint.pprint(m, depth=2)
p = MappingProxyType({"key %d" % i: "value" * i for i in range(1, 9)})
pprint.pprint(p)
pprint.pprint(MappingProxyType({"a": 1}))
pprint.pprint({"p": p, "n": n})
pprint.pprint(SimpleNamespace())
