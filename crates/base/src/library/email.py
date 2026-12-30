# Reads messages from texts, bytes and files.
from builtins.mail import Message, Policy, compat32
from builtins.mail_parser import _Makes, _ReadsBytes, _ReadsText, _all_bytes, _all_text, _read_as, _read_message
from collections.abc import Callable
from email.charset import _with_raw

def message_from_string(s: str) -> Message:
    return _read_message(s, compat32, False)

def message_from_string[M: Message](s: str, *, policy: _Makes[M]) -> M:
    return _read_as(s, policy._itself(), policy._new_message, False)

def message_from_string[M: Message](s: str, _class: Callable[[], M], *, policy: Policy = compat32) -> M:
    return _read_as(s, policy, _class, False)

def message_from_bytes(s: bytes | bytearray) -> Message:
    return _read_message(_with_raw(bytes(s)), compat32, False)

def message_from_bytes[M: Message](s: bytes | bytearray, *, policy: _Makes[M]) -> M:
    return _read_as(_with_raw(bytes(s)), policy._itself(), policy._new_message, False)

def message_from_bytes[M: Message](
    s: bytes | bytearray, _class: Callable[[], M], *, policy: Policy = compat32,
) -> M:
    return _read_as(_with_raw(bytes(s)), policy, _class, False)

def message_from_file(fp: _ReadsText) -> Message:
    return _read_message(_all_text(fp), compat32, False)

def message_from_file[M: Message](fp: _ReadsText, *, policy: _Makes[M]) -> M:
    return _read_as(_all_text(fp), policy._itself(), policy._new_message, False)

def message_from_file[M: Message](fp: _ReadsText, _class: Callable[[], M], *, policy: Policy = compat32) -> M:
    return _read_as(_all_text(fp), policy, _class, False)

def message_from_binary_file(fp: _ReadsBytes) -> Message:
    return _read_message(_all_bytes(fp), compat32, False)

def message_from_binary_file[M: Message](fp: _ReadsBytes, *, policy: _Makes[M]) -> M:
    return _read_as(_all_bytes(fp), policy._itself(), policy._new_message, False)

def message_from_binary_file[M: Message](
    fp: _ReadsBytes, _class: Callable[[], M], *, policy: Policy = compat32,
) -> M:
    return _read_as(_all_bytes(fp), policy, _class, False)
