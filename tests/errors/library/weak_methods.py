"""`WeakMethod` needs a method of an object."""

import weakref


class Node:
    pass


weakref.WeakMethod(Node)
weakref.WeakMethod(print)
