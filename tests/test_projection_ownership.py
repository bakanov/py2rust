"""Optional record arguments should borrow through the callee's read-only ABI."""

from pathlib import Path

from py2rust.compiler.service import ServiceCompiler

from .test_services import parity

SOURCE = """from dataclasses import dataclass

@dataclass
class Tile:
    x: int
    y: int

@dataclass
class Game:
    tile: Tile | None

def read(tile: Tile) -> int:
    return tile.x + tile.y

def optional() -> Tile | None:
    return Tile(3, 4)

if __name__ == "__main__":
    tile: Tile | None = Tile(1, 2)
    game = Game(tile)
    print(read(tile))  # type: ignore[arg-type]
    print(read(game.tile))  # type: ignore[arg-type]
    print(read(optional()))  # type: ignore[arg-type]
    print(read(tile))  # type: ignore[arg-type]
"""


def test_optional_record_arguments_borrow_without_unwrap_clones(tmp_path: Path, monkeypatch) -> None:
    from py2rust.compiler.pipeline import compile_typed

    monkeypatch.setattr(
        ServiceCompiler,
        "compile",
        lambda self, source: compile_typed({"main": (tmp_path / "main.py", source)}),
    )
    assert parity(tmp_path, SOURCE) == "3\n3\n7\n3\n"
    code = (tmp_path / "rust/src/main.rs").read_text()
    assert '.as_ref().ok_or("expected a value")?).clone()' not in code
    assert "let __structural_optional" not in code
