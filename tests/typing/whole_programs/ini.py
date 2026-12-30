"""Reads a file like those of configparser."""


class Config:
    def __init__(self, sections=None):
        self.sections = sections or {}

    def get(self, section, name, default=None):
        values = self.sections.get(section)
        if values is None:
            return default
        return values.get(name, default)

    def get_int(self, section, name, default=0):
        text = self.get(section, name)
        return int(text) if text else default

    def get_bool(self, section, name):
        value = self.get(section, name, "no")
        return value.lower() in ("yes", "true", "1")

    def get_list(self, section, name, separator=","):
        value = self.get(section, name)
        if not value:
            return []
        return [part.strip() for part in value.split(separator)]


def parse(text):
    sections = {}
    current = None
    for raw in text.splitlines():
        line = raw.split("#")[0].strip()
        if not line:
            continue
        if line.startswith("[") and line.endswith("]"):
            current = {}
            sections[line[1:-1]] = current
        elif "=" in line:
            if current is None:
                raise ValueError("a value outside of a section")
            name, value = line.split("=", 1)
            current[name.strip()] = value.strip()
        else:
            raise ValueError(f"what is {line!r}?")
    return Config(sections)


def write(config):
    out = []
    for name, values in config.sections.items():
        out.append(f"[{name}]")
        out.extend(f"{key} = {value}" for key, value in values.items())
        out.append("")
    return "\n".join(out)


TEXT = """
[server]
host = example.org   # the public name
port = 8080
debug = yes
[users]
names = ann, bob , cid
"""
config = parse(TEXT)
print(config.get("server", "host"), config.get_int("server", "port"), config.get_int("server", "retries", 3))
print(config.get_bool("server", "debug"), config.get_bool("users", "debug"), config.get_list("users", "names"))
print(config.get("nothing", "x"), config.get("server", "x", "?"))
print(write(config))
try:
    parse("[a]\nwhat")
except ValueError as problem:
    print(problem)
