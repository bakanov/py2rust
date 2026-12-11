"""Emit lazy companions for structured generators and consume them in place."""

from __future__ import annotations

import ast
from dataclasses import dataclass
from typing import TYPE_CHECKING

from ..memory import argument_effects_unknown, binding_write_reasons, place_root
from ..rules.iteration import render_iteration, render_range, select_iteration
from .local_projections import mutable_arguments
from .optional_views import can_borrow_argument
from .values import Expr, Type

if TYPE_CHECKING:
    from ..service import ServiceCompiler


@dataclass(frozen=True)
class StreamPlan:
    setup: list[ast.stmt]
    loop: ast.For
    step: list[ast.stmt]
    item: Type
    borrowed_slots: frozenset[int]
    borrowed_item: bool


def stream_name(name: str) -> str:
    return f"__py2rust_stream_{name}"


def shared_sequence(compiler: ServiceCompiler, source: ast.expr, parameters: dict[str, Type], item: Type) -> bool:
    fields = []
    while isinstance(source, ast.Attribute):
        fields.append(source.attr)
        source = source.value
    if not isinstance(source, ast.Name):
        return False
    typ = parameters.get(source.id)
    for field in reversed(fields):
        parts = compiler.records.get(typ.name, {}).get(field) if typ is not None else None
        typ = parts[0] if parts is not None else None
    return typ is not None and typ.name in {"list", "tuple_var", "set"} and typ.args == (item,)


def yield_step(body: list[ast.stmt]) -> list[ast.stmt] | None:
    """Replace a tail yield with a return from one iterator step."""
    if not body:
        return None
    head, tail = body[:-1], body[-1]
    if isinstance(tail, ast.Expr) and isinstance(tail.value, ast.Call):
        call = tail.value
        if (
            not isinstance(call.func, ast.Attribute)
            or call.func.attr != "append"
            or not isinstance(call.func.value, ast.Name)
            or call.func.value.id != "yield_values"
            or len(call.args) != 1
        ):
            return None
        return [*head, ast.copy_location(ast.Return(value=call.args[0]), tail)]
    if isinstance(tail, ast.If):
        then = yield_step(tail.body)
        other = yield_step(tail.orelse) if tail.orelse else []
        if then is not None and other is not None:
            return [*head, ast.copy_location(ast.If(test=tail.test, body=then, orelse=other), tail)]
    return None


def plan_stream(compiler: ServiceCompiler, function: ast.FunctionDef) -> StreamPlan | None:
    if not getattr(function, "py2rust_generator", False):
        return None
    plan = getattr(function, "py2rust_parameter_plan", None)
    if (
        plan is None
        or plan.callback
        or function.name in compiler.optional_view_functions
        or function.name in compiler.cached_properties
        or function.name in compiler.memoized_results
        or function.name in compiler.result_views
        or function.name in compiler.stateful_methods
        or compiler.mutable_parameter_functions[function.name]
    ):
        return None
    arguments, result = compiler.functions[function.name]
    if result.name != "list" or any(argument.name == "callable" for argument in arguments):
        return None
    body = function.body[1:] if ast.get_docstring(function) else function.body
    if len(body) < 3 or not isinstance(body[-2], ast.For) or not isinstance(body[-1], ast.Return):
        return None
    loop = body[-2]
    source_type = getattr(loop.iter, "py2rust_value_type", None)
    if source_type is None or (
        source_type.name not in {"builtins.list", "builtins.set", "builtins.dict", "builtins.tuple", "tuple"}
        and not (isinstance(loop.iter, ast.Call) and getattr(loop.iter.func, "id", None) == "range")
    ):
        return None
    if loop.orelse or any(
        isinstance(node, (ast.For, ast.While, ast.Try, ast.With, ast.Return, ast.Break, ast.Continue))
        for statement in [*body[1:-2], *loop.body]
        for node in ast.walk(statement)
    ):
        return None
    step = yield_step(loop.body)
    if step is None:
        return None
    # A yield elsewhere would still refer to the eager result list.
    region = ast.Module(body=[*body[1:-2], *step], type_ignores=[])
    if any(isinstance(node, ast.Name) and node.id == "yield_values" for node in ast.walk(region)):
        return None
    slots = frozenset(index for index, parameter in enumerate(plan.parameters) if parameter.mode == "borrow")
    backings = {function.args.args[index].arg: arguments[index] for index in slots}
    item = result.args[0]
    yield_target = isinstance(loop.target, ast.Name) and loop.target.id
    borrowed_item = (
        item.name in compiler.records
        and bool(yield_target)
        and shared_sequence(compiler, loop.iter, backings, item)
        and not binding_write_reasons(region, {yield_target})
        and yield_target not in mutable_arguments(compiler, list(ast.walk(region)))
        and all(
            isinstance(node.value, ast.Name) and node.value.id == yield_target
            for node in ast.walk(region)
            if isinstance(node, ast.Return)
        )
    )
    return StreamPlan(body[1:-2], loop, step, item, slots, borrowed_item)


def acyclic_sources(plans: dict[str, StreamPlan], name: str) -> bool:
    seen = set()
    while name in plans:
        if name in seen:
            return False
        seen.add(name)
        successor = getattr(getattr(plans[name].loop.iter, "func", None), "id", None)
        if not isinstance(successor, str):
            return True
        name = successor
    return True


def stream_call(
    compiler: ServiceCompiler, node: ast.AST, region: ast.Module, *, backings: set[str] | None = None
) -> Expr | None:
    if not compiler.optimize_iteration or not isinstance(node, ast.Call) or not isinstance(node.func, ast.Name):
        return None
    name = node.func.id
    plan = compiler.stream_producers.get(name)
    if (
        plan is None
        or node.keywords
        or len(node.args) != len(compiler.functions[name][0])
        or any(isinstance(argument, ast.Starred) for argument in node.args)
    ):
        return None
    roots = set()
    for index in plan.borrowed_slots:
        argument = node.args[index]
        root = place_root(argument)
        if (
            not can_borrow_argument(node.args, index)
            or backings is not None
            and root not in backings
            or (place := compiler.argument_place(argument)) is None
            or place.type != compiler.functions[name][0][index]
        ):
            return None
        if root is not None:
            roots.add(root)
    if roots:
        nodes = list(ast.walk(region))
        if binding_write_reasons(region, roots) or roots & mutable_arguments(compiler, nodes):
            return None
        if any(
            isinstance(call, ast.Call)
            and argument_effects_unknown(call)
            and any(isinstance(use, ast.Name) and use.id in roots for use in ast.walk(call))
            for call in nodes
        ):
            return None
    from .callback_emission import emit_function_call

    call = emit_function_call(compiler, node, name, emitted_name=stream_name(name))
    compiler.record_decision(node, "generator", "stream", "direct_single_use_consumer")
    return Expr(call.code, plan.item, borrowed=plan.borrowed_item)


def borrow_stream_target(compiler: ServiceCompiler, stream: Expr, target: ast.expr, region: ast.Module) -> bool:
    if not stream.borrowed or not isinstance(target, ast.Name):
        return False
    return not binding_write_reasons(region, {target.id}) and target.id not in mutable_arguments(
        compiler, list(ast.walk(region))
    )


def stream_item(stream: Expr, binding: str, borrowed: bool) -> str:
    return f"(*{binding}?).clone()" if stream.borrowed and not borrowed else f"{binding}?"


def emit_stream(compiler: ServiceCompiler, name: str, plan: StreamPlan, args: list[str]) -> str | None:
    from .comprehension_emission import bind_target

    source = plan.loop.iter
    backings = {arg.split(": ", 1)[0] for arg in args if ": &" in arg}
    before = compiler.locals.copy()
    borrowed = compiler.borrowed_parameters.copy()
    strings = compiler.borrowed_str_parameters.copy()
    caches = compiler.cached_map_bindings.copy()
    dictionaries = compiler.defaultdicts.copy(), compiler.defaultdict_sets.copy()
    counters = compiler.counters.copy()
    return_item = compiler.stream_return
    try:
        setup = " ".join(compiler.statement(item) for item in plan.setup)
        region = ast.Module(body=plan.step, type_ignores=[])
        nested = (
            stream_call(compiler, source, region, backings=backings)
            if acyclic_sources(compiler.stream_producers, name)
            else None
        )
        borrowed_item = False
        if nested is not None:
            iterator, item = nested.code, nested.type
            borrowed_item = borrow_stream_target(compiler, nested, plan.loop.target, region)
        elif (
            isinstance(source, ast.Call)
            and isinstance(source.func, ast.Name)
            and source.func.id == "range"
            and len(source.args) in {1, 2, 3}
            and not source.keywords
        ):
            iterator = render_range([compiler.expr(arg, Type("int")).code for arg in source.args])
            item = Type("int")
        else:
            place = compiler.local_read(source) if place_root(source) in backings else None
            value = place if place is not None else compiler.expr(source)
            if value.type.name not in {"list", "tuple_var", "set", "dict", "tuple"} or not value.type.args:
                return None
            item = value.type.args[0]
            if value.type.name == "tuple" and any(typ != item for typ in value.type.args):
                return None
            names = {node.id for node in ast.walk(plan.loop.target) if isinstance(node, ast.Name)}
            readonly = not binding_write_reasons(region, names) and not names & mutable_arguments(
                compiler, list(ast.walk(region))
            )
            rule = select_iteration(value.type.name, value.borrowed, item.name in {"int", "bool", "float"}, readonly)
            iterator = render_iteration(rule, value.type.name, value.code, len(value.type.args))
            borrowed_item = rule.borrowed_item
        target = ast.unparse(plan.loop.target)
        bind_target(compiler, target, item, plan.loop, borrowed_item)
        if isinstance(plan.loop.target, ast.Name):
            target = compiler.binding(target)
        elif isinstance(plan.loop.target, ast.Tuple):
            target = "(" + ", ".join(compiler.binding(part.id) for part in plan.loop.target.elts) + ",)"
        element = stream_item(nested, "__item", borrowed_item) if nested is not None else "__item"
        prefix = f"let {target} = {element};"
        compiler.stream_return = (plan.item, plan.borrowed_item)
        body = " ".join(compiler.block(plan.step))
    finally:
        compiler.locals = before
        compiler.borrowed_parameters = borrowed
        compiler.borrowed_str_parameters = strings
        compiler.cached_map_bindings = caches
        compiler.defaultdicts, compiler.defaultdict_sets = dictionaries
        compiler.counters = counters
        compiler.stream_return = return_item
    rust_args = ", ".join(arg.replace(": &", ": &'a ", 1) if ": &" in arg else arg for arg in args)
    rust_item = ("&'a " if plan.borrowed_item else "") + plan.item.rust()
    return (
        f"fn {stream_name(name)}<'a>({rust_args}) -> rt::Result<impl Iterator<Item=rt::Result<{rust_item}>> + 'a> {{ "
        "Ok(std::iter::once_with(move || { "
        f"let __stream: rt::Result<_> = (move || {{ {setup} "
        f"Ok(({iterator}).into_iter().filter_map(move |__item| {{ "
        f"(|| -> rt::Result<Option<{rust_item}>> {{ {prefix} {body} Ok(None) }})().transpose() "
        "})) })(); "
        "match __stream { Ok(items) => (None, Some(items)), Err(error) => (Some(Err(error)), None) } "
        "}).flat_map(|(error, items)| error.into_iter().chain(items.into_iter().flatten()))) }"
    )
