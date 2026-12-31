# Only on Unix: there is no `locale` on Windows yet.
"""Numbers, money, dates and the order of texts in the languages of the system."""

import calendar
import datetime
import locale
import time
from collections.abc import Callable


def show(work: Callable[[], object]) -> None:
    try:
        print("ok", work())
    except Exception as error:
        print(type(error).__name__, error)


formats: list[tuple[str, object]] = [
    ("%d", 1234567), ("%d", -1234567), ("%d", -123456), ("%10d|", 1234567), ("%-10d|", 1234567), ("%012d", 1234567),
    ("%+d", 123456), ("%20.2f", 1234567.5), ("%-20.2f|", 1234567.5), ("%e", 12345.0), ("%g", 123456.0), ("%g", 1e20),
    ("%.3g", 1234.0), ("%f", float("nan")), ("%f", float("inf")), ("%8d", -12345), ("%9.1f", 12345.678),
    ("%x", 1234567), ("%s", "1234567"), ("%i", 12), ("%u", 1234), ("% d", 1234567), ("%3d", 1234),
    ("%d%% of %s", (1234, "it")), ("%(a)d and %(b).1f", {"a": 12345, "b": 1234.5}), ("%*d|%-*.*f|", (9, 1234, 9, 1, 2345.6)),
    ("no value", ()), ("%d %d", (1, 2, 3)), ("%d %d", (1,)),
]
moment = time.gmtime(1583020800)
day = datetime.datetime(2020, 3, 1, 14, 5, 6)


def show_all() -> None:
    print(locale.localeconv())
    for form, value in formats:
        show(lambda: locale.format_string(form, value))
        show(lambda: locale.format_string(form, value, grouping=True))
        show(lambda: locale.format_string(form, value, True, True))
    for amount in (0.0, 1.5, -1.5, 1234567.891, -1234.5):
        print(locale.str(amount), locale.localize(str(amount)), locale.localize(str(amount), True, True))
        show(lambda: locale.currency(amount))
        show(lambda: locale.currency(amount, grouping=True))
        show(lambda: locale.currency(amount, symbol=False))
        show(lambda: locale.currency(amount, True, True, True))
    for text in ("1.234,5", "1,234.5", "12", "x"):
        print(locale.delocalize(text))
        show(lambda: locale.atof(text))
        show(lambda: locale.atoi(text))
        show(lambda: locale.atof(text, len))
    print(time.strftime("%A|%a|%B|%b|%c|%x|%X|%p|%r|%h|%D|%T", moment))
    print(day.strftime("%A|%a|%B|%b|%c|%x|%X|%p"), day.date().strftime("%x"), day.time().strftime("%X"))
    print(day.ctime(), day.date().ctime(), time.asctime(moment))
    print(list(calendar.day_name), list(calendar.day_abbr), list(calendar.month_name), list(calendar.month_abbr))
    print(list(calendar.standalone_month_name), calendar.month_name[3], calendar.month_name[-1], len(calendar.day_name))
    print(calendar.month(2020, 3))
    for form in ("%A %d %B %Y", "%a %d %b %Y", "%x", "%X", "%c"):
        text = time.strftime(form, moment)
        print(repr(text), time.strptime(text, form)[:6], datetime.datetime.strptime(text, form))
    show(lambda: time.strptime("Sunday", "%A"))
    print(sorted(["b", "ä", "a", "Z", "z", "é", "f"], key=locale.strxfrm), locale.strcoll("a", "a"))
    print(locale.strcoll("ä", "b") < 0, locale.strcoll("b", "ä") > 0, len(locale.strxfrm("aä")) > 0)
    print(locale.nl_langinfo(locale.D_T_FMT), locale.nl_langinfo(locale.RADIXCHAR), locale.nl_langinfo(locale.CODESET))
    print(locale.nl_langinfo(locale.DAY_1), locale.nl_langinfo(locale.ABMON_12), locale.nl_langinfo(locale.YESEXPR))


show_all()
for name in ("de_DE.UTF-8", "en_US.UTF-8", "fr_FR.UTF-8", "ja_JP.UTF-8", "C"):
    try:
        print(locale.setlocale(locale.LC_ALL, name))
    except locale.Error as error:
        print(error)
        continue
    print(locale.getlocale(), locale.getlocale(locale.LC_TIME))
    show_all()

show(lambda: locale.setlocale(locale.LC_ALL, "nowhere"))
show(lambda: locale.setlocale(99, "C"))
show(lambda: locale.setlocale(99))
show(lambda: locale.setlocale(locale.LC_NUMERIC, ("de_DE", "UTF-8")))
show(lambda: locale.setlocale(locale.LC_NUMERIC))
show(lambda: locale.setlocale(locale.LC_NUMERIC, ("en", None)))
show(lambda: locale.setlocale(locale.LC_NUMERIC, (None, None)))
show(lambda: locale.setlocale(locale.LC_NUMERIC, ["a"]))
show(lambda: locale.nl_langinfo(99999))
show(lambda: locale.strxfrm("a\0b"))
print(locale.getpreferredencoding(), locale.getpreferredencoding(False), locale.getencoding(), locale.CHAR_MAX)
print(issubclass(locale.Error, Exception), len({locale.LC_ALL, locale.LC_COLLATE, locale.LC_CTYPE, locale.LC_MESSAGES}))
