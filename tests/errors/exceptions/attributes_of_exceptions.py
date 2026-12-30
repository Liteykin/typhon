"""What the attributes of an exception and of its traceback can't be."""

from types import TracebackType

error = ValueError("x")
error.add_note(5)
error.__cause__ = "text"
error.__context__ = KeyError
error.__notes__ = "text"
error.__suppress_context__ = 3
error.__traceback__ = 3
error.with_traceback()
error.args = "text"
error.args = ["a"]
del error.__cause__
del error.args
error.add_notes("a")
error.__cause__.add_note("x")
trace = error.__traceback__
print(trace.tb_lineno)
if trace is not None:
    print(trace.tb_lasti, trace.tb_frame.f_lineno, trace.tb_frame.f_code.co_flags, trace.nothing)
    trace.tb_next = None
    trace.tb_lineno = 3
made = TracebackType(None, None, 1, 2)
gone = FileNotFoundError(2, "gone")
gone.args = (3, "other")
print(gone.args)
