"""Groups of exceptions need a text and a list."""

raise ExceptionGroup(message="a", exceptions=[ValueError("b")])
