"""Structural protocol conversion must project fields without cloning whole records."""

from pathlib import Path

from py2rust.compiler.service import ServiceCompiler

from .test_services import parity

SOURCE = """from dataclasses import dataclass
from typing import Protocol

class MapView(Protocol):
    width: int
    wrap: bool
    label: str

class Point(Protocol):
    x: int
    y: int

@dataclass
class World:
    width: int
    wrap: bool
    label: str
    payload: list[int]

@dataclass
class GridPoint:
    x: int
    y: int

@dataclass
class Game:
    world: World
    point: GridPoint

def score(world: MapView, point: Point) -> str:
    return str(world.width + point.x + point.y) + "|" + world.label + ("|wrapped" if world.wrap else "")

def show_world(world: World, point: GridPoint) -> str:
    return score(world, point) + world.label + str(point.x)

def show_game(game: Game) -> str:
    return score(game.world, game.point) + game.world.label + str(game.point.y)

def sum_point(point: Point) -> int:
    return point.x + point.y

def optional() -> GridPoint | None:
    return GridPoint(3, 4)

if __name__ == "__main__":
    world = World(4, True, "left", [1, 2, 3])
    point = GridPoint(2, 1)
    game = Game(world, point)
    print(show_world(world, point))
    print(show_game(game))
    print(str(len(world.payload)) + world.label)
    print(sum_point(optional()))  # type: ignore[arg-type]
    print(sum_point(point))
    print(point.x)
"""


def test_structural_conversion_borrows_source_and_copies_scalar_fields(tmp_path: Path, monkeypatch) -> None:
    from py2rust.compiler.pipeline import compile_typed

    monkeypatch.setattr(
        ServiceCompiler,
        "compile",
        lambda self, source: compile_typed({"main": (tmp_path / "main.py", source)}),
    )
    assert parity(tmp_path, SOURCE) == "7|left|wrappedleft2\n7|left|wrappedleft1\n3left\n7\n3\n2\n"
    code = (tmp_path / "rust/src/main.rs").read_text()
    assert "let __structural_value = world;" in code
    assert "let __structural_value = point;" in code
    assert "let __structural_value = &py__main__point;" in code
    assert "let __structural_value = (*world).clone();" not in code
    assert "let __structural_value = (*point).clone();" not in code
    assert "let __structural_value = (game).world.clone();" not in code
    assert "let __structural_value = (game).point.clone();" not in code
    assert "width: (__structural_value).width," in code
    assert "wrap: (__structural_value).wrap," in code
    assert "x: (__structural_value).x," in code
    assert "y: (__structural_value).y" in code
    assert "label: (__structural_value).label.clone()" in code
    assert '.as_ref().ok_or("expected a value")?).clone()' not in code


LIST_SOURCE = """from dataclasses import dataclass

@dataclass
class GridPoint:
    x: int
    y: int
    label: str

@dataclass
class Point:
    x: int
    y: int
    label: str

def total(points: list[Point]) -> int:
    result: int = 0
    for point in points:
        result = result + point.x + point.y
    return result

if __name__ == "__main__":
    points: list[GridPoint] = [GridPoint(2, 1, "a"), GridPoint(1, 1, "b")]
    print(total(points))
    print(len(points))
"""


def test_legacy_structural_list_conversion_borrows_source(tmp_path: Path) -> None:
    assert parity(tmp_path, LIST_SOURCE) == "5\n2\n"
    code = (tmp_path / "rust/src/main.rs").read_text()
    assert "(points.clone()).into_iter().map" not in code
    assert "x: __item.x," in code
    assert "y: __item.y," in code
    assert "label: __item.label.clone()" in code
