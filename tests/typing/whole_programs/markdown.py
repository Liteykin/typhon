"""Turns a little Markdown into HTML."""

ESCAPES = [("&", "&amp;"), ("<", "&lt;"), (">", "&gt;")]


def escape(text):
    for old, new in ESCAPES:
        text = text.replace(old, new)
    return text


def inline(text):
    text = escape(text)
    for mark, tag in (("**", "b"), ("*", "i"), ("`", "code")):
        parts = text.split(mark)
        if len(parts) % 2 == 0:
            continue
        text = parts[0]
        for i, part in enumerate(parts[1:]):
            text += f"<{tag}>" if i % 2 == 0 else f"</{tag}>"
            text += part
    return text


class Block:
    def __init__(self, kind, lines=None, level=0):
        self.kind = kind
        self.lines = lines or []
        self.level = level

    def render(self):
        if self.kind == "heading":
            return f"<h{self.level}>{inline(' '.join(self.lines))}</h{self.level}>"
        if self.kind == "list":
            items = "".join(f"<li>{inline(line)}</li>" for line in self.lines)
            return f"<ul>{items}</ul>"
        if self.kind == "code":
            return "<pre>" + escape("\n".join(self.lines)) + "</pre>"
        return f"<p>{inline(' '.join(self.lines))}</p>"


def blocks(text):
    current = None
    in_code = False
    for line in text.split("\n"):
        if line.startswith("```"):
            if current is not None:
                yield current
            current = None if in_code else Block("code")
            in_code = not in_code
        elif in_code:
            current.lines.append(line)
        elif not line.strip():
            if current:
                yield current
            current = None
        elif line.startswith("#"):
            level = len(line) - len(line.lstrip("#"))
            yield Block("heading", [line[level:].strip()], level)
        elif line.startswith("- "):
            if current is None or current.kind != "list":
                current = Block("list")
            current.lines.append(line[2:])
        else:
            if current is None:
                current = Block("paragraph")
            current.lines.append(line)
    if current:
        yield current


def convert(text):
    return "\n".join(block.render() for block in blocks(text))


print(convert("""# Title & more

Some *nice* text with **bold
words** and `code < 3`.

- one
- two *2*

```
if a < b:
    pass
```
## End"""))
