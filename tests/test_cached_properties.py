"""Typed cached properties use instance storage and share read-only accessors."""

from pathlib import Path

import pytest

from py2rust.compiler.pipeline import compile_typed
from py2rust.compiler.service import ServiceCompiler

from .test_services import parity


def test_cached_property_reuses_instance_and_replacement_has_fresh_storage(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    source = """from dataclasses import dataclass, replace
from functools import cached_property as cached

@dataclass(frozen=True)
class Sample:
    value: int

    @cached
    def items(self) -> tuple[int, ...]:
        print("compute", self.value)
        return (self.value, self.value + 1)

def size(row: Sample) -> int:
    return len(row.items)

def check() -> None:
    row = Sample(7)
    assert size(row) == 2
    assert row.items == (7, 8)
    assert size(row) == 2
    other = replace(row, value=9)
    assert other.items == (9, 10)
    assert row.items == (7, 8)
    assert Sample(7) == row
    assert Sample(7).items == (7, 8)

if __name__ == "__main__":
    check()
"""
    rust = compile_typed({"main": (tmp_path / "main.py", source)})
    assert "rt::CachedProperty<Vec<i64>>" in rust
    assert "__replacement.__py2rust_cache = Default::default();" in rust
    assert "fn __py2rust_borrowed_py__main__Sample__items(" in rust
    monkeypatch.setattr(ServiceCompiler, "compile", lambda self, text: rust)
    assert parity(tmp_path, source) == "compute 7\ncompute 9\ncompute 7\n"


def test_cached_dictionary_writes_are_visible_through_aliases(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    source = """from dataclasses import dataclass, replace
from functools import cached_property

@dataclass(frozen=True)
class Sample:
    marker: int

    @cached_property
    def results(self) -> dict[str, int]:
        print("init", self.marker)
        return {}

def check() -> None:
    row = Sample(1)
    first = row.results
    second = first
    first["a"] = 10
    assert row.results.get("a") == 10
    assert second["a"] == 10
    row.results["b"] = 20
    assert len(second) == 2
    assert "b" in first
    missing: str | None = None
    assert missing not in first
    assert second.pop("a") == 10
    assert "a" not in row.results
    del row.results["b"]
    assert not bool(first)
    assert second.setdefault("keep", 3) == 3
    replacement = replace(row, marker=8)
    assert "keep" not in replacement.results
    assert row.results["keep"] == 3
    first.clear()
    assert len(row.results) == 0

if __name__ == "__main__":
    check()
"""
    rust = compile_typed({"main": (tmp_path / "main.py", source)})
    assert "CachedMap<String, i64>" in rust
    monkeypatch.setattr(ServiceCompiler, "compile", lambda self, text: rust)
    assert parity(tmp_path, source) == "init 1\ninit 8\n"


def test_read_only_result_borrows_caller_storage(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    source = """from dataclasses import dataclass

@dataclass
class Source:
    words: list[str]

def project(source: Source) -> list[str]:
    return source.words

def forward(source: Source) -> list[str]:
    return project(source)

def check() -> None:
    source = Source(["one", "two"])
    assert len(forward(source)) == 2
    for word in forward(source):
        print(word)
    assert any(word == "two" for word in forward(source))
    snapshot = forward(source)
    assert snapshot == source.words

if __name__ == "__main__":
    check()
"""
    rust = compile_typed({"main": (tmp_path / "main.py", source)})
    assert "fn __py2rust_result_view_py__main__project(" in rust
    assert "fn __py2rust_result_view_py__main__forward(" in rust
    assert "__py2rust_result_view_py__main__forward(&source)?).iter()" in rust
    monkeypatch.setattr(ServiceCompiler, "compile", lambda self, text: rust)
    assert parity(tmp_path, source) == "one\ntwo\n"


def test_memoized_collection_shares_iteration_storage(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    source = """from dataclasses import dataclass
from functools import cached_property

@dataclass(frozen=True)
class Book:
    base: int

    @cached_property
    def results(self) -> dict[int, tuple[int, ...]]:
        return {}

    def choices(self, size: int) -> tuple[int, ...]:
        key = size
        cache = self.results
        choices = cache.get(key)
        if choices is None:
            print("compute", size)
            rows: list[int] = [self.base]
            rows.append(size)
            choices = tuple(rows)
            cache[key] = choices
        return choices

def check() -> None:
    source = Book(11)
    assert len(source.choices(2)) == 2
    for value in source.choices(2):
        print(value)
    assert any(value == 11 for value in source.choices(2))
    snapshot = source.choices(2)
    assert snapshot == (11, 2)
    assert source.choices(3) == (11, 3)

if __name__ == "__main__":
    check()
"""
    rust = compile_typed({"main": (tmp_path / "main.py", source)})
    assert "fn __py2rust_shared_result_py__main__Book__choices(" in rust
    assert "cache.get_shared(&__cache_key)" in rust
    assert "__py2rust_shared_result_py__main__Book__choices(&source, 2i64)?).iter()" in rust
    monkeypatch.setattr(ServiceCompiler, "compile", lambda self, text: rust)
    assert parity(tmp_path, source) == "compute 2\n11\n2\ncompute 3\n"


def test_failed_cached_property_access_can_be_retried(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    source = """from dataclasses import dataclass
from functools import cached_property
from py2rust.stdlib import read_text, remove_file, write_text

@dataclass(frozen=True)
class Sample:
    path: str

    @cached_property
    def content(self) -> str:
        print("read")
        return read_text(self.path)

def check() -> None:
    row = Sample("cache-value.txt")
    missing: bool = False
    try:
        row.content
    except Exception:
        missing = True
    assert missing
    write_text(row.path, "cached")
    assert row.content == "cached"
    remove_file(row.path)
    assert row.content == "cached"

if __name__ == "__main__":
    check()
"""
    rust = compile_typed({"main": (tmp_path / "main.py", source)})
    monkeypatch.setattr(ServiceCompiler, "compile", lambda self, text: rust)
    assert parity(tmp_path, source) == "read\nread\n"
