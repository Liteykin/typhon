"""`json.loads` into an `Any`, and what a program does with it."""

import json

data = json.loads('{"name": "Ada", "tags": ["a", "b"], "age": 36, "more": {"x": 1.5, "y": null, "z": true}}')
print(data)
print(data["name"], data["tags"][0], data["age"] + 1, data["more"]["x"] * 2)
for tag in data["tags"]:
    print(tag)
for key, value in data["more"].items():
    print(key, value)
if data["age"] > 30:
    print("old")
print(len(data), "name" in data, data.get("nope"), data.get("nope", 5))
print(json.dumps(data, indent=2))
