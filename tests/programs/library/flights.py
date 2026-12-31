# Only on Unix: there is no `webbrowser` on Windows yet.
"""`antigravity`, with a browser that prints the page. It opens where the program imports it, and once."""
import os
import sys

os.environ["BROWSER"] = "echo %s"
print("ready")
sys.stdout.flush()
import antigravity

antigravity.geohash(37.421542, -122.085589, b"2005-05-26-10458.68")
antigravity.geohash(-1.5, 0.25, datedow=b"2024-02-29-39000.00")
sys.stdout.flush()


def again() -> None:
    import antigravity as flying

    flying.geohash(51.5, -0.125, b"2024-02-29-39000.00")


again()
