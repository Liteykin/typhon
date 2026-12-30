"""Attributes that are deleted and set again, by a method and from outside."""


class Session:
    user: str

    def __init__(self) -> None:
        self.user = "Ada"

    def close(self) -> None:
        del self.user


class Guest(Session): ...


session = Session()
session.close()
try:
    print(session.user)
except AttributeError as error:
    print(error)
session.user = "Bob"
print(session.user, hasattr(session, "user"))
guest = Guest()
del guest.user
print(hasattr(guest, "user"), vars(guest))
