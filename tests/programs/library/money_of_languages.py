# Only on Unix: there is no `locale` on Windows yet.
"""Amounts of money in languages that put signs and names in rare places, and what is wrong with a language."""

import locale
from collections.abc import Callable


def said(*asks: Callable[[], object]) -> None:
    for ask in asks:
        try:
            print(ask())
        except (ValueError, TypeError, IndexError, locale.Error) as error:
            print(type(error).__name__, error)


# Not every system has all of them. No language of `C` has money.
for name in (
    "de_CH.UTF-8", "nl_NL.UTF-8", "no_NO.UTF-8", "nb_NO.UTF-8", "sr_YU.UTF-8", "he_IL.UTF-8", "da_DK.UTF-8",
    "en_HK.UTF-8", "fa_IR.UTF-8", "pt_BR.UTF-8", "en_US.UTF-8", "C",
):
    try:
        locale.setlocale(locale.LC_MONETARY, name)
        locale.setlocale(locale.LC_NUMERIC, name)
    except locale.Error as error:
        print(name, error)
        continue
    print(name)
    for amount in (1234.5, -1234.5, 0.0):
        said(
            lambda: locale.currency(amount), lambda: locale.currency(amount, False),
            lambda: locale.currency(amount, grouping=True, international=True),
        )
    said(lambda: locale.format_string("%.2f and %10d", (amount, 1234567), True, True))

wanted: list[str] = ["C", "UTF-8", "more"]
said(
    lambda: locale.setlocale(locale.LC_ALL, "C\0"), lambda: locale.setlocale(locale.LC_NUMERIC, wanted),
    lambda: locale.setlocale(locale.LC_NUMERIC, wanted[:1]), lambda: locale.setlocale(locale.LC_NUMERIC, ["C", ""]),
    lambda: locale.format_string("%d of %d", 5), lambda: locale.format_string("%(a)d", {"a": 1000}, True),
)
