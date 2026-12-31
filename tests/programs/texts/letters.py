"""What Python knows about every letter of Unicode: its kind, and its upper and lower case."""


def check(first: int, last: int) -> None:
    total = 0
    for code in range(first, last):
        if 0xD800 <= code < 0xE000:
            continue
        c = chr(code)
        flags = [
            c.isalnum(),
            c.isalpha(),
            c.isdecimal(),
            c.isdigit(),
            c.isidentifier(),
            ("a" + c).isidentifier(),
            c.islower(),
            c.isnumeric(),
            c.isprintable(),
            c.isspace(),
            c.istitle(),
            c.isupper(),
        ]
        number = 0
        for flag in flags:
            number = number * 2 + flag
        word = "A" + c + "a" + c + "Σ"
        for text in [
            c.upper(),
            c.lower(),
            c.title(),
            c.casefold(),
            c.swapcase(),
            c.capitalize(),
            word.title(),
            word.lower(),
            word.swapcase(),
            word.capitalize(),
            repr(c),
        ]:
            for letter in text:
                number = (number * 31 + ord(letter)) % 1000003
        total = (total * 7 + number) % 1000000007
        if code % 256 == 255:
            print(hex(code), total)


check(0, 0x600)
check(0xA600, 0xA800)

check(0x1E00, 0x2000)
check(0x1D600, 0x1D800)
check(0x10A0, 0x1100)
check(0x2C00, 0x2E00)
check(0xAB00, 0xAC00)
check(0x10400, 0x10500)
print(int("٣٤"), int("-१२३"), float("３.５"), "٣".isdigit(), "½".isnumeric(), "ΑΣ ΣΑΣ".lower(), "ὈΔΥΣΣΕΎΣ".title())
