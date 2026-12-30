"""Two files that import each other, so that one is read before it is complete."""

import a
print(a.x)
