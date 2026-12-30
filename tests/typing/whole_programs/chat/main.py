"""A chat room with users and commands in several files."""

import sys

from room import Room
from users import Guest, User, find
import commands


def run(lines):
    room = Room("lobby")
    ann, bob = User("ann"), Guest()
    room.join(ann)
    room.join(bob)
    for name, text in lines:
        user = find(room.users, name)
        if user is None:
            print(f"no {name} here", file=sys.stderr)
            continue
        answer = commands.handle(room, user, text)
        if answer:
            print(answer)
    return room


room = run([("ann", "hi all"), ("guest", "/who"), ("zoe", "hello"), ("ann", "/nick anna"), ("anna", "/quit bye")])
print(room.name, len(room.users), [m.text for m in room.history], room.last_from("zoe") is None)
