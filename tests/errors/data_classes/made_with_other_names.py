from dataclasses import make_dataclass

Point = make_dataclass("Point", ["x", ("x", int)])
