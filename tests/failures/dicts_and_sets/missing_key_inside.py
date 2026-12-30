"""A key that isn't there, in a dictionary inside of another one."""

d = {"a": {"b": 1}}
print(d["a"]["b"])
print(d["a"]["c"])
