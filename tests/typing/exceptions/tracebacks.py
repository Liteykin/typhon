"""Functions that get a traceback, or what led to an exception."""


def lines(trace):
    found = []
    while trace is not None:
        found.append(trace.tb_frame.f_code.co_name)
        trace = trace.tb_next
    return found


def pass_on(error, trace):
    return error.with_traceback(trace)


def causes(error):
    while error is not None:
        print(repr(error), error.args)
        error = error.__cause__


class Guard:
    def __enter__(self):
        return self

    def __exit__(self, kind, error, trace):
        if error is not None:
            error.add_note("seen")
        return False


try:
    try:
        with Guard():
            print(1 // 0)
    except ZeroDivisionError as error:
        print(lines(error.__traceback__), error.__notes__)
        raise pass_on(ValueError("other", 3), error.__traceback__) from error
except ValueError as last:
    causes(last)
    print(lines(last.__traceback__))
