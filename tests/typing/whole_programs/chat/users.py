class User:
    def __init__(self, name):
        self.name = name
        self.room = None

    def can_rename(self):
        return True


class Guest(User):
    def __init__(self):
        super().__init__("guest")

    def can_rename(self):
        return False


def find(users, name):
    for user in users:
        if user.name == name:
            return user
    return None
