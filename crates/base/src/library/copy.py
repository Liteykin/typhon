# Later: deepcopy(memo)
def ObjectCopy[T](x: T) -> T: ...
def ObjectDeepCopy[T](x: list[T]) -> list[T]: ...

class Error(Exception): pass

error = Error

def copy[T](x: T) -> T:
    return ObjectCopy(x)

# In a list, everything has a place where the new one goes.
def deepcopy[T](x: T) -> T:
    return ObjectDeepCopy([x])[0]
