"""A stack machine with a few instructions, and an assembler for it."""


class Machine:
    def __init__(self, program, trace=False):
        self.program = program
        self.stack = []
        self.calls = []
        self.memory = {}
        self.output = []
        self.at = 0
        self.trace = trace
        self.steps = 0

    def push(self, value):
        self.stack.append(value)

    def pop(self):
        if not self.stack:
            raise RuntimeError(f"nothing on the stack at {self.at}")
        return self.stack.pop()

    def binary(self, compute):
        b, a = self.pop(), self.pop()
        self.push(compute(a, b))

    def step(self):
        name, argument = self.program[self.at]
        self.at += 1
        self.steps += 1
        if name == "push":
            self.push(argument)
        elif name == "add":
            self.binary(lambda a, b: a + b)
        elif name == "sub":
            self.binary(lambda a, b: a - b)
        elif name == "mul":
            self.binary(lambda a, b: a * b)
        elif name == "less":
            self.binary(lambda a, b: int(a < b))
        elif name == "store":
            self.memory[argument] = self.pop()
        elif name == "load":
            self.push(self.memory[argument])
        elif name == "jump":
            self.at = argument
        elif name == "branch":
            if self.pop():
                self.at = argument
        elif name == "print":
            self.output.append(str(self.pop()))
        elif name == "halt":
            return False
        else:
            raise RuntimeError(f"unknown instruction {name}")
        return True

    def run(self, limit=10000):
        while self.step():
            if self.steps > limit:
                raise RuntimeError("too many steps")
        return self.output


def assemble(text):
    labels = {}
    lines = []
    for line in text.splitlines():
        line = line.split(";")[0].strip()
        if line.endswith(":"):
            labels[line[:-1]] = len(lines)
        elif line:
            lines.append(line.split())
    program = []
    for parts in lines:
        name = parts[0]
        argument = 0
        if len(parts) > 1:
            text = parts[1]
            argument = labels[text] if text in labels else int(text)
        program.append((name, argument))
    return program


FACTORIAL = """
    push 1
    store 0
    push 1
    store 1        ; the counter
loop:
    load 0
    load 1
    mul
    store 0
    load 1
    push 1
    add
    store 1
    load 1
    push 11
    less
    branch loop
    load 0
    print
    halt
"""
machine = Machine(assemble(FACTORIAL))
print(machine.run(), machine.steps, machine.memory)
for bad in ["pop", "add"]:
    try:
        Machine(assemble(bad)).run()
    except RuntimeError as problem:
        print(problem)
