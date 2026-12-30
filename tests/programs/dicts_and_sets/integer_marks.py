"""Missing, removed and reinserted integer keys in small tables and after growth and copying."""


def check(size: int) -> None:
    keys = [i * 64 - 1 for i in range(size)]
    values = {key: key + 1 for key in keys}
    seen = set(keys)
    for key in keys[::3]:
        del values[key]
        seen.remove(key)
    probes = keys + [key + 1 for key in keys]
    for table in [values, values.copy()]:
        print(sum(table.get(key, -1) for key in probes), sum(key in table for key in probes))
        assert all((key in table) == (key in seen) for key in probes)
    values.update({key: 42 for key in keys[::3]})
    seen.update(keys[::3])
    print(sum(values[key] for key in keys), sum(key in seen for key in probes))
    values.clear()
    seen.clear()
    values[-1] = 9
    seen.add(-2)
    print(values.get(-1), -2 in values, -1 in seen, -2 in seen)


for size in [0, 1, 4, 17, 64, 257, 1500]:
    check(size)
