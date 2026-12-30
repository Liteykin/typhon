import sys

sys.path.insert(0, "lib")
print(sys.executable, "json" in sys.modules, sys.getsizeof(3), sys.version_infos)
sys.settrace(None)
