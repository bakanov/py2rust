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


def transferred_source(compiler: ServiceCompiler, node: ast.AST) -> Expr | None:
    if not compiler.optimize_iteration or not isinstance(node, ast.Name) or node.id in compiler.mutable_parameters:
        return None
    typ = compiler.locals.get(node.id)
    if typ is None or typ.name not in {"list", "set", "dict", "tuple", "tuple_var"}:
        return None
    if not compiler.can_move_local(node, typ):
        return None
    return Expr(node.id, typ)


def borrowed_source(
    compiler: ServiceCompiler,
    source_node: ast.AST,
    target: str,
    value_node: ast.AST,
    conditions: list[ast.expr],
) -> BorrowedSource | None:
    if not compiler.optimize_iteration:
        return None
    from .cache_results import shared_result
    from .result_views import result_receiver

    shared = shared_result(compiler, source_node)
    if shared is not None:
        names = {node.id for node in ast.walk(ast.parse(target, mode="eval").body) if isinstance(node, ast.Name)}
        body = ast.Module(body=[ast.Expr(expr) for expr in [value_node, *conditions]], type_ignores=[])
        return BorrowedSource(shared, not binding_write_reasons(body, names))

    root_node = result_receiver(compiler, source_node) or source_node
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
