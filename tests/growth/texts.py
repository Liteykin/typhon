"""A long list and a long dictionary that are written out."""

words = [
    # Repeated:
    "word 0",
    "word 0 in the list",
    "word 0 as the third of its kind",
    "word 0 at the end",
    # Once:
]
numbers = {
    # Repeated:
    "number 0": 0,
    "number 0 in the dictionary": 1,
    "number 0 as the third of its kind": 2,
    "number 0 at the end": 3,
    # Once:
}
print(len(words), len(numbers))
