"""`__import__` of a module that isn't there, and a module that is printed."""

print(__import__("numpy").zeros(3))
print(__import__("math"))
