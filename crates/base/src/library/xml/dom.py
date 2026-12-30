# The names that all documents share: the kinds of nodes, and the errors with their numbers.
from builtins.dom import getDOMImplementation, registerDOMImplementation
from builtins.dom_names import DOMException, DomstringSizeErr, HierarchyRequestErr, IndexSizeErr, InuseAttributeErr
from builtins.dom_names import InvalidAccessErr, InvalidCharacterErr, InvalidModificationErr, InvalidStateErr
from builtins.dom_names import NamespaceErr, NoDataAllowedErr, NoModificationAllowedErr, Node, NotFoundErr
from builtins.dom_names import NotSupportedErr, SyntaxErr, UserDataHandler, ValidationErr, WrongDocumentErr

INDEX_SIZE_ERR = 1
DOMSTRING_SIZE_ERR = 2
HIERARCHY_REQUEST_ERR = 3
WRONG_DOCUMENT_ERR = 4
INVALID_CHARACTER_ERR = 5
NO_DATA_ALLOWED_ERR = 6
NO_MODIFICATION_ALLOWED_ERR = 7
NOT_FOUND_ERR = 8
NOT_SUPPORTED_ERR = 9
INUSE_ATTRIBUTE_ERR = 10
INVALID_STATE_ERR = 11
SYNTAX_ERR = 12
INVALID_MODIFICATION_ERR = 13
NAMESPACE_ERR = 14
INVALID_ACCESS_ERR = 15
VALIDATION_ERR = 16
XML_NAMESPACE = "http://www.w3.org/XML/1998/namespace"
XMLNS_NAMESPACE = "http://www.w3.org/2000/xmlns/"
XHTML_NAMESPACE = "http://www.w3.org/1999/xhtml"
EMPTY_NAMESPACE: str | None = None
EMPTY_PREFIX: str | None = None
