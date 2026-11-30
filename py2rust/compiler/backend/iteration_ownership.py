"""Stable source and target borrowing for comprehension-like iteration."""

from __future__ import annotations

import ast
from dataclasses import dataclass
from typing import TYPE_CHECKING

from ..memory import argument_effects_unknown, binding_write_reasons
from .values import Expr, Type

if TYPE_CHECKING:
    from ..service import ServiceCompiler


@dataclass(frozen=True)
class BorrowedSource:
    value: Expr
    borrow_item: bool


def dynamic_type(typ: Type) -> bool:
    return typ.name == "union" or any(dynamic_type(argument) for argument in typ.args)


def borrowed_source(
    compiler: ServiceCompiler,
    source_node: ast.AST,
    target: str,
    value_node: ast.AST,
    conditions: list[ast.expr],
) -> BorrowedSource | None:
    if not compiler.optimize_iteration:
        return None
    root_node = source_node
    while isinstance(root_node, ast.Attribute):
        root_node = root_node.value
    if not isinstance(root_node, ast.Name):
        return None
    root = root_node.id
    target_names = {node.id for node in ast.walk(ast.parse(target, mode="eval").body) if isinstance(node, ast.Name)}
    if root in target_names:
        return None
    expressions = [value_node, *conditions]
    if any(argument_effects_unknown(expression) for expression in expressions):
        return None
    body = [ast.Expr(expression) for expression in expressions]
    writes = binding_write_reasons(ast.Module(body=body, type_ignores=[]), {root})
    if writes:
        return None
    place = compiler.local_read(source_node)
    if place is None:
        return None
    if place.type.name in {"list", "tuple_var"} and dynamic_type(place.type.args[0]):
        return None
    target_writes = binding_write_reasons(ast.Module(body=body, type_ignores=[]), target_names)
    return BorrowedSource(
        Expr(compiler.reference(place), place.type, borrowed=True),
        not target_writes,
    )
