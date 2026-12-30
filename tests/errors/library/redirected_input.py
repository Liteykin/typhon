import io
import sys

before = sys.stdout
sys.stdout = io.StringIO()
name = input("Name: ")
sys.stdout = before
print(name)
