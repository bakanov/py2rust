"""Retain cached collection results through read-only call sites."""

from __future__ import annotations

import ast
from typing import TYPE_CHECKING

from .callback_emission import emit_function_call
from .values import Expr

if TYPE_CHECKING:
    from ..service import ServiceCompiler


def cached_result_name(function: str) -> str:
    return f"__py2rust_shared_result_{function}"


def emit_cached_result(
    compiler: ServiceCompiler, function: ast.FunctionDef, arguments: list[str], declarations: list[str]
) -> str:
    *prologue, lookup, branch, _ = function.body
    *cold, compute, _ = branch.body
    body = declarations + compiler.block(prologue, scoped=False)
    mapping, key_node = lookup.value.func.value, lookup.value.args[0]
    key = compiler.expr(key_node, compiler.locals[mapping.id].args[0])
    body.extend(
        [
            f"let __cache_key = {key.code};",
            f"if let Some(value) = {mapping.id}.get_shared(&__cache_key)? {{ return Ok(value); }}",
        ]
    )
    body.extend(compiler.block(cold, scoped=False))
    result = compiler.expr(compute.value, compiler.result)
    body.extend(
        [
            f"let __cache_value = std::sync::Arc::new({result.code});",
            f"{mapping.id}.insert_shared(__cache_key, __cache_value.clone())?;",
            "Ok(__cache_value)",
        ]
    )
    signature = ", ".join(arguments)
    names = ", ".join(argument.arg for argument in function.args.args)
    output = "\n".join(body)
    shared = cached_result_name(function.name)
    typ = compiler.result.rust()
    return (
        f"fn {shared}({signature}) -> rt::Result<std::sync::Arc<{typ}>> {{\n{output}\n}}\n"
        f"fn {function.name}({signature}) -> rt::Result<{typ}> {{ Ok((*{shared}({names})?).clone()) }}"
    )


def shared_result(compiler: ServiceCompiler, node: ast.AST) -> Expr | None:
    if not isinstance(node, ast.Call) or not isinstance(node.func, ast.Name):
        return None
    if node.func.id not in compiler.memoized_results:
        return None
    value = emit_function_call(compiler, node, node.func.id, emitted_name=cached_result_name(node.func.id))
    compiler.record_decision(node, "result_view", "share", "cached_result_keeps_its_storage")
    return Expr(value.code, value.type, borrowed=True)
