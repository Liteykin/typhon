# Only on Unix: there is no `locale` on Windows yet.
"""Calendars in the language of a locale."""
import calendar
from calendar import LocaleHTMLCalendar, LocaleTextCalendar

text = LocaleTextCalendar(calendar.SUNDAY, "C")
print(text.formatmonth(2026, 12), end="")
print(text.formatyear(2026, 2, 1, 6, 4)[:600])
print(text.formatweekday(2, 9) + "|", text.formatweekday(2, 3) + "|", text.formatmonthname(2026, 5, 20) + "|",
      text.formatmonthname(2026, 5, 20, False) + "|")
print(text.formatweekheader(3), text.formatweekheader(12))
page = LocaleHTMLCalendar(locale="C")
print(page.formatmonth(2024, 2), page.formatweekday(3), page.formatmonthname(2024, 2),
      page.formatmonthname(2024, 2, False))
print(LocaleTextCalendar().formatmonth(2025, 1) == calendar.TextCalendar().formatmonth(2025, 1))
with calendar.different_locale("C"):
    print(calendar.month_name[3], calendar.day_abbr[0])
try:
    print(LocaleTextCalendar(locale="xx_YY").formatmonth(2026, 1))
except Exception as error:
    print(type(error).__name__, error)
