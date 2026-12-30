import io
import sys
from contextlib import redirect_stdout

before = sys.stdout
with redirect_stdout(io.StringIO()):
    sys.stdout = before
