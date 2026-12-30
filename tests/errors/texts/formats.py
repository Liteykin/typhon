"""Formats that Python refuses, and those that need more than is supported."""


def show(x: float, n: int, s: str) -> None:
    print(f"{x:z.2f}", f"{x:.f}", f"{n:5.2d}", f"{n:,c}", f"{n:+c}", f"{n:,x}", f"{n:_b}")
    print(f"{s:05}", f"{n:05}", f"{x:05}", f"{x:<05}", f"{n:0=5}", f"{s:=5}", f"{s:+}", f"{s:,}")
    print(f"{n:s}", f"{s:d}", f"{x:d}", f"{x:x}", f"{n:q}", f"{n:.}")
