"""Texts that aren't numbers, where nobody looks at the exception. The result has to be the same as
where somebody does, and the next exception must not say anything about an earlier one.
"""

message = ""


def unseen(text: str, base: int) -> int:
    try:
        return int(text, base)
    except ValueError:
        return -7


def unseen_decimal(text: str) -> int:
    try:
        return int(text)
    except ValueError:
        return -7


def seen(text: str) -> int:
    global message
    try:
        message = ""
        return int(text)
    except ValueError as error:
        message = str(error)
        return -7


def unseen_float(text: str) -> float:
    try:
        return float(text)
    except ValueError:
        return -7.5


def seen_float(text: str) -> tuple[float, str]:
    try:
        return float(text), ""
    except ValueError as error:
        return -7.5, str(error)


def all_texts(letters: str, size: int) -> list[str]:
    texts, last = [""], [""]
    for _ in range(size):
        last = [text + letter for text in last for letter in letters]
        texts += last
    return texts


def compare() -> None:
    numbers = 0
    total = 0
    failures = 0
    for text in all_texts("0179-+_ aZ/:\n", 4):
        quiet, loud = unseen_decimal(text), seen(text)
        assert quiet == loud
        assert (message == "") == (quiet != -7 or text.strip() in ("-7", "-07", "-007", "-0_7", "-0007"))
        numbers += message == ""
        failures += len(message)
        total += quiet
    print(numbers, total, failures)


def after_each_other() -> None:
    for text in ["12", "x", "-", "", " 5\n", "+5", "1_0", "12345678", "123456789", "1234567x", "x2345678", "٣", "-٣٤"]:
        print(repr(text), unseen_decimal(text), seen(text), unseen(text, 10), unseen(text, 16), unseen(text, 0))
        try:
            print([1, 2][unseen_decimal(text) + 100])
        except IndexError as error:
            print("then:", error)
    for text in ["99999999", "-9999999", "-99999999", "9223372036854775807", "-9223372036854775808"]:
        print(unseen_decimal(text), end=" ")
    print()
    # These need more than 64 bits, so the same functions go on in their wide versions.
    for text in ["9223372036854775808", "-9223372036854775809", "123456789012345678901234567890", "1" * 40 + "x"]:
        print(unseen_decimal(text), seen(text), message, unseen(text, 10), unseen(text, 36))


def in_wide_version(texts: list[str]) -> int:
    total = 2**62
    for text in texts:
        total += total
        try:
            total += int(text)
        except ValueError:
            total += 1
            try:
                print([1, 2][len(text) + 2])
            except IndexError as error:
                print("then:", error)
    return total


def outer(text: str) -> str:
    try:
        try:
            return str(int(text))
        except KeyError:
            return "never"
        finally:
            print("finally", end=" ")
    except (KeyError, ValueError):
        return "outer"


def passes_on(text: str) -> int:
    return int(text) * 2


def called(text: str) -> int:
    try:
        return passes_on(text)
    except ValueError:
        return 0


def raises_anew(text: str) -> int:
    try:
        return int(text)
    except ValueError:
        raise KeyError(text)


def wrong_base(base: int) -> str:
    try:
        return str(int("11", base))
    except ValueError:
        return "no base"


compare()
after_each_other()
print(in_wide_version(["1", "x", "22", "y", "", "-5"]))
print(outer("5"), outer("five"), called("4"), called("four"), called(""))
print([wrong_base(base) for base in (-10, 0, 1, 2, 10, 36, 37, 2**40)])
for text in ["1.5", "x", "", " 2e3 ", "nan", "inf", "1_0.5", "1e", "-.5", "٣.٤", "infinit"]:
    print(repr(text), unseen_float(text), seen_float(text))
try:
    raises_anew("seven")
except KeyError as error:
    print(repr(error))
