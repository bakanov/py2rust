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
