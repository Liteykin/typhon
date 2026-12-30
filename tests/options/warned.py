"""Warnings of all kinds, for which `PYTHONWARNINGS` can have rules."""

import sys
import warnings

print(sys.warnoptions)
for kind in (UserWarning, DeprecationWarning, ResourceWarning, FutureWarning):
    for _ in range(2):
        try:
            warnings.warn("some text", kind)
        except Warning as raised:
            print("raised", type(raised).__name__, raised)
for line, module in ((7, None), (8, "named"), (9, "")):
    try:
        if module == "":
            warnings.warn_explicit("Other", UserWarning, "some/deep/file.py", 8)
        else:
            warnings.warn_explicit("Other", UserWarning, "some/deep/file.py", line, module)
    except UserWarning as raised:
        print("raised", raised, line)
warnings.simplefilter("always", FutureWarning)
warnings.warn("filters of the program count more", FutureWarning)
warnings.filterwarnings("error", append=True)
warnings.filterwarnings("ignore", "last.*", module="__main")
warnings.warn("last of all")
warnings.resetwarnings()
warnings.warn("without filters", ResourceWarning)
