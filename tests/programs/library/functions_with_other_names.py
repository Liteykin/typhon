"""Functions of the library that Python made under another name than the one that everybody calls them by."""

import bisect
import calendar
import gettext
import hashlib
import keyword
import re
import secrets
from hashlib import sha256 as digest

print(bisect.bisect.__name__, bisect.insort.__name__, bisect.bisect_left.__name__)
print(calendar.calendar.__name__, calendar.firstweekday.__name__, calendar.isleap.__name__)
print(calendar.month.__name__, calendar.week.__name__, calendar.weekheader.__name__)
print(calendar.monthcalendar.__name__, calendar.prcal.__name__, calendar.prmonth.__name__)
print(gettext.Catalog.__name__, gettext.translation.__name__)
print(hashlib.new.__name__, digest.__name__, hashlib.pbkdf2_hmac.__name__, hashlib.blake2b.__name__)
for function in [hashlib.md5, hashlib.sha1, hashlib.sha3_512]:
    print(function.__name__)
print(keyword.iskeyword.__name__, keyword.issoftkeyword.__name__)
print(re.match.__name__, re.fullmatch.__name__, re.compile("a").match.__name__)
print(secrets.randbits.__name__, secrets.token_hex.__name__)
