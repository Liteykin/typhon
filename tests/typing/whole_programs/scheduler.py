"""Jobs that wait for each other, and workers that take them by priority."""


class Job:
    next_number = 1

    def __init__(self, name, duration, needs=[], priority=5):
        self.number = Job.next_number
        Job.next_number += 1
        self.name = name
        self.duration = duration
        self.needs = needs
        self.priority = priority
        self.start = None
        self.end = None

    @property
    def is_done(self):
        return self.end is not None

    def can_start(self, now):
        return all(need.end is not None and need.end <= now for need in self.needs)


class Worker:
    def __init__(self, name):
        self.name = name
        self.job = None
        self.busy_until = 0
        self.log = []

    def take(self, job, now):
        self.job = job
        job.start = now
        self.busy_until = now + job.duration

    def tick(self, now):
        if self.job is not None and now >= self.busy_until:
            self.job.end = now
            self.log.append((self.job.name, self.job.start, now))
            self.job = None


class Scheduler:
    def __init__(self, workers, choose=None):
        self.workers = [Worker(f"w{i}") for i in range(workers)]
        self.waiting = []
        self.now = 0
        self.choose = choose or (lambda jobs: jobs[0])

    def submit(self, *jobs):
        self.waiting.extend(jobs)

    def run(self):
        while self.waiting or any(w.job for w in self.workers):
            for worker in self.workers:
                worker.tick(self.now)
            for worker in self.workers:
                if worker.job is None:
                    ready = [j for j in self.waiting if j.can_start(self.now)]
                    if ready:
                        job = self.choose(ready)
                        self.waiting.remove(job)
                        worker.take(job, self.now)
            self.now += 1
        return self.now - 1


def make_jobs():
    build = Job("build", 3)
    test = Job("test", 2, [build])
    docs = Job("docs", 4, priority=1)
    ship = Job("ship", 1, [test, docs], priority=9)
    return [build, test, docs, ship]


for choose in (None, lambda jobs: max(jobs, key=lambda j: j.priority), lambda jobs: min(jobs, key=lambda j: j.duration)):
    scheduler = Scheduler(2, choose)
    scheduler.submit(*make_jobs())
    print(scheduler.run())
    for worker in scheduler.workers:
        print(worker.name, worker.log)
