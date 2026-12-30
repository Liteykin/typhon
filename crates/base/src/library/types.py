# Later: BuiltinFunctionType BuiltinMethodType CapsuleType CellType ClassMethodDescriptorType CodeType DynamicClassAttribute FrameLocalsProxyType FunctionType GenericAlias GetSetDescriptorType LambdaType LazyImportType MemberDescriptorType MethodDescriptorType MethodType MethodWrapperType ModuleType NotImplementedType UnionType WrapperDescriptorType coroutine get_original_bases new_class prepare_class resolve_bases
# Classes that Python has without a name of their own among the built-ins.
from builtins.functions import _dict_items, _dict_keys, _dict_values
from typing import Any, Iterable, Iterator, Mapping, Self, final

def ObjectCopy[T](x: T) -> T: ...

# An object with the attributes that it was made with, and any others.
class SimpleNamespace:
    def __init__(self, attributes: dict[str, Any] | None = None, /, **kwargs: Any) -> None:
        all: dict[str, Any] = {} if attributes is None else attributes.copy()
        all.update(kwargs)
        self.__attributes__ = all
        # One can have itself as an attribute.
        self._is_shown = False

    def __getattr__(self, name: str) -> Any:
        if name not in self.__attributes__:
            raise AttributeError(self._lacks(name))
        return self.__attributes__[name]

    def __setattr__(self, name: str, value: Any) -> None:
        self.__attributes__[name] = value

    def __delattr__(self, name: str) -> None:
        if name not in self.__attributes__:
            raise AttributeError(self._lacks(name))
        del self.__attributes__[name]

    def _lacks(self, name: str) -> str:
        own = type(self).__name__
        return f"'{'types.' if own == 'SimpleNamespace' else ''}{own}' object has no attribute '{name}'"

    def __repr__(self) -> str:
        own = type(self).__name__
        own = "namespace" if own == "SimpleNamespace" else own
        if self._is_shown:
            return f"{own}(...)"
        self._is_shown = True
        try:
            return f"{own}({', '.join([f'{name}={value!r}' for name, value in self.__attributes__.items()])})"
        finally:
            self._is_shown = False

    def __eq__(self, other: SimpleNamespace) -> bool:
        return self.__attributes__ == other.__attributes__

    def __replace__(self, /, **changes: Any) -> Self:
        new = ObjectCopy(self)
        new.__attributes__.update(changes)
        return new

def SimpleNamespace(items: Iterable[tuple[str, Any]], /, **kwargs: Any) -> SimpleNamespace:
    return SimpleNamespace(dict(items) | kwargs)

def _attributes_of(space: SimpleNamespace) -> dict[str, Any]:
    return space.__attributes__

# A dictionary that whoever gets this can't change. It sees every change of the others.
@final
class mappingproxy[K, V]:
    def __init__(self, mapping: dict[K, V], /) -> None:
        self._items = mapping

    def __getitem__(self, key: K) -> V:
        return self._items[key]

    def __len__(self) -> int:
        return len(self._items)

    def __contains__(self, key: K) -> bool:
        return key in self._items

    def __iter__(self) -> Iterator[K]:
        yield from self._items

    def __reversed__(self) -> Iterator[K]:
        yield from reversed(self._items)

    def __str__(self) -> str:
        return str(self._items)

    def __repr__(self) -> str:
        return f"mappingproxy({self._items})"

    def __eq__(self, other: mappingproxy[K, V]) -> bool:
        return self._items == other._items

    def __eq__(self, other: dict[K, V]) -> bool:
        return self._items == other

    def __or__(self, other: mappingproxy[K, V]) -> dict[K, V]:
        return self._items | other._items

    def __or__(self, other: dict[K, V]) -> dict[K, V]:
        return self._items | other

    def __ror__(self, other: dict[K, V]) -> dict[K, V]:
        return other | self._items

    def _dict(self) -> dict[K, V]:
        return self._items

    def copy(self) -> dict[K, V]:
        return self._items.copy()

    def get(self, key: K, default: V, /) -> V:
        return self._items.get(key, default)

    def get(self, key: K, default: V | None = None, /) -> V | None:
        return self._items.get(key, default)

    def keys(self) -> _dict_keys[K, V]:
        return _dict_keys(self._items)

    def values(self) -> _dict_values[K, V]:
        return _dict_values(self._items)

    def items(self) -> _dict_items[K, V]:
        return _dict_items(self._items)

def mappingproxy[K, V](mapping: mappingproxy[K, V], /) -> mappingproxy[K, V]:
    return mappingproxy(mapping._items)
