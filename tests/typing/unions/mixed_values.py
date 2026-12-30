"""Values that really have several types, and code that asks which one it is."""


def parse(text):
    if text.isdigit():
        return int(text)
    if text in ("yes", "no"):
        return text == "yes"
    return text


def show(value):
    if isinstance(value, str):
        return "text " + value
    if isinstance(value, bool):
        return "yes" if value else "no"
    return "number " + str(value + 1)


def flatten(items):
    out = []
    for item in items:
        if isinstance(item, list):
            out.extend(flatten(item))
        else:
            out.append(item)
    return out


def read(line):
    fields = {}
    for part in line.split():
        key, value = part.split("=")
        fields[key] = parse(value)
    return fields


class Cell:
    def __init__(self, value=None):
        self.value = value

    def text(self):
        if self.value is None:
            return "-"
        return str(self.value)


def number(text):
    if "." in text:
        return float(text)
    return int(text)


def total(numbers):
    result = 0
    for one in numbers:
        result += one
    return result


for word in ["12", "yes", "maybe"]:
    print(show(parse(word)))
print(flatten([1, [2, 3], 4]))
for key, value in read("name=bob age=42 admin=no").items():
    print(key, value)
print([Cell(value).text() for value in [1, "a", None]], Cell().text())
print(number("3"), number("2.5"), total([1, 2]), total([number("1"), number("0.5")]))
