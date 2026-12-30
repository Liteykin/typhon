# The kinds of nodes in a document, and the errors with their numbers.
class Node:
    __module__ = "xml.dom"
    ELEMENT_NODE = 1
    ATTRIBUTE_NODE = 2
    TEXT_NODE = 3
    CDATA_SECTION_NODE = 4
    ENTITY_REFERENCE_NODE = 5
    ENTITY_NODE = 6
    PROCESSING_INSTRUCTION_NODE = 7
    COMMENT_NODE = 8
    DOCUMENT_NODE = 9
    DOCUMENT_TYPE_NODE = 10
    DOCUMENT_FRAGMENT_NODE = 11
    NOTATION_NODE = 12

class DOMException(Exception):
    __module__ = "xml.dom"
    code = 0

    def __init__(self, *args: str) -> None:
        super().__init__()
        if type(self) is DOMException:
            raise RuntimeError("DOMException should not be instantiated directly")
        self._args = ", ".join([repr(one) for one in args])
        self._said = args[0] if len(args) == 1 else f"({self._args})" if args else ""

    def __str__(self) -> str:
        return self._said

    def _get_code(self) -> int:
        return self.code

class IndexSizeErr(DOMException):
    __module__ = "xml.dom"
    code = 1

class DomstringSizeErr(DOMException):
    __module__ = "xml.dom"
    code = 2

class HierarchyRequestErr(DOMException):
    __module__ = "xml.dom"
    code = 3

class WrongDocumentErr(DOMException):
    __module__ = "xml.dom"
    code = 4

class InvalidCharacterErr(DOMException):
    __module__ = "xml.dom"
    code = 5

class NoDataAllowedErr(DOMException):
    __module__ = "xml.dom"
    code = 6

class NoModificationAllowedErr(DOMException):
    __module__ = "xml.dom"
    code = 7

class NotFoundErr(DOMException):
    __module__ = "xml.dom"
    code = 8

class NotSupportedErr(DOMException):
    __module__ = "xml.dom"
    code = 9

class InuseAttributeErr(DOMException):
    __module__ = "xml.dom"
    code = 10

class InvalidStateErr(DOMException):
    __module__ = "xml.dom"
    code = 11

class SyntaxErr(DOMException):
    __module__ = "xml.dom"
    code = 12

class InvalidModificationErr(DOMException):
    __module__ = "xml.dom"
    code = 13

class NamespaceErr(DOMException):
    __module__ = "xml.dom"
    code = 14

class InvalidAccessErr(DOMException):
    __module__ = "xml.dom"
    code = 15

class ValidationErr(DOMException):
    __module__ = "xml.dom"
    code = 16

class UserDataHandler:
    __module__ = "xml.dom"
    NODE_CLONED = 1
    NODE_IMPORTED = 2
    NODE_DELETED = 3
    NODE_RENAMED = 4
