class Message:
    def __init__(self, sender, text):
        self.sender = sender
        self.text = text


class Room:
    def __init__(self, name):
        self.name = name
        self.users = []
        self.history = []

    def join(self, user):
        self.users.append(user)
        user.room = self

    def leave(self, user):
        self.users.remove(user)
        user.room = None

    def say(self, user, text):
        self.history.append(Message(user, text))
        return f"<{user.name}> {text}"

    def last_from(self, name):
        for message in reversed(self.history):
            if message.sender.name == name:
                return message
        return None
