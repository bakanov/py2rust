"""Optional record references across function boundaries."""

from __future__ import annotations

import ast
from typing import TYPE_CHECKING

from ..memory import RuntimeParameter, argument_effects_unknown, binding_write_reasons, place_root, runtime_argument_use
from .local_projections import mutable_arguments
from .values import Expr, Type

if TYPE_CHECKING:
    from ..service import ServiceCompiler


def optional_view_name(function: str) -> str:
    return f"__py2rust_optional_view_{function}"


def can_borrow_argument(arguments: list[ast.expr], index: int, *, disjoint_records: bool = False) -> bool:
    if runtime_argument_use(RuntimeParameter("*", "shared"), arguments, index).mode == "borrow":
        return True
    if not disjoint_records or argument_effects_unknown(arguments[index]):
        return False
    root = place_root(arguments[index])
    if root is None:
        return False
    from .legacy_adapter import name

    for argument in arguments[index + 1 :]:
        if not argument_effects_unknown(argument):
            continue
        proof = getattr(argument, "py2rust_evaluation", None)
        if proof is None or any(name(binding) == root for binding in proof.bindings):
            return False
    return True


def optional_place(compiler: ServiceCompiler, node: ast.AST) -> Expr | None:
    if isinstance(node, ast.Name) and node.id in compiler.optional_view_parameters:
        return Expr(node.id, compiler.locals[node.id], borrowed=True)
    place = compiler.local_read(node)
    if place is None or place.type.name != "optional" or place.type.args[0].name not in compiler.records:
        return None
    return Expr(f"({compiler.reference(place)}).as_ref()", place.type, borrowed=True)


def optional_argument(compiler: ServiceCompiler, node: ast.expr, typ: Type) -> str | None:
    if isinstance(node, ast.Constant) and node.value is None:
        return "None"
    nullable = optional_place(compiler, node)
    if nullable is not None and nullable.type == typ:
        return nullable.code
    place = compiler.local_read(node)
    if place is not None and place.type == typ.args[0]:
        return f"Some({compiler.reference(place)})"
    return None


def default_branches(value: ast.expr) -> tuple[str, ast.expr] | None:
    if not isinstance(value, ast.IfExp) or not isinstance(value.test, ast.Compare):
        return None
    test = value.test
    if len(test.ops) != 1 or not isinstance(test.ops[0], (ast.Is, ast.IsNot)):
        return None
    checked, null = test.left, test.comparators[0]
    if isinstance(checked, ast.Constant) and checked.value is None:
        checked, null = null, checked
    if not isinstance(checked, ast.Name) or not isinstance(null, ast.Constant) or null.value is not None:
        return None
    present, fallback = (value.body, value.orelse) if isinstance(test.ops[0], ast.IsNot) else (value.orelse, value.body)
    if isinstance(present, ast.Name) and present.id == checked.id:
        return checked.id, fallback
    return None


def plan_defaults(compiler: ServiceCompiler, function: ast.FunctionDef) -> dict[int, tuple[str, ast.expr]]:
    """Prove a local is initialized once and stays read-only after default selection."""
    nodes = list(ast.walk(function))
    plans = {}
    escapes = mutable_arguments(compiler, nodes)
    for statement in function.body:
        if isinstance(statement, ast.AnnAssign):
            target = statement.target
        elif isinstance(statement, ast.Assign) and len(statement.targets) == 1:
            target = statement.targets[0]
        else:
            continue
        if not isinstance(target, ast.Name) or statement.value is None or target.id in escapes:
            continue
        selected = default_branches(statement.value)
        if selected is None or (isinstance(statement, ast.Assign) and target.id != selected[0]):
            continue
        if not binding_write_reasons(function, {target.id}, frozenset({id(target)})):
            plans[id(statement)] = selected
    return plans


def bind_default(
    compiler: ServiceCompiler, node: ast.Assign | ast.AnnAssign, name: str, typ: Type
) -> str | None:
    selected = compiler.optional_defaults.get(id(node))
    if selected is None:
        return None
    source, fallback = selected
    nullable = compiler.locals.get(source)
    if source not in compiler.optional_view_parameters or nullable is None:
        return None
    payload = nullable.args[0]
    if typ != (nullable if name == source else payload):
        return None
    code = compiler.expr(fallback, payload).code
    compiler.call_counter += 1
    storage = f"__optional_fallback_{compiler.call_counter}"
    choice = f"match {source} {{ Some(value) => value, None => {{ {storage} = {code}; &{storage} }} }}"
    if name == source:
        choice = f"Some({choice})"
    else:
        compiler.locals[name] = payload
        compiler.borrowed_parameters.add(name)
    compiler.record_decision(node, "optional_default", "borrow_or_own", "readonly_selected_record")
    return f"let {storage}; let {name} = {choice};"
