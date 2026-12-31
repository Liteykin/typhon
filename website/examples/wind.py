def read(line: str) -> tuple[str, int]:
    name, wind = line.split(":")
    return name, wind


print(read("Ada:61"))
