"""What of `typing` is a value."""
import typing
from typing import NoDefault, NoExtraItems, reveal_type

print(NoDefault, NoExtraItems, NoDefault is typing.NoDefault)
print(reveal_type(3) + 1, reveal_type("a"), reveal_type([1.5]), reveal_type(None))
print(typing.reveal_type({"a": 1}))
