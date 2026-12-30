def who(room, user, rest):
    return ", ".join(sorted(u.name for u in room.users))


def nick(room, user, rest):
    if not user.can_rename():
        return "guests keep their name"
    old, user.name = user.name, rest
    return f"{old} is now {rest}"


def leave(room, user, rest):
    room.leave(user)
    return f"{user.name} left: {rest}"


COMMANDS = {"who": who, "nick": nick, "quit": leave}


def handle(room, user, text):
    if not text.startswith("/"):
        return room.say(user, text)
    word, _, rest = text[1:].partition(" ")
    command = COMMANDS.get(word)
    if command is None:
        return f"what is /{word}?"
    return command(room, user, rest)
