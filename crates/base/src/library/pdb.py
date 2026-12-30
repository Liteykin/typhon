# Later: set_trace(commands) set_trace(header)
# Stopping in the middle of a program. There is no debugger yet, so only going past it works.
import os

def RefuseLater(allowed: bool, text: str) -> None: ...

def _breakpoint() -> None:
    is_off = os.environ.get("PYTHONBREAKPOINT") == "0"
    RefuseLater(is_off, "stopping at a `breakpoint()` is not supported yet; with PYTHONBREAKPOINT=0 it does nothing")

def set_trace() -> None:
    RefuseLater(False, "`pdb.set_trace` is not supported yet")
