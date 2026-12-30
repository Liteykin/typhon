"""What is wrong with texts of code, at the right places in them."""

import sys

eval("1 +")
exec("print('a'\nx = 1")
exec("return 1")
eval("a = 1")
exec("if sys:\nprint(1)")
compile("print(", "x.py", "exec")
