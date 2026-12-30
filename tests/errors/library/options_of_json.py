"""Arguments that `json` doesn't have, or that have to be a class."""

import json

print(json.dumps({"a": 1}, sort_keyz=True))
print(json.dumps([1], cls=5))
