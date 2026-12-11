"""Emit a borrowed variant of accessors proven by the memory oracle."""

from __future__ import annotations

import ast
from typing import TYPE_CHECKING

from ..memory import argument_effects_unknown, binding_write_reasons, place_root
from .values import Expr

if TYPE_CHECKING:
    from ..service import ServiceCompiler


def result_view_name(function: str) -> str:
    return f"__py2rust_result_view_{function}"


def result_receiver(compiler: ServiceCompiler, node: ast.AST) -> ast.expr | None:
    if (
        isinstance(node, ast.Call)
        and isinstance(node.func, ast.Name)
        and node.func.id in (compiler.result_views.keys() | compiler.cached_properties.keys())
        and len(node.args) == 1
        and not node.keywords
    ):
        return node.args[0]
    return None


def emit_result_view(compiler: ServiceCompiler, function: ast.FunctionDef) -> str:
    owner, result = compiler.result_views[function.name]
    receiver = function.args.args[0].arg
    returned = compiler.local_read(function.body[0].value)
    if returned is None or returned.type != result:
        compiler.error("result view requires a stable returned projection", function)
    return (
        f"fn {result_view_name(function.name)}({receiver}: &{owner.rust()}) -> rt::Result<&{result.rust()}> {{ "
        f"Ok({compiler.reference(returned)}) }}"
    )


def borrowed_result(compiler: ServiceCompiler, node: ast.AST) -> Expr | None:
    if not compiler.optimize or not isinstance(node, ast.Call) or not isinstance(node.func, ast.Name):
        return None
    plan = compiler.result_views.get(node.func.id)
    if plan is None or len(node.args) != 1 or node.keywords:
        return None
    owner, result = plan
    receiver = compiler.local_read(node.args[0])
    if receiver is None or receiver.type != owner:
        return None
    compiler.record_decision(node, "result_view", "borrow", "result_backed_by_caller_storage")
    return Expr(f"{result_view_name(node.func.id)}({compiler.reference(receiver)})?", result, borrowed=True)


def result_view_iteration(compiler: ServiceCompiler, node: ast.For) -> Expr | None:
    receiver = result_receiver(compiler, node.iter)
    root = place_root(receiver) if receiver is not None else None
    if root is None:
        return None
    region = ast.Module(body=node.body, type_ignores=[])
    if binding_write_reasons(region, {root}):
        return None
    if any(
        isinstance(call, ast.Call)
        and argument_effects_unknown(call)
        and any(isinstance(use, ast.Name) and use.id == root for use in ast.walk(call))
        for call in ast.walk(region)
    ):
        return None
    return compiler.local_read(node.iter)
