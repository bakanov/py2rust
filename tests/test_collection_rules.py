"""Collection rules preserve effects even when the result is statically known."""

from pathlib import Path

import pytest

from py2rust.compiler import pipeline, service

from .test_services import parity

SOURCE = """LOOKUP: dict[str, list[int]] = {"values": [1, 2, 3]}

def pair() -> tuple[int, str]:
    print("pair evaluated")
    return (1, "text")

def failed_pair() -> tuple[int, str]:
    assert False, "expected failure"
    return (0, "")

def check() -> None:
    assert len(pair()) == 2
    try:
        len(failed_pair())
    except Exception:
        print("caught call")
    pairs: list[tuple[int, str]] = [(1, "value")]
    try:
        len(pairs[2])
    except Exception:
        print("caught index")
    assert len("é😀") == 2
    assert len("é😀".encode()) == 6
    assert list(bytes([0, 128, 255])) == [0, 128, 255]
    original: list[int] = [1, 2]
    snapshot: list[int] = list(original)
    original.append(3)
    assert snapshot == [1, 2]
    mapping: dict[str, int] = {"b": 2, "a": 1}
    assert list(mapping) == ["b", "a"]
    assert list((4, 5)) == [4, 5]
    groups: dict[int, list[int]] = {}
    groups.setdefault(1, []).append(2)
    groups.setdefault(1, []).extend([3, 4])
    assert groups == {1: [2, 3, 4]}
    borders: dict[int, set[tuple[int, int]]] = {}
    borders.setdefault(1, {(2, 4)}).add((3, 5))
    borders.setdefault(1, {(9, 9)}).add((2, 4))
    borders.setdefault(2, set()).add((6, 8))
    assert borders == {1: {(2, 4), (3, 5)}, 2: {(6, 8)}}
    sizes: dict[int, set[int]] = {}
    sizes.setdefault(1, set()).add(len(sizes))
    sizes.setdefault(2, set()).add(len(sizes))
    assert sizes == {1: {1}, 2: {2}}
    assert LOOKUP["values"][1] == 2
    assert tuple(original) == (1, 2, 3)
    print("collections passed")

if __name__ == "__main__":
    check()
"""


@pytest.mark.parametrize("optimize", [False, True])
def test_collection_rules_execute(tmp_path: Path, monkeypatch, optimize: bool) -> None:
    original = service.ServiceCompiler.__init__

    def initialize(self, *args, **kwargs) -> None:
        kwargs["optimize"] = optimize
        original(self, *args, **kwargs)
        return

    monkeypatch.setattr(service.ServiceCompiler, "__init__", initialize)
    monkeypatch.setattr(
        service.ServiceCompiler,
        "compile",
        lambda self, source: pipeline.compile_typed({"main": (tmp_path / "main.py", source)}),
    )
    assert parity(tmp_path, SOURCE) == "pair evaluated\ncaught call\ncaught index\ncollections passed\n"
    return
