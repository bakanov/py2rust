"""Executable parity for ownership and iteration optimizations."""

from pathlib import Path

import pytest

from py2rust.compiler.pipeline import compile_typed
from py2rust.compiler.service import ServiceCompiler

from .test_services import parity


def test_nested_calls_preserve_captured_container_writes(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    source = """def run() -> None:
    memo: dict[int, int] = {}
    history: list[int] = []

    def store(key: int, value: int) -> None:
        memo[key] = value
        history.append(key)

    def visit(key: int, result: int) -> int:
        if key not in memo:
            store(key, result)
        return memo[key]

    def count_before_append(items: list[int]) -> int:
        before = len(items)
        history.append(9)
        return before

    print(visit(3, 5))
    print(visit(result=9, key=3))
    print(visit(4, 7))
    print(len(memo), len(history))
    assert history == [3, 4]
    print(count_before_append(history), len(history))

if __name__ == "__main__":
    run()
"""
    rust = compile_typed({"main": (tmp_path / "main.py", source)})
    assert "&mut indexmap::IndexMap<i64, i64>" in rust
    assert "&mut *memo" in rust
    monkeypatch.setattr(ServiceCompiler, "compile", lambda self, text: rust)
    assert parity(tmp_path, source) == "5\n5\n7\n2 2\n2 3\n"


def test_enumerate_streams_into_immediate_consumers(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    source = """def numbers() -> list[int]:
    print("source")
    return [3, 5, 7]

def start() -> int:
    print("start")
    return 2

def mask() -> int:
    return sum(index + value for index, value in enumerate(numbers(), start()) if value > 3)

def run() -> None:
    assert mask() == 19
    assert next((index for index, character in enumerate("世a") if character == "a"), -1) == 1
    for index, value in enumerate((5, 7), -1):
        print(index, value)
    stored = list(enumerate([5, 7]))
    assert stored == [(0, 5), (1, 7)]

if __name__ == "__main__":
    run()
"""
    rust = compile_typed({"main": (tmp_path / "main.py", source)})
    mask = rust.split("fn py__main__mask(", 1)[1].split("\nfn ", 1)[0]
    assert ".enumerate()" in mask
    assert ".collect::<Vec<_>>()" not in mask
    monkeypatch.setattr(ServiceCompiler, "compile", lambda self, text: rust)
    assert parity(tmp_path, source) == "source\nstart\n-1 5\n0 7\n"


def test_dictionary_entry_mutation_uses_scoped_reference(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    source = """def run() -> None:
    table: dict[int, set[int]] = {1: {3}}
    key = 1
    entry = table[key]
    entry.add(7)
    if key == 1:
        entry.update({5, 6})
    table[key] = entry
    assert table[key] == {3, 5, 6, 7}

    observed = table[key]
    print(len(table[key]))
    observed.add(8)
    table[key] = observed
    assert table[key] == {3, 5, 6, 7, 8}

if __name__ == "__main__":
    run()
"""
    rust = compile_typed({"main": (tmp_path / "main.py", source)})
    assert rust.count("table.get_mut(") == 1
    assert "observed" in rust
    monkeypatch.setattr(ServiceCompiler, "compile", lambda self, text: rust)
    assert parity(tmp_path, source) == "4\n"


def test_optional_record_arguments_and_local_projections_are_borrowed(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    source = """from dataclasses import dataclass

@dataclass(frozen=True)
class Labels:
    values: tuple[str, ...]

@dataclass(frozen=True)
class Catalog:
    labels: list[Labels]

def effect() -> int:
    print("effect")
    return 3

def score(labels: Labels | None, offset: int) -> int:
    names = labels.values if labels is not None else ()
    return offset + int("green" in names)

def inspect(catalog: Catalog, index: int) -> int:
    labels = catalog.labels[index]
    return score(labels, effect())

def run() -> None:
    catalog = Catalog([Labels(("green", "blue"))])
    assert inspect(catalog, 0) == 4
    assert score(None, 3) == 3
    assert score(Labels(("blue",)), 3) == 3

if __name__ == "__main__":
    run()
"""
    rust = compile_typed({"main": (tmp_path / "main.py", source)})
    assert "labels: Option<&py__main__Labels>" in rust
    assert "let names: &[String]" in rust
    assert ".iter().any(|value| value == __needle)" in rust
    assert "let labels: &py__main__Labels" in rust
    assert "Some(labels)" in rust
    monkeypatch.setattr(ServiceCompiler, "compile", lambda self, text: rust)
    assert parity(tmp_path, source) == "effect\n"


def test_fixed_tuple_calls_and_set_algebra_avoid_temporary_collections(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    source = """def prefix() -> int:
    print("prefix")
    return 7

def coordinates() -> tuple[int, int]:
    print("coordinates")
    return (3, 5)

def combine(base: int, x: int, y: int) -> int:
    return base + x * 10 + y

def difference(left: set[int], right: set[int]) -> set[int]:
    return left - right

def run() -> None:
    assert combine(prefix(), *coordinates()) == 42
    inputs: list[int] = [3, 5]
    assert combine(7, *inputs) == 42
    left: set[int] = {1, 2, 3}
    right: set[int] = {2, 4}
    result = difference(left, right)
    assert result == {1, 3}
    result.add(5)
    assert left == {1, 2, 3}
    assert left.intersection(right) == {2}
    assert left.union(right) == {1, 2, 3, 4}
    assert left.symmetric_difference(right) == {1, 3, 4}
    assert len(left.difference(left)) == 0

if __name__ == "__main__":
    run()
"""
    rust = compile_typed({"main": (tmp_path / "main.py", source)})
    assert "__unpacked.0, __unpacked.1" in rust
    assert "__star_args_" in rust
    assert "let __set_left = left;" in rust
    assert "let __set_right = right;" in rust
    monkeypatch.setattr(ServiceCompiler, "compile", lambda self, text: rust)
    assert parity(tmp_path, source) == "prefix\ncoordinates\n"


def test_readonly_borrows_propagate_through_local_aliases(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    source = """from dataclasses import dataclass

@dataclass(frozen=True)
class Entry:
    title: str

@dataclass(frozen=True)
class Catalog:
    entries: list[Entry]

def inspect(entry: Entry, width: int) -> int:
    return len(entry.title) + width

def score(catalog: Catalog, index: int) -> int:
    entries = catalog.entries
    entry = entries[index]
    same = entry
    title = same.title
    return inspect(same, len(title))

def run() -> None:
    print(score(Catalog([Entry("世界")]), -1))

if __name__ == "__main__":
    run()
"""
    rust = compile_typed({"main": (tmp_path / "main.py", source)})
    assert "let entries: &[py__main__Entry]" in rust
    assert "let entry: &py__main__Entry" in rust
    assert "let same: &py__main__Entry = entry;" in rust
    assert "let title: &str" in rust
    assert "py__main__inspect(same," in rust
    monkeypatch.setattr(ServiceCompiler, "compile", lambda self, text: rust)
    assert parity(tmp_path, source) == "4\n"


def test_optional_record_defaults_borrow_present_values(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    source = """from dataclasses import dataclass

@dataclass(frozen=True)
class Entry:
    title: str

def make() -> Entry:
    print("default")
    return Entry("fallback")

def size(entry: Entry) -> int:
    return len(entry.title)

def shadow(entry: Entry | None) -> int:
    entry = entry if entry is not None else make()
    return size(entry)

def distinct(entry: Entry | None) -> int:
    chosen = make() if entry is None else entry
    return size(chosen)

def run() -> None:
    entry = Entry("abc")
    print(shadow(entry), distinct(entry))
    print(shadow(None), distinct(None))

if __name__ == "__main__":
    run()
"""
    rust = compile_typed({"main": (tmp_path / "main.py", source)})
    assert "let entry = Some(match entry" in rust
    assert "let chosen = match entry" in rust
    assert "__py2rust_optional_view_py__main__shadow(Some(&entry))" in rust
    monkeypatch.setattr(ServiceCompiler, "compile", lambda self, text: rust)
    assert parity(tmp_path, source) == "3 3\ndefault\ndefault\n8 8\n"


def test_structured_generator_stream_stops_before_later_yields(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    source = """from typing import Iterator

def values(numbers: list[int]) -> Iterator[int]:
    print("producer")
    for number in numbers:
        print("step", number)
        if number > 0:
            yield number + 1

def chain(numbers: list[int]) -> Iterator[int]:
    for value in values(numbers):
        yield value * 2

def default() -> int:
    print("default")
    return -1

def run() -> None:
    numbers: list[int] = [0, 2, 4]
    for value in chain(numbers):
        print("got", value)
        break
    print(next((value for value in chain(numbers) if value > 5), default()))
    print(any(value > 5 for value in chain(numbers)))

if __name__ == "__main__":
    run()
"""
    rust = compile_typed({"main": (tmp_path / "main.py", source)})
    assert "in __py2rust_stream_py__main__chain(" in rust
    assert "__py2rust_stream_py__main__values(numbers)?" in rust
    assert "= __stream_item?;" in rust
    assert "let __find_source_" in rust
    monkeypatch.setattr(ServiceCompiler, "compile", lambda self, text: rust)
    assert parity(tmp_path, source) == (
        "producer\nstep 0\nstep 2\ngot 6\n"
        "default\nproducer\nstep 0\nstep 2\n6\n"
        "producer\nstep 0\nstep 2\nTrue\n"
    )


def test_stream_can_yield_borrowed_records_and_propagate_errors(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    source = """from dataclasses import dataclass
from typing import Iterator

@dataclass(frozen=True)
class Entry:
    title: str

def inspect(entry: Entry) -> int:
    return len(entry.title)

def records(entries: list[Entry]) -> Iterator[Entry]:
    for entry in entries:
        assert entry.title != "bad", "failed"
        yield entry

def run() -> None:
    entries = [Entry("abc"), Entry("bad"), Entry("ignored")]
    try:
        for entry in records(entries):
            print(inspect(entry))
    except Exception:
        print("caught")

if __name__ == "__main__":
    run()
"""
    rust = compile_typed({"main": (tmp_path / "main.py", source)})
    assert "Iterator<Item=rt::Result<&'a py__main__Entry>>" in rust
    assert "return Ok(Some(entry" in rust
    assert "in __py2rust_stream_py__main__records(" in rust
    assert "let mut entry" in rust and "= __stream_item?;" in rust
    monkeypatch.setattr(ServiceCompiler, "compile", lambda self, text: rust)
    assert parity(tmp_path, source) == "3\ncaught\n"


def test_stream_can_yield_none_as_an_item(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    source = """from typing import Iterator

def counts() -> Iterator[int | None]:
    for number in range(3):
        if number == 1:
            yield None
        else:
            yield number

def run() -> None:
    for number in counts():
        if number is None:
            print("missing")
        else:
            print(number + 0)

if __name__ == "__main__":
    run()
"""
    rust = compile_typed({"main": (tmp_path / "main.py", source)})
    assert "in __py2rust_stream_py__main__counts(" in rust
    assert "return Ok(Some(None));" in rust
    monkeypatch.setattr(ServiceCompiler, "compile", lambda self, text: rust)
    assert parity(tmp_path, source) == "0\nmissing\n2\n"


def test_stack_arena_shares_storage_for_bounded_readonly_lists(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    source = """def mark(value: int) -> int:
    print("item", value)
    return value * 10

def report(limit: int, index: int) -> int:
    first = [mark(value) for value in (1, 2, 3) if value > limit]
    second: list[int] = [mark(4), mark(5)]
    if len(first) == 0:
        return len(second)
    total = first[index] + second[-1]
    for value in first:
        total += value
    print(any(value > 10 for value in first), 40 in second)
    return total

def escapes() -> list[int]:
    result = [value * 10 for value in (2, 3)]
    return result

def changes() -> int:
    values = [value * 10 for value in (2, 3)]
    values.append(40)
    return len(values)

def run() -> None:
    print(report(1, -1))
    print(report(4, -1))
    print(escapes()[0], changes())
    try:
        report(1, 4)
    except Exception:
        print("bounds")

if __name__ == "__main__":
    run()
"""
    rust = compile_typed({"main": (tmp_path / "main.py", source)})
    assert rust.count("let mut __scratch_arena_0: [i64; 5]") == 1
    assert "split_at_mut(3)" in rust
    assert "let first: &[i64]" in rust and "let second: &[i64]" in rust
    assert "let mut values: Vec<i64>" in rust
    assert "-> rt::Result<Vec<i64>>" in rust
    monkeypatch.setattr(ServiceCompiler, "compile", lambda self, text: rust)
    assert parity(tmp_path, source) == (
        "item 2\nitem 3\nitem 4\nitem 5\nTrue True\n130\n"
        "item 4\nitem 5\n2\n20 3\n"
        "item 2\nitem 3\nitem 4\nitem 5\nbounds\n"
    )
