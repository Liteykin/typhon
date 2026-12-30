"""Fields of a data class that only say `dict`, `List` or `Any`."""

from dataclasses import dataclass, field
from typing import Any, List


@dataclass
class Job:
    name: str
    data: dict
    result: Any = None
    after: List = field(default_factory=list)


def run(jobs: list) -> None:
    for job in jobs:
        job.result = sum(job.data.values())
        job.after.append(len(jobs))


all_jobs = [Job("a", {"x": 1.5}), Job("b", {"y": 0.5, "z": 2.0})]
run(all_jobs)
print(all_jobs[0], all_jobs[1])
