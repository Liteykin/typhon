"""What `hashlib` doesn't have yet."""

import hashlib
from hashlib import scrypt

print(hashlib.scrypt(b"", salt=b""))
