"""A class whose attributes come and go, and are also asked for by a name."""

import sys


class Job:
    def __init__(self, name):
        self.name = name
        self.steps = []

    def start(self, at):
        self.started = at
        return self

    def add(self, step):
        self.steps.append(step)

    def reset(self):
        del self.started


class Timed(Job):
    def __init__(self, name, limit):
        super().__init__(name)
        self.limit = limit


jobs = [Job("a"), Timed("b", 5).start(3)]
jobs[0].add("x")
for job in jobs:
    print(job.name, hasattr(job, "started"), getattr(job, "started", None), getattr(job, "limit", 0))
jobs[1].reset()
for name in ["name", "started", "limit"] + sys.argv[1:]:
    print(name, [hasattr(job, name) for job in jobs])
    if hasattr(jobs[1], name):
        value = getattr(jobs[1], name)
        print(value)
try:
    jobs[1].reset()
except AttributeError as error:
    print(error)
setattr(jobs[0], "name", "other")
print(jobs[0].name)
delattr(jobs[0], "name")
