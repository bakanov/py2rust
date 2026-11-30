"""Read-only record operations can participate in the typed nonmutation proof."""

from pathlib import Path

from py2rust.compiler.pipeline import prepare_typed

SOURCE = """from dataclasses import dataclass
from py2rust.stdlib import FileHandle

@dataclass
class Tile:
    x: int
    y: int

    def sum(self) -> int:
        return self.x + self.y

def score(tile: Tile) -> int:
    return tile.sum()

def absolute(value: int) -> int:
    return abs(value)

@dataclass
class Holder:
    handle: FileHandle

def resource(holder: Holder) -> int:
    return 1

def mutate(tile: Tile) -> None:
    tile.x = 1
"""


def test_record_readers_and_absolute_values_are_nonmutating(tmp_path: Path) -> None:
    program = prepare_typed({"main": (tmp_path / "main.py", SOURCE)})
    decisions = {item.function: item for item in program.memory.functions}
    assert decisions["main.Tile.sum"].nonmutating
    assert decisions["main.score"].nonmutating
    assert decisions["main.absolute"].nonmutating
    assert not decisions["main.resource"].nonmutating
    assert not decisions["main.mutate"].nonmutating
