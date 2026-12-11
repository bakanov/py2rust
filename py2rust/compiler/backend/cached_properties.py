"""Per-instance storage and borrowed accessors for typed cached properties."""

from __future__ import annotations

import ast
from dataclasses import dataclass
from typing import TYPE_CHECKING

from .iteration_ownership import dynamic_type
from .values import Expr, Type

if TYPE_CHECKING:
    from ..service import ServiceCompiler

CACHE_FIELD = "__py2rust_cache"


@dataclass(frozen=True)
class CachedProperty:
    owner: str
    slot: str
    initializer: str
    result: Type

    def slot_type(self) -> str:
        if self.result.name == "dict":
            key, value = self.result.args
            return f"rt::CachedMap<{key.rust()}, {value.rust()}>"
        return self.result.rust()


def prepare_cached_properties(compiler: ServiceCompiler, functions: list[ast.FunctionDef]) -> None:
    compiler.cached_properties = {}
    compiler.record_caches = {}
    for function in functions:
        if len(function.body) != 1 or not isinstance(function.body[0], ast.Return):
            continue
        read = function.body[0].value
        initializer = getattr(read, "py2rust_property_initializer", None)
        if initializer is None:
            continue
        parameters, result = compiler.functions[function.name]
        owner = parameters[0].name
        if owner not in compiler.records or not compiler.move_safe_type(result) or dynamic_type(result):
            compiler.error("cached_property requires a dataclass receiver and a cacheable result", function)
        if CACHE_FIELD in compiler.records[owner]:
            compiler.error("cached_property conflicts with a reserved record field", function)
        slot = function.name.rsplit("__", 1)[-1]
        plan = CachedProperty(owner, slot, initializer, result)
        compiler.cached_properties[function.name] = plan
        compiler.record_caches.setdefault(owner, []).append(plan)
    return  # noqa: PLR1711


def cache_definition(compiler: ServiceCompiler, owner: str) -> tuple[str, str]:
    plans = compiler.record_caches.get(owner, ())
    if not plans:
        return "", ""
    cache = f"__Py2rustCachedProperties_{owner}"
    slots = "\n".join(f"{plan.slot}: rt::CachedProperty<{plan.slot_type()}>," for plan in plans)
    prefix = f"#[derive(Default, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]\npub struct {cache} {{\n{slots}\n}}\n"
    return prefix, f"\npub {CACHE_FIELD}: {cache},"


def borrowed_property_name(function: str) -> str:
    return f"__py2rust_borrowed_{function}"


def emit_cached_property(compiler: ServiceCompiler, function: ast.FunctionDef, arguments: list[str]) -> str:
    plan = compiler.cached_properties[function.name]
    typ = plan.result.rust()
    receiver = function.args.args[0].arg
    initializer_params = compiler.parameter_uses.get(plan.initializer, {})
    parameter = compiler.function_parameters[plan.initializer][0]
    initializer_receiver = (
        receiver
        if parameter in initializer_params and initializer_params[parameter].mode == "borrow"
        else f"{receiver}.clone()"
    )
    borrowed = borrowed_property_name(function.name)
    receiver_code = receiver if receiver in compiler.borrowed_parameters else f"&{receiver}"
    initialize = f"{plan.initializer}({initializer_receiver})"
    call = f"{borrowed}({receiver_code})?"
    if plan.result.name == "dict":
        initialize += ".map(rt::CachedMap::new)"
        owned = f"{call}.snapshot()"
    else:
        owned = f"Ok({call}.clone())"
    return (
        f"fn {borrowed}({receiver}: &{plan.owner}) -> rt::Result<&{plan.slot_type()}> {{\n"
        f"    {receiver}.{CACHE_FIELD}.{plan.slot}.get_or_try_init(|| {initialize})\n"
        f"}}\n"
        f"fn {function.name}({', '.join(arguments)}) -> rt::Result<{typ}> {{\n"
        f"    {owned}\n"
        f"}}\n"
    )


def cached_property_call(compiler: ServiceCompiler, node: ast.AST) -> CachedProperty | None:
    if not isinstance(node, ast.Call) or not isinstance(node.func, ast.Name) or len(node.args) != 1 or node.keywords:
        return None
    return compiler.cached_properties.get(node.func.id)


def borrowed_property(compiler: ServiceCompiler, node: ast.AST) -> Expr | None:
    plan = cached_property_call(compiler, node) if compiler.optimize else None
    if plan is None or plan.result.name == "dict":
        return None
    receiver = compiler.local_read(node.args[0])
    if receiver is None or receiver.type.name != plan.owner:
        return None
    compiler.record_decision(node, "cached_property", "borrow", "stable_instance_storage")
    return Expr(f"{borrowed_property_name(node.func.id)}({compiler.reference(receiver)})?", plan.result, borrowed=True)
