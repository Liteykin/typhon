"""A data class with its own `__eq__` and `__lt__`, which compare `type(self)` with `type(other)`."""

from dataclasses import dataclass, field


@dataclass(eq=False)
class Job:
    priority: int
    name: str
    tags: list[str] = field(default_factory=list)

    def __eq__(self, other: object) -> bool:
        if type(self) is not type(other):
            return NotImplemented
        return (self.priority,) == (other.priority,)

    def __lt__(self, other: "Job") -> bool:
        if type(self) is not type(other):
            return NotImplemented
        return (self.priority,) < (other.priority,)

    def __le__(self, other: "Job") -> bool:
        if type(self) is not type(other):
            return NotImplemented
        return (self.priority,) <= (other.priority,)

    def __hash__(self) -> int:
        return hash((self.priority,))

    def __repr__(self) -> str:
        return f"Job(priority={self.priority!r}, name={self.name!r})"


jobs = [Job(3, "c"), Job(1, "a", ["x"]), Job(2, "b")]
print(sorted(jobs))
print(Job(1, "x") == Job(1, "y"), Job(1, "x") < Job(1, "y"), Job(1, "z") <= Job(2, "a"), min(jobs))
print(
    {Job(1, "a"): 3}[Job(1, "b")],
    Job(1, "a") > Job(0, "b"),
    Job(2, "a") in jobs,
    jobs == list(jobs),
    (Job(1, "c"), 2) == (Job(1, "d"), 2),
)
