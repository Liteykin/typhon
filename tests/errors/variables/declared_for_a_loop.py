"""A loop gives other values than the type before it says, and a search for types can't help."""

number: int
for number in ["a", "b"]:
    print(number)
text: int | str
for text in [1, "a", 2.5]:
    print(text)
