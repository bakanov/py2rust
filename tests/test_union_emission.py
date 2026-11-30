import ast

from py2rust.compiler.backend.union_emission import clone_union, convert_union, field
from py2rust.compiler.backend.values import Expr, Type
from py2rust.compiler.service import ServiceCompiler


def test_union_clone_evaluates_source_once() -> None:
    event = Type("union", (Type("HumanTurn"), Type("TradePause")))
    generated = clone_union(Expr("respond_to_trade()?", event)).code
    assert generated.count("respond_to_trade()?") == 1
    assert "let __union_source" in generated


def test_union_field_evaluates_source_once() -> None:
    compiler = ServiceCompiler()
    compiler.records = {
        "HumanTurn": {"turn": (Type("int"), None)},
        "RoundAdvanced": {"turn": (Type("int"), None)},
    }
    event = Type("union", (Type("HumanTurn"), Type("RoundAdvanced")))
    generated = field(compiler, Expr("next_event()?", event), "turn", ast.Pass()).code
    assert generated.count("next_event()?") == 1
    assert "let __union_source" in generated


def test_union_conversion_evaluates_source_once() -> None:
    compiler = ServiceCompiler()
    source = Type("union", (Type("HumanTurn"), Type("TradePause")))
    expected = Type("union", (Type("HumanTurn"), Type("RoundAdvanced")))
    generated = convert_union(compiler, Expr("next_event()?", source), expected, ast.Pass()).code
    assert generated.count("next_event()?") == 1
    assert "let __union_value" in generated


def test_numeric_union_evaluates_source_once() -> None:
    compiler = ServiceCompiler()
    source = Type("union", (Type("int"), Type("float")))
    generated = convert_union(compiler, Expr("next_number()?", source), Type("float"), ast.Pass()).code
    assert generated.count("next_number()?") == 1
    assert "let __union_value" in generated


def test_pep604_optional_annotation() -> None:
    annotation = ast.parse("float | None", mode="eval").body
    assert ServiceCompiler().typ(annotation) == Type("optional", (Type("float"),))
