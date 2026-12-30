"""The streams that Python keeps next to the ones that a program sets, and tests for the same object."""

import io
import operator
import sys

kept = io.StringIO()
sys.stdout = kept
print("kept")
sys.stdout = sys.__stdout__
print(repr(kept.getvalue()), operator.is_(kept, kept), operator.is_not(kept, sys.stdout), operator.not_(5))
print("to the end", file=sys.__stdout__)
print("a problem", file=sys.__stderr__)
print(sys.__stdin__.readline() == "")
