"""One enumerate producer for streaming and materialized consumers."""

from __future__ import annotations

import ast
from dataclasses import dataclass
from typing import TYPE_CHECKING

from ..memory import RuntimeParameter, argument_effects_unknown, binding_write_reasons, place_root, runtime_argument_use
from ..rules.iteration import render_iteration, select_iteration
from .values import Expr, Type

if TYPE_CHECKING:
    from ..service import ServiceCompiler


@dataclass(frozen=True)
class Enumeration:
    source: Expr
    start: str
    item: Type
    suffix: str
    element: str

    def setup(self, name: str) -> str:
        return f"let {name} = {self.source.code}; let {name}_start = {self.start}; "

    def iterator(self, name: str) -> str:
        return (
            f"{name}{self.suffix}.enumerate().map(move |(__index, __value)| "
            f"(__index as i64 + {name}_start, {self.element}))"
        )

    def capacity(self, name: str) -> str:
        return "" if self.source.type.name == "str" else f"{name}.len()"


def enumerate_call(compiler: ServiceCompiler, node: ast.Call, *, borrow: bool = True) -> Enumeration:
    place = None
    if (
        borrow
        and compiler.optimize
        and runtime_argument_use(RuntimeParameter("*", "shared"), node.args, 0).mode == "borrow"
    ):
        place = compiler.local_read(node.args[0])
    source = Expr(compiler.reference(place), place.type, borrowed=True) if place else compiler.expr(node.args[0])
    if source.type.name == "optional" and source.type.args[0].name in {"list", "set", "tuple", "tuple_var"}:
        source = compiler.convert(source, source.type.args[0], node)
    if source.type.name == "tuple":
        if not source.type.args or any(item != source.type.args[0] for item in source.type.args):
            compiler.error("enumerate requires homogeneous tuple items", node)
        rule = select_iteration("tuple", source.borrowed, source.type.args[0].name in {"int", "float", "bool"}, False)
        source = Expr(render_iteration(rule, "tuple", source.code, len(source.type.args)), source.type)
    if source.type.name not in {"list", "set", "tuple", "tuple_var", "bytes", "bytearray", "str"}:
        compiler.error(f"enumerate requires a typed in-memory iterable, got {source.type}", node)
    start = compiler.expr(node.args[1], Type("int")).code if len(node.args) == 2 else "0i64"
    if source.type.name == "str":
        return Enumeration(source, start, Type("tuple", (Type("int"), Type("str"))), ".chars()", "__value.to_string()")
    byte_values = source.type.name in {"bytes", "bytearray"}
    element_type = Type("int") if byte_values else source.type.args[0]
    suffix = ".into_iter()"
    if source.borrowed:
        suffix = ".iter().copied()" if element_type.name in {"int", "float", "bool"} else ".iter().cloned()"
    return Enumeration(
        source,
        start,
        Type("tuple", (Type("int"), element_type)),
        suffix,
        "i64::from(__value)" if byte_values else "__value",
    )


def streaming_enumeration(compiler: ServiceCompiler, node: ast.AST, region: ast.Module) -> Enumeration | None:
    if (
        not compiler.optimize_iteration
        or not isinstance(node, ast.Call)
        or not isinstance(node.func, ast.Name)
        or node.func.id != "enumerate"
        or node.func.id in compiler.functions
        or len(node.args) not in {1, 2}
        or node.keywords
    ):
        return None
    root = place_root(node.args[0])
    borrow = root is not None and not binding_write_reasons(region, {root})
    if borrow:
        borrow = not any(
            isinstance(child, ast.Call)
            and argument_effects_unknown(child)
            and any(isinstance(use, ast.Name) and use.id == root for use in ast.walk(child))
            for child in ast.walk(region)
        )
    compiler.record_decision(node, "enumerate", "stream", "immediate_iterator_consumer")
    return enumerate_call(compiler, node, borrow=borrow)
