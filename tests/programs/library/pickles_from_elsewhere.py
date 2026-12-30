"""A program that only loads pickles, and never makes one."""

from typing import Any
import pickle


def load(data: bytes) -> Any:
    return pickle.loads(data)


print(load(b"\x80\x04\x95\x0b\x00\x00\x00\x00\x00\x00\x00]\x94(K\x01K\x02K\x03e."))
value = load(b"\x80\x04K\x05.")
print(value + 1, isinstance(value, int))
