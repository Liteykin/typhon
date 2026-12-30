"""A command line todo list that keeps its tasks in a file."""
import sys

USAGE = "usage: todo add TEXT | done NUMBER | list [all] | clear"


class Task:
    def __init__(self, text, done=False, priority=0):
        self.text = text
        self.done = done
        self.priority = priority

    def to_line(self):
        return f"{'x' if self.done else ' '}|{self.priority}|{self.text}"

    @staticmethod
    def from_line(line):
        done, priority, text = line.split("|", 2)
        return Task(text, done == "x", int(priority))


class TodoList:
    def __init__(self, path):
        self.path = path
        self.tasks = []

    def load(self):
        try:
            with open(self.path) as file:
                self.tasks = [Task.from_line(line.rstrip("\n")) for line in file]
        except FileNotFoundError:
            pass

    def save(self):
        with open(self.path, "w") as file:
            for task in self.tasks:
                file.write(task.to_line() + "\n")

    def add(self, text):
        priority = 0
        while text.endswith("!"):
            text = text[:-1]
            priority += 1
        task = Task(text, priority=priority)
        self.tasks.append(task)
        return task

    def finish(self, number):
        if not 0 < number <= len(self.tasks):
            return None
        task = self.tasks[number - 1]
        task.done = True
        return task

    def visible(self, everything=False):
        numbered = enumerate(self.tasks, 1)
        return [(n, t) for n, t in numbered if everything or not t.done]


def command_add(todo, args):
    task = todo.add(" ".join(args))
    print("added", task.text)
    return 0


def command_done(todo, args):
    task = todo.finish(int(args[0]))
    if task is None:
        print("no such task")
        return 1
    print("done:", task.text)
    return 0


def command_list(todo, args):
    for number, task in todo.visible("all" in args):
        mark = "x" if task.done else " "
        print(f"{number:>3} [{mark}] {task.text}{'!' * task.priority}")
    return 0


COMMANDS = {"add": command_add, "done": command_done, "list": command_list}


def run(path, argv):
    if not argv or argv[0] not in COMMANDS:
        print(USAGE)
        return 2
    todo = TodoList(path)
    todo.load()
    status = COMMANDS[argv[0]](todo, argv[1:])
    todo.save()
    return status


path = sys.argv[1] if len(sys.argv) > 1 else "/dev/null"
print(run(path, ["add", "buy", "milk!!"]))
print(run(path, ["done", "3"]), run(path, ["list"]), run(path, []))
todo = TodoList(path)
for text in ["write tests!", "sleep", "eat!!!"]:
    todo.add(text)
todo.finish(2)
print(command_list(todo, []), command_list(todo, ["all"]))
print([t.to_line() for t in todo.tasks])
