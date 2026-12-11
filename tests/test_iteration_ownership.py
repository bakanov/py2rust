"""Owned temporary iteration sources should move items instead of cloning them again."""

from pathlib import Path

import pytest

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


def test_fixed_tuple_iteration_uses_stack_arrays(tmp_path: Path, monkeypatch) -> None:
    from py2rust.compiler.pipeline import compile_typed

    source = """from dataclasses import dataclass

DIRECTIONS: tuple[int, ...] = (2, 4)

@dataclass
class Entry:
    text: str

def source() -> tuple[int, int]:
    print("source")
    return (3, 5)

def start() -> int:
    print("start")
    return 7

def collect(items: tuple[Entry, Entry]) -> list[str]:
    return [item.text for item in items if item.text != ""]

def first(items: tuple[Entry, Entry]) -> str:
    return next((item.text for item in items if item.text != ""), "missing")

def mapped() -> list[int]:
    return [number + 1 for number in source()]

def numbered() -> list[tuple[int, int]]:
    return [pair for pair in enumerate(source(), start())]

def indices() -> list[int]:
    return [index + number for index, number in enumerate(DIRECTIONS)]

def direct(items: tuple[Entry, Entry]) -> str:
    result = ""
    for item in items:
        result += item.text
    return result

def check() -> None:
    pair = (Entry(""), Entry("second"))
    assert collect(pair) == ["second"]
    assert first(pair) == "second"
    assert first((Entry(""), Entry(""))) == "missing"
    assert mapped() == [4, 6]
    assert numbered() == [(7, 3), (8, 5)]
    assert indices() == [2, 5]
    assert direct(pair) == "second"

if __name__ == "__main__":
    check()
"""
    rust = compile_typed({"main": (tmp_path / "main.py", source)})
    assert "[&__tuple_items.0, &__tuple_items.1]" in rust
    assert "[__tuple_items.0, __tuple_items.1]" in rust
    assert "vec![__tuple_value.0.clone(), __tuple_value.1.clone()]" not in rust
    assert ".iter().copied().enumerate()" in rust
    monkeypatch.setattr(ServiceCompiler, "compile", lambda self, text: rust)
    assert parity(tmp_path, source) == "source\nsource\nstart\n"


def test_comprehension_reductions_preserve_laziness_and_eagerness(tmp_path: Path, monkeypatch) -> None:
    from py2rust.compiler.pipeline import compile_typed

    source = """from py2rust.stdlib import Json, json_int

def keep(value: int) -> bool:
    print("filter", value)
    return value != 0

def check(value: int) -> bool:
    print("check", value)
    assert value < 3, "late failure"
    return value == 1

def source(value: int) -> list[int]:
    print("source", value)
    return [value, value + 1]

def run() -> None:
    assert any(check(item) for item in [0, 1, 3] if keep(item))
    assert not all(check(item) for item in [0, 3])
    assert any(check(value) for start in [0, 3] for value in source(start))
    empty: list[int] = []
    assert not any(item for item in empty)
    assert all(item for item in empty)
    try:
        any([check(item) for item in [1, 3]])
    except Exception:
        print("caught eager failure")
    assert sum(value for start in [1, 2] for value in source(start) if value > 1) == 7
    assert sum(value == 2 for value in [1, 2, 2]) == 2
    assert sum(value for value in [1.5, 2.5]) == 4.0
    report: dict[str, Json] = {"total": sum(value for value in [1, 2])}
    assert json_int(report["total"]) == 3

if __name__ == "__main__":
    run()
"""
    rust = compile_typed({"main": (tmp_path / "main.py", source)})
    assert "break '__comprehension_result_" in rust
    assert "Vec<bool>" not in rust
    assert "Vec<f64>" not in rust
    monkeypatch.setattr(ServiceCompiler, "compile", lambda self, text: rust)
    assert parity(tmp_path, source) == (
        "filter 0\nfilter 1\ncheck 1\ncheck 0\nsource 0\ncheck 0\ncheck 1\n"
        "check 1\ncheck 3\ncaught eager failure\nsource 1\nsource 2\n"
    )


def test_dead_containers_transfer_owned_entries(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    from py2rust.compiler.pipeline import compile_typed

    source = """def labels() -> list[str]:
    labels_by_id: dict[int, str] = {2: "two", 1: "one"}
    return list(labels_by_id.values())

def pairs() -> list[tuple[str, int]]:
    return list({"second": 2, "first": 1}.items())

def keep() -> list[str]:
    table: dict[int, str] = {2: "two", 1: "one"}
    result: list[str] = list(table.values())
    assert len(table) == 2
    return result

def keys() -> list[str]:
    table: dict[str, int] = {"second": 2, "first": 1}
    return [key for key in table if key != ""]

def first() -> str:
    table: dict[str, int] = {"second": 2, "first": 1}
    return next((key for key in table if key != ""), "missing")

def check() -> None:
    assert labels() == ["two", "one"]
    assert pairs() == [("second", 2), ("first", 1)]
    assert keep() == ["two", "one"]
    assert keys() == ["second", "first"]
    assert first() == "second"

if __name__ == "__main__":
    check()
"""
    rust = compile_typed({"main": (tmp_path / "main.py", source)})
    assert "(labels_by_id).into_values().collect::<Vec<_>>()" in rust
    assert ".into_iter().collect::<Vec<_>>()" in rust
    assert "(table).values().cloned().collect::<Vec<_>>()" in rust
    assert rust.count(".into_keys()") == 2
    assert "table.clone().values()" not in rust
    monkeypatch.setattr(ServiceCompiler, "compile", lambda self, text: rust)
    assert parity(tmp_path, source) == ""


def test_loop_scratch_reuses_only_nonescaping_scalar_lists(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    from py2rust.compiler.pipeline import compile_typed

    source = """def total() -> int:
    result: int = 0
    for i in range(5):
        if i == 2:
            continue
        scratch: list[int] = []
        scratch.append(i)
        if i == 3:
            continue
        for item in scratch:
            result += item
    return result

def count() -> int:
    remaining: int = 4
    result: int = 0
    while remaining > 0:
        local: list[int] = []
        local.append(remaining)
        result += len(local)
        remaining -= 1
    return result

def snapshots() -> list[list[int]]:
    result: list[list[int]] = []
    for i in range(3):
        part: list[int] = []
        part.append(i)
        result.append(part)
    return result

def rebound() -> int:
    result: int = 0
    for i in range(3):
        part: list[int] = []
        size: int = len(part := [i])
        result += size + part[0]
    return result

def check() -> None:
    assert total() == 5
    assert count() == 4
    assert snapshots() == [[0], [1], [2]]
    assert rebound() == 6

if __name__ == "__main__":
    check()
"""
    rust = compile_typed({"main": (tmp_path / "main.py", source)})
    assert rust.count(".clear();") == 2
    assert "part__block_2.clear()" not in rust
    monkeypatch.setattr(ServiceCompiler, "compile", lambda self, text: rust)
    assert parity(tmp_path, source) == ""


def test_exact_comprehension_capacity_evaluates_source_once(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    from py2rust.compiler.pipeline import compile_typed

    source = """def numbers() -> list[int]:
    print("source")
    return [1, 2]

def transform(value: int) -> int:
    print("item", value)
    return value * 10

def exact() -> list[int]:
    return [transform(value) for value in numbers()]

def pair() -> list[int]:
    return [value * 10 for value in (1, 2)]

def filtered() -> list[int]:
    return [value for value in numbers() if value == 2]

def nested() -> list[int]:
    return [x + y for x in (1, 2) for y in (1, 2)]

def check() -> None:
    assert exact() == [10, 20]
    assert pair() == [10, 20]
    assert filtered() == [2]
    assert nested() == [2, 3, 3, 4]

if __name__ == "__main__":
    check()
"""
    rust = compile_typed({"main": (tmp_path / "main.py", source)})
    assert rust.count("Vec::with_capacity(") == 2
    assert "Vec::with_capacity(2)" in rust
    assert rust.count("Vec::new()") == 2
    monkeypatch.setattr(ServiceCompiler, "compile", lambda self, text: rust)
    assert parity(tmp_path, source) == "source\nitem 1\nitem 2\nsource\n"
