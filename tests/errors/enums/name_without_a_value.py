"""What an enum only declares isn't there."""

from enum import IntEnum


class Status(IntEnum):
    phrase: str
    OK = 200
    LOST = 404


def show(status: Status) -> str:
    return status.phrase


print(show(Status.LOST), Status.phrase)
