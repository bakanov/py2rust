"""Keep read-only local projections tied to their borrowed input storage."""

from __future__ import annotations

import ast
from typing import TYPE_CHECKING

from ..memory import RuntimeParameter, binding_write_reasons, place_root, runtime_argument_use
from .values import Expr, Type

if TYPE_CHECKING:
    from ..service import ServiceCompiler

_TYPES = {"str", "list", "tuple_var", "dict", "set"}


def projection_root(node: ast.expr) -> str | None:
    if isinstance(node, ast.IfExp):
        branch = node.body
        empty = node.orelse
        if not isinstance(empty, (ast.List, ast.Tuple)) or empty.elts:
            return None
        return projection_root(branch)
    return place_root(node) if isinstance(node, (ast.Name, ast.Attribute, ast.Subscript)) else None


def prepare_local_projections(compiler: ServiceCompiler, function: ast.FunctionDef, stable: set[str]) -> None:
    compiler.local_projections = set()
    if not compiler.optimize or not stable:
        return
    nodes = list(ast.walk(function))
    candidates = {
        node.target.id: node
        for node in nodes
        if isinstance(node, ast.AnnAssign)
        and isinstance(node.target, ast.Name)
        and node.value is not None
        and projection_root(node.value) is not None
        and node.target.id not in compiler.mutable_bindings
    }
    writes = binding_write_reasons(
        function, set(candidates), frozenset(id(node.target) for node in candidates.values())
    )
    escapes = mutable_arguments(compiler, nodes)
    backings = stable - escapes
    pending = {name: node for name, node in candidates.items() if name not in writes and name not in escapes}
    while pending:
        ready = {name for name, node in pending.items() if projection_root(node.value) in backings}
        if not ready:
            break
        backings.update(ready)
        compiler.local_projections.update(id(pending.pop(name)) for name in ready)
    return  # noqa: PLR1711


def mutable_arguments(compiler: ServiceCompiler, nodes: list[ast.AST]) -> set[str]:
    escapes = set()
    for node in nodes:
        if not isinstance(node, ast.Call) or not isinstance(node.func, ast.Name):
            continue
        mutable = compiler.mutable_parameter_functions.get(node.func.id)
        if not mutable:
            continue
        slots = compiler.function_parameters[node.func.id]
        arguments = [arg for arg, target in zip(node.args, slots) if target in mutable]
        arguments.extend(keyword.value for keyword in node.keywords if keyword.arg in mutable)
        escapes.update(root for argument in arguments if (root := place_root(argument)) is not None)
    return escapes


def bind_local_projection(compiler: ServiceCompiler, node: ast.AnnAssign, typ: Type) -> str | None:
    if id(node) not in compiler.local_projections or typ.name not in _TYPES | compiler.records.keys():
        return None
    if isinstance(node.value, ast.IfExp):
        if typ.name not in {"list", "tuple_var"}:
            return None
        test = compiler.expr(node.value.test, Type("bool")).code
        value = view(compiler, node.value.body, typ)
        if value is None:
            return None
        code = f"if {test} {{ {compiler.reference(value)} }} else {{ &[] }}"
    else:
        value = view(compiler, node.value, typ)
        if value is None:
            return None
        code = compiler.reference(value)
    name = node.target.id
    compiler.locals[name] = typ
    compiler.borrowed_parameters.add(name)
    if typ.name == "str":
        compiler.borrowed_str_parameters.add(name)
        code = f"AsRef::<str>::as_ref({code})"
    rust = (
        f"[{typ.args[0].rust()}]" if typ.name in {"list", "tuple_var"} else "str" if typ.name == "str" else typ.rust()
    )
    compiler.record_decision(node, "local_projection", "borrow", "readonly_local_backed_by_shared_input")
    return f"let {name}: &{rust} = {code};"


def view(compiler: ServiceCompiler, node: ast.expr, typ: Type) -> Expr | None:
    if runtime_argument_use(RuntimeParameter("*", "shared"), [node], 0).mode != "borrow":
        return None
    value = compiler.local_read(node)
    return value if value is not None and value.type == typ else None
