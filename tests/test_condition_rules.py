"""Truthiness is rejected before emission; boolean operations remain lazy."""

from pathlib import Path

import pytest

from py2rust.compiler.frontend import FrontendError
from py2rust.compiler.pipeline import compile_typed, prepare_typed
from py2rust.compiler.service import ServiceCompiler

from .test_services import parity


@pytest.mark.parametrize(
    "body",
    [
        "if text:\n        return True\n    return False",
        "while text:\n        return True\n    return False",
        "assert text\n    return True",
        "return True if text else False",
        "return not text",
        'result = text or "default"\n    return result == "default"',
        'result = text and "default"\n    return result == "default"',
    ],
)
def test_truthiness_rejected_at_source_boundary(tmp_path: Path, body: str) -> None:
    source = "def check(text: str) -> bool:\n    " + body + "\n"
    path = tmp_path / "truthiness.py"
    with pytest.raises(FrontendError, match="condition.bool: expected bool") as error:
        prepare_typed({"main": (path, source)})
    assert str(path) + ":2:" in str(error.value)


def test_boolean_short_circuit_executes_once(tmp_path: Path, monkeypatch) -> None:
    source = """def event(value: bool) -> bool:
    print(value)
    return value

def fail() -> bool:
    assert False, "must remain unevaluated"
    return False

def check() -> None:
    enabled: bool = True
    disabled: bool = False
    assert enabled or fail()
    assert not (disabled and fail())
    assert event(True) and event(True)
    assert event(False) or event(True)
    assert (1 if enabled else 0) == 1

if __name__ == "__main__":
    check()
"""
    monkeypatch.setattr(
        ServiceCompiler,
        "compile",
        lambda self, text: compile_typed({"main": (tmp_path / "main.py", text)}),
    )
    assert parity(tmp_path, source) == "True\nTrue\nFalse\nTrue\n"


def test_optional_membership_handles_none(tmp_path: Path, monkeypatch) -> None:
    source = """def check() -> None:
    values: set[int] = {1, 2}
    present: int | None = 2
    missing: int | None = 3
    empty: int | None = None
    assert present in values
    assert missing not in values
    assert empty not in values
    assert not (empty in values)

if __name__ == "__main__":
    check()
"""
    monkeypatch.setattr(
        ServiceCompiler,
        "compile",
        lambda self, text: compile_typed({"main": (tmp_path / "main.py", text)}),
    )
    assert parity(tmp_path, source) == ""


def test_optional_collection_membership_borrows_the_container(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    source = """def visible(values: set[tuple[int, int]] | None, key: tuple[int, int]) -> bool:
    return values is not None and key in values

def missing(values: list[int] | None, key: int) -> bool:
    return values is not None and key not in values

def check() -> None:
    assert visible({(2, 4), (3, 5)}, (3, 5))
    assert not visible(None, (3, 5))
    assert missing([5, 6], 7)
    assert not missing(None, 7)
    assert not missing([7], 7)

if __name__ == "__main__":
    check()
"""
    rust = compile_typed({"main": (tmp_path / "main.py", source)})
    assert rust.count('let __container = (values).as_ref().ok_or("expected a value")?;') == 2
    monkeypatch.setattr(ServiceCompiler, "compile", lambda self, text: rust)
    assert parity(tmp_path, source) == ""


def test_truth_checks_borrow_collections_in_python_scope(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    source = """from dataclasses import dataclass
from py2rust.stdlib import Json, json_loads

@dataclass
class Work:
    items: list[int]
    indexed: list[tuple[int, int]] | None = None

def nonempty() -> list[int]:
    print("checked")
    return [1]

def drain(pending: list[int]) -> int:
    total = 0
    while pending and len(pending) > 0:
        total += pending.pop()
    return total

def ready(work: Work, fallback: list[int] | None) -> bool:
    return True if work.items and (bool(fallback) or nonempty()) else False

def matches(work: Work) -> list[int]:
    if work.indexed is None:
        return []
    first = next((value for key, value in work.indexed if key), -1)
    return [first] + [value for key, value in work.indexed if key]

def checked_flag(value: Json, enabled: bool) -> bool:
    return True if value and enabled else False

def use_fallback(items: list[int], fallback: list[int]) -> list[int]:
    return items or fallback

def check() -> None:
    assert not checked_flag(json_loads("false"), True)
    assert checked_flag(json_loads("true"), True)
    assert use_fallback([], [2]) == [2]
    assert use_fallback([1], [2]) == [1]
    assert not bool([0][0])
    assert bool([1][0])
    assert matches(Work([], [(0, 9), (1, 8)])) == [8, 8]
    assert drain([1, 2, 3]) == 6
    assert not ready(Work([]), None)
    assert ready(Work([1]), [])
    assert ready(Work([1]), [2])

if __name__ == "__main__":
    check()
"""
    rust = compile_typed({"main": (tmp_path / "main.py", source)}, python_scope=True)
    assert "!(pending).is_empty()" in rust
    assert "pending.clone()" not in rust
    assert "(*fallback).clone()" not in rust
    assert "fallback.clone()" not in rust
    assert "(work).items.clone()" not in rust
    monkeypatch.setattr(ServiceCompiler, "compile", lambda self, text: rust)
    assert parity(tmp_path, source) == "checked\n"


def test_presence_guard_reuses_dictionary_entry(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    source = """from dataclasses import dataclass

@dataclass
class Entry:
    text: str

@dataclass
class Table:
    entries: dict[int, Entry]

def width(table: Table, key: int) -> int:
    return len(table.entries[key].text) if key in table.entries else -1

def read(items: dict[str, int | None], key: str) -> int | None:
    if key in items:
        return items[key]
    return 17

def replace(items: dict[str, int], key: str) -> int:
    if key in items:
        items[key] = 9
        return items[key]
    return 0

def check() -> None:
    table: Table = Table({1: Entry("hello")})
    assert width(table, 1) == 5
    assert width(table, 2) == -1
    assert read({"present": None}, "present") is None
    assert read({"present": None}, "missing") == 17
    assert replace({"present": 2}, "present") == 9
    assert replace({"present": 2}, "missing") == 0

if __name__ == "__main__":
    check()
"""
    rust = compile_typed({"main": (tmp_path / "main.py", source)})
    assert rust.count("if let Some(__entry_") == 2
    assert rust.count(".contains_key(") == 1
    assert ".get(__key)" in rust
    monkeypatch.setattr(ServiceCompiler, "compile", lambda self, text: rust)
    assert parity(tmp_path, source) == ""
