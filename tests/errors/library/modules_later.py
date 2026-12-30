"""`os.environ` as a text, which isn't supported yet."""

import os

print(os.environ, f"{dict(os.environ)}")
