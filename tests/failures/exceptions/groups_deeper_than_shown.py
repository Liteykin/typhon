"""An exception in the eleventh group, which nobody sees, also led to one that is shown."""

hidden = ValueError("hidden")
shown = KeyError("shown")
shown.__context__ = hidden
last: Exception = hidden
for n in range(10):
    last = ExceptionGroup(f"level {n}", [last])
raise ExceptionGroup("top", [shown, last])
