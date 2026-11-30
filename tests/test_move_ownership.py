"""Last-use structural sources should move fields instead of cloning them."""

from pathlib import Path

from py2rust.compiler.service import ServiceCompiler

from .test_services import parity

SOURCE = """from dataclasses import dataclass
from typing import Protocol

class MapView(Protocol):
    label: str

class Point(Protocol):
    x: int
    y: int

@dataclass
class GridPoint:
    x: int
    y: int

@dataclass
class World:
    label: str
    payload: list[int]

def show(world: MapView) -> str:
    return world.label

def consume() -> str:
    world = World("last", [1, 2, 3])
    return show(world)

def sum_point(point: Point) -> int:
    return point.x + point.y

def optional() -> GridPoint | None:
    return GridPoint(3, 4)

def consume_optional() -> int:
    point = optional()
    return sum_point(point)  # type: ignore[arg-type]

if __name__ == "__main__":
    print(consume())
    print(consume_optional())
"""


def test_last_use_structural_source_moves_fields(tmp_path: Path, monkeypatch) -> None:
    from py2rust.compiler.pipeline import compile_typed

    monkeypatch.setattr(
        ServiceCompiler,
        "compile",
        lambda self, source: compile_typed({"main": (tmp_path / "main.py", source)}),
    )
    assert parity(tmp_path, SOURCE) == "last\n7\n"
    code = (tmp_path / "rust/src/main.rs").read_text()
    assert "let __structural_value = world;" in code
    assert "label: (__structural_value).label" in code
    assert "label: (__structural_value).label.clone()" not in code
    assert "let __structural_optional = point;" in code
    assert "__structural_optional).as_ref()" not in code
