//! What `dir` lists for the types that Python has itself. For the classes of a program the checker
//! finds out.

/// What everything has.
pub const OBJECT: &str = "\
    __class__ __delattr__ __dir__ __doc__ __eq__ __format__ __ge__ __getattribute__ __getstate__ __gt__ \
    __hash__ __init__ __init_subclass__ __le__ __lt__ __ne__ __new__ __reduce__ __reduce_ex__ __repr__ \
    __setattr__ __sizeof__ __str__ __subclasshook__";

/// What exceptions have besides.
pub const EXCEPTION: &str = "\
    __cause__ __context__ __dict__ __setstate__ __suppress_context__ __traceback__ add_note args \
    with_traceback";

/// What functions have.
pub const FUNCTION: &str = "\
    __annotate__ __annotations__ __builtins__ __call__ __class__ __closure__ __code__ __defaults__ __delattr__ \
    __dict__ __dir__ __doc__ __eq__ __format__ __ge__ __get__ __getattribute__ __getstate__ __globals__ \
    __gt__ __hash__ __init__ __init_subclass__ __kwdefaults__ __le__ __lt__ __module__ __name__ __ne__ \
    __new__ __qualname__ __reduce__ __reduce_ex__ __repr__ __setattr__ __sizeof__ __str__ __subclasshook__ \
    __type_params__";

/// What classes have that `dir` doesn't list.
pub const TYPE: &str = "\
    __base__ __bases__ __basicsize__ __call__ __dictoffset__ __flags__ __instancecheck__ __itemsize__ __mro__ \
    __name__ __or__ __prepare__ __qualname__ __ror__ __subclasscheck__ __subclasses__ __text_signature__ \
    __type_params__ __weakrefoffset__ mro";

/// What the members of all enums have besides.
pub const MEMBER: &str = "\
    __copy__ __deepcopy__ __dict__ __firstlineno__ __module__ __objclass__ __static_attributes__ __weakref__ \
    _add_alias_ _add_value_alias_ _generate_next_value_ _hashable_values_ _member_map_ _member_names_ \
    _member_type_ _missing_ _new_member_ _sort_order_ _unhashable_values_ _unhashable_values_map_ _use_args_ \
    _value2member_map_ _value_repr_";

/// What enums themselves have.
pub const ENUM: &str = "\
    __annotate__ __annotations__ __base__ __bases__ __basicsize__ __bool__ __call__ __contains__ __copy__ \
    __deepcopy__ __dict__ __dictoffset__ __firstlineno__ __flags__ __getitem__ __instancecheck__ \
    __itemsize__ __iter__ __len__ __members__ __module__ __mro__ __name__ __or__ __prepare__ __qualname__ \
    __reversed__ __ror__ __signature__ __static_attributes__ __subclasscheck__ __subclasses__ \
    __text_signature__ __type_params__ __weakref__ __weakrefoffset__ _add_alias_ _add_member_ \
    _add_value_alias_ _check_for_existing_members_ _convert_ _create_ _find_data_repr_ _find_data_type_ \
    _find_new_ _generate_next_value_ _get_mixins_ _hashable_values_ _member_map_ _member_names_ \
    _member_type_ _missing_ _new_member_ _unhashable_values_ _unhashable_values_map_ _use_args_ \
    _value2member_map_ _value_repr_ mro";

/// What flags and their members have besides.
pub const FLAG: &str = "\
    __and__ __bool__ __contains__ __invert__ __iter__ __len__ __or__ __rand__ __ror__ __rxor__ __xor__ \
    _all_bits_ _boundary_ _flag_mask_ _get_value _inverted_ _iter_member_ _iter_member_by_def_ \
    _iter_member_by_value_ _numeric_repr_ _singles_mask_";

/// What the values of these types have besides.
const TYPES: [(&str, &str); 18] = [
    (
        "_lru_cache_wrapper",
        "__annotate__ __call__ __copy__ __deepcopy__ __dict__ __get__ __module__ __name__ __qualname__ \
         __type_params__ __wrapped__ cache_clear cache_info cache_parameters",
    ),
    (
        "int",
        "__abs__ __add__ __and__ __bool__ __ceil__ __divmod__ __float__ __floor__ __floordiv__ __getnewargs__ \
         __index__ __int__ __invert__ __lshift__ __mod__ __mul__ __neg__ __or__ __pos__ __pow__ __radd__ \
         __rand__ __rdivmod__ __rfloordiv__ __rlshift__ __rmod__ __rmul__ __ror__ __round__ __rpow__ \
         __rrshift__ __rshift__ __rsub__ __rtruediv__ __rxor__ __sub__ __truediv__ __trunc__ __xor__ \
         as_integer_ratio bit_count bit_length conjugate denominator from_bytes imag is_integer numerator \
         real to_bytes",
    ),
    (
        "float",
        "__abs__ __add__ __bool__ __ceil__ __divmod__ __float__ __floor__ __floordiv__ __getformat__ \
         __getnewargs__ __int__ __mod__ __mul__ __neg__ __pos__ __pow__ __radd__ __rdivmod__ __rfloordiv__ \
         __rmod__ __rmul__ __round__ __rpow__ __rsub__ __rtruediv__ __sub__ __truediv__ __trunc__ \
         as_integer_ratio conjugate from_number fromhex hex imag is_integer real",
    ),
    (
        "str",
        "__add__ __contains__ __getitem__ __getnewargs__ __iter__ __len__ __mod__ __mul__ __rmod__ __rmul__ \
         capitalize casefold center count encode endswith expandtabs find format format_map index isalnum \
         isalpha isascii isdecimal isdigit isidentifier islower isnumeric isprintable isspace istitle isupper \
         join ljust lower lstrip maketrans partition removeprefix removesuffix replace rfind rindex rjust \
         rpartition rsplit rstrip split splitlines startswith strip swapcase title translate upper zfill",
    ),
    (
        "bytes",
        "__add__ __buffer__ __bytes__ __contains__ __getitem__ __getnewargs__ __iter__ __len__ __mod__ \
         __mul__ __rmod__ __rmul__ capitalize center count decode endswith expandtabs find fromhex hex index \
         isalnum isalpha isascii isdigit islower isspace istitle isupper join ljust lower lstrip maketrans \
         partition removeprefix removesuffix replace rfind rindex rjust rpartition rsplit rstrip split \
         splitlines startswith strip swapcase title translate upper zfill",
    ),
    (
        "list",
        "__add__ __class_getitem__ __contains__ __delitem__ __getitem__ __iadd__ __imul__ __iter__ __len__ \
         __mul__ __reversed__ __rmul__ __setitem__ append clear copy count extend index insert pop remove \
         reverse sort",
    ),
    (
        "tuple",
        "__add__ __class_getitem__ __contains__ __getitem__ __getnewargs__ __iter__ __len__ __mul__ __rmul__ \
         count index",
    ),
    (
        "dict",
        "__class_getitem__ __contains__ __delitem__ __getitem__ __ior__ __iter__ __len__ __or__ __reversed__ \
         __ror__ __setitem__ clear copy fromkeys get items keys pop popitem setdefault update values",
    ),
    (
        "set",
        "__and__ __class_getitem__ __contains__ __iand__ __ior__ __isub__ __iter__ __ixor__ __len__ __or__ \
         __rand__ __ror__ __rsub__ __rxor__ __sub__ __xor__ add clear copy difference difference_update \
         discard intersection intersection_update isdisjoint issubset issuperset pop remove \
         symmetric_difference symmetric_difference_update union update",
    ),
    (
        "bytearray",
        "__add__ __alloc__ __buffer__ __contains__ __delitem__ __getitem__ __iadd__ __imul__ __iter__ __len__ \
         __mod__ __mul__ __release_buffer__ __rmod__ __rmul__ __setitem__ append capitalize center clear copy \
         count decode endswith expandtabs extend find fromhex hex index insert isalnum isalpha isascii isdigit \
         islower isspace istitle isupper join ljust lower lstrip maketrans partition pop remove removeprefix \
         removesuffix replace resize reverse rfind rindex rjust rpartition rsplit rstrip split splitlines \
         startswith strip swapcase take_bytes title translate upper zfill",
    ),
    (
        "complex",
        "__abs__ __add__ __bool__ __complex__ __getnewargs__ __mul__ __neg__ __pos__ __pow__ __radd__ __rmul__ \
         __rpow__ __rsub__ __rtruediv__ __sub__ __truediv__ conjugate from_number imag real",
    ),
    (
        "frozendict",
        "__class_getitem__ __contains__ __getitem__ __getnewargs__ __iter__ __len__ __or__ __reversed__ __ror__ \
         copy fromkeys get items keys values",
    ),
    (
        "frozenset",
        "__and__ __class_getitem__ __contains__ __iter__ __len__ __or__ __rand__ __ror__ __rsub__ __rxor__ \
         __sub__ __xor__ copy difference intersection isdisjoint issubset issuperset symmetric_difference union",
    ),
    (
        "memoryview",
        "__buffer__ __class_getitem__ __delitem__ __enter__ __exit__ __getitem__ __iter__ __len__ \
         __release_buffer__ __setitem__ _from_flags c_contiguous cast contiguous count f_contiguous format hex \
         index itemsize nbytes ndim obj readonly release shape strides suboffsets tobytes tolist toreadonly",
    ),
    ("range", "__bool__ __contains__ __getitem__ __iter__ __len__ __reversed__ count index start step stop"),
    ("slice", "__class_getitem__ indices start step stop"),
    ("NoneType", "__bool__"),
    ("sentinel", "__copy__ __deepcopy__ __module__ __name__ __or__ __ror__"),
];

/// Those of one of these types, in their order.
pub fn of_type(name: &str) -> Option<Vec<&'static str>> {
    // Python counts a `bool` as a number.
    let name = if name == "bool" { "int" } else { name };
    let own = TYPES.iter().find(|of| of.0 == name)?.1;
    let mut all: Vec<&str> = OBJECT.split(' ').chain(own.split(' ')).collect();
    all.sort_unstable();
    Some(all)
}
