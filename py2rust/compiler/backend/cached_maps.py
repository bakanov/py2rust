"""Preserve local aliases of instance-owned cached dictionaries."""

from __future__ import annotations

import ast
from typing import TYPE_CHECKING

from .cached_properties import cached_property_call, borrowed_property_name
from .values import Expr, Type

if TYPE_CHECKING:
    from ..service import ServiceCompiler


def cached_map_handle(compiler: ServiceCompiler, node: ast.AST) -> Expr | None:
    if isinstance(node, ast.Name) and node.id in compiler.cached_map_bindings:
        return Expr(f"{node.id}.clone()", compiler.cached_map_bindings[node.id])
    plan = cached_property_call(compiler, node)
    if plan is None or plan.result.name != "dict":
        return None
    receiver = compiler.read_value(node.args[0])
    if receiver.type.name != plan.owner:
        return None
    code = f"{borrowed_property_name(node.func.id)}({compiler.reference(receiver)})?.clone()"
    return Expr(code, plan.result)


def cached_map_subscript(compiler: ServiceCompiler, node: ast.Subscript) -> Expr | None:
    if isinstance(node.slice, ast.Slice):
        return None
    handle = cached_map_handle(compiler, node.value)
    if handle is None:
        return None
    key = compiler.expr(node.slice, handle.type.args[0])
    return Expr(
        f'({handle.code}).get(&({key.code}))?.ok_or("missing dict key")?',
        handle.type.args[1],
    )


def cached_map_store(compiler: ServiceCompiler, target: ast.expr, source: ast.expr) -> str | None:
    if not isinstance(target, ast.Subscript) or isinstance(target.slice, ast.Slice):
        return None
    handle = cached_map_handle(compiler, target.value)
    if handle is None:
        return None
    key = compiler.expr(target.slice, handle.type.args[0])
    value = compiler.expr(source, handle.type.args[1])
    return f"{{ let __value = {value.code}; ({handle.code}).insert({key.code}, __value)?; }}"


def cached_map_delete(compiler: ServiceCompiler, target: ast.expr) -> str | None:
    if not isinstance(target, ast.Subscript) or isinstance(target.slice, ast.Slice):
        return None
    handle = cached_map_handle(compiler, target.value)
    if handle is None:
        return None
    key = compiler.expr(target.slice, handle.type.args[0])
    return f'({handle.code}).remove(&({key.code}))?.ok_or("missing dict key")?;'


def cached_map_method(compiler: ServiceCompiler, node: ast.Call) -> Expr | None:
    name = node.func.attr
    if name not in {"get", "pop", "setdefault", "clear"}:
        return None
    handle = cached_map_handle(compiler, node.func.value)
    if handle is None:
        return None
    if name == "clear" and not node.args:
        return Expr(f"({handle.code}).clear()?", Type("None"))
    if not node.args or len(node.args) > 2:
        return None
    key = compiler.expr(node.args[0], handle.type.args[0])
    value_type = handle.type.args[1]
    if name == "setdefault" and len(node.args) == 2:
        default = compiler.expr(node.args[1], value_type)
        return Expr(f"({handle.code}).setdefault({key.code}, {default.code})?", value_type)
    if name not in {"get", "pop"}:
        return None
    method = "get" if name == "get" else "remove"
    call = f"({handle.code}).{method}(&({key.code}))?"
    optional = Type("optional", (value_type,))
    if len(node.args) == 1:
        if name == "pop":
            return Expr(f'{call}.ok_or("missing dict key")?', value_type)
        return Expr(call, optional)
    if isinstance(node.args[1], ast.Constant) and node.args[1].value is None:
        return Expr(call, optional)
    default = compiler.expr(node.args[1], value_type)
    return Expr(
        f"{{ let __map = {handle.code}; let __key = {key.code}; let __default = {default.code}; "
        f"__map.{method}(&__key)?.unwrap_or(__default) }}",
        value_type,
    )
