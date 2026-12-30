from __future__ import annotations

from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from main import Room


def area(room: Room) -> int:
    return room.size * room.size
