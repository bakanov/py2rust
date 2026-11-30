"""Owned temporary iteration sources should move items instead of cloning them again."""

from pathlib import Path

from py2rust.compiler.service import ServiceCompiler

from .test_services import parity

SOURCE = """from dataclasses import dataclass

@dataclass
class Item:
    label: str

@dataclass
class Game:
    items: list[Item]

def build() -> list[Item]:
    return [Item("a"), Item("b")]

def labels(items: list[Item]) -> list[str]:
    return [item.label for item in items]

def computed() -> list[str]:
    return [item.label for item in build()]

def first(items: list[Item]) -> str:
    return next((item.label for item in items), "none")

def borrowed_labels(game: Game) -> list[str]:
    return [item.label for item in game.items]

def borrowed_first(game: Game) -> str:
    return next((item.label for item in game.items), "none")

if __name__ == "__main__":
    items = build()
    print(",".join(labels(items)))
    print(",".join(computed()))
    print(first(items))
    print(first([]))
    print(len(items))
    game = Game(build())
    print(",".join(borrowed_labels(game)))
    print(borrowed_first(game))
    print(len(game.items))
"""


def test_owned_comprehension_sources_are_consumed(tmp_path: Path, monkeypatch) -> None:
    from py2rust.compiler.pipeline import compile_typed

    monkeypatch.setattr(
        ServiceCompiler,
        "compile",
        lambda self, source: compile_typed({"main": (tmp_path / "main.py", source)}),
    )
    assert parity(tmp_path, SOURCE) == "a,b\na,b\na\nnone\n2\na,b\na\n2\n"
    code = (tmp_path / "rust/src/main.rs").read_text()
    assert ".iter().cloned()" not in code
    assert "__comprehension_source_" in code
    assert ".into_iter()" in code
    assert "= &(game).items;" in code
    assert "= (game).items.clone();" not in code


UNKNOWN_SOURCE = """from dataclasses import dataclass

@dataclass
class Item:
    label: str

def effect(items: list[Item]) -> bool:
    print("effect")
    return True

def labels(items: list[Item]) -> list[str]:
    return [item.label for item in items if effect(items)]

if __name__ == "__main__":
    print(",".join(labels([Item("a"), Item("b")])))
"""


def test_unproven_comprehension_effects_keep_owned_snapshot(tmp_path: Path, monkeypatch) -> None:
    from py2rust.compiler.pipeline import compile_typed

    monkeypatch.setattr(
        ServiceCompiler,
        "compile",
        lambda self, source: compile_typed({"main": (tmp_path / "main.py", source)}),
    )
    assert parity(tmp_path, UNKNOWN_SOURCE) == "effect\neffect\na,b\n"
    code = (tmp_path / "rust/src/main.rs").read_text()
    assert "let __comprehension_source_" in code
    assert " = (items.to_vec());" in code
