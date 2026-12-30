"""`raise RuntimeError` without brackets, while another exception is handled."""


def f(n: int) -> list[str]:
    if n == 3:
        raise ValueError(n)
    return [str(n)] * n


for k in [2, 5]:
    try:
        xs = [f(i) for i in range(k)]
        print(xs)
        ds = {i: f(i) for i in range(k)}
        print(ds)
    except ValueError as e:
        print("no", e)
        raise RuntimeError
