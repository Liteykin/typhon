"""A module that is there because another one, which the program imports, reads it."""
import email
import email.message

print(email.charset.Charset("utf-8"), email.message.Message().get_content_type())
