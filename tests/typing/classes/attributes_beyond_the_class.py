class Settings:
    def __init__(self, **values):
        for name, value in values.items():
            setattr(self, name, value)

    def store(self, name, value):
        self.__dict__[name] = value

    def __dir__(self):
        return ["b", "a"]


settings = Settings(width=5, title="none")
settings.store("height", 7)
print(settings.width, settings.title, settings.height, dir(settings))
