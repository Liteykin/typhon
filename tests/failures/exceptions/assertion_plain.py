"""A failed `assert` without a text, in a loop."""

for i in range(5):
    print(i)
    assert i < 3
