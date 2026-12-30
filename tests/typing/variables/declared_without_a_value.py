"""A type without a value is for the next place that sets the name."""


def show(count):
    number: int
    text: str
    for number in range(count):
        text = str(number)
        print(text)
    for number in ["a", "b"]:
        print(number)
    if count > 1:
        text = "many"
    else:
        text = "one"
    print(text)
    text = len(text)
    print(text + 1)


show(2)
