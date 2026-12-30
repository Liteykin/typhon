"""Folders that a program adds to `sys.path`."""

import os
import pathlib
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT: pathlib.Path = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, os.path.join(HERE, "app", "inner"))
import beside

sys.path.insert(0, str(ROOT / "lib"))
if str(ROOT / "more") not in sys.path:
    sys.path.insert(1, str(ROOT / "more"))

import chosen
import json
import shapes
from packs.circle import area


def later() -> str:
    """Has a folder of its own.

    sys.path.insert(0, "nowhere")
    """
    folder = ROOT.joinpath("more")
    sys.path.insert(0, str(folder))
    import extra

    return extra.text()


print(beside.NAME, shapes.AREA, shapes.COUNT, area(1), chosen.WHICH, json.dumps([1]))
print(later(), later())
for where in (shapes.WHERE, beside.WHERE, beside.LAST):
    print(where.replace(HERE, "..."))
