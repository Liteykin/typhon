"""A module of `email` that this other one of its modules doesn't read."""
import email.utils

print(email.utils.quote("a"), email.charset.Charset("utf-8"))
