"""`dir` sorts the names that an object got while running among the others."""

import sys
class A:
    def __init__(self) -> None:
        self.zz = 1
        self.b = 2
a = A()
for name in ["y", "c"] + sys.argv[1:]:
    setattr(a, name, 1)
print(dir(a)[-5:])
