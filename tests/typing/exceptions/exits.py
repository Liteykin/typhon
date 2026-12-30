"""Managers that use everything that `__exit__` gets."""

import sys
import traceback


class Inner:
    def __enter__(self):
        return self

    def __exit__(self, kind, error, trace):
        print("inner", kind is None, trace is None)
        if kind is not None:
            print(kind.__name__, error.args, kind)
        return False


class Outer(Inner):
    def __exit__(self, kind, error, trace):
        done = super().__exit__(kind, error, trace)
        lines = []
        if trace:
            while trace is not None:
                lines.append(trace.tb_frame.f_code.co_name)
                trace = trace.tb_next
        print("outer", lines, done)
        if error is not None and trace is None:
            raise RuntimeError("changed").with_traceback(error.__traceback__) from error
        return issubclass(kind, ValueError) if kind else done


def run(text):
    with Outer() as outer:
        print(int(text))
    return outer


run("3")
try:
    run("x" * len(sys.argv))
except RuntimeError as last:
    whole = traceback.format_exception(type(last), last, last.__traceback__)
    print(len(whole), whole == traceback.format_exception(last))
    print(len(traceback.format_tb(last.__traceback__)), len(traceback.format_tb(last.__traceback__, 1)))
