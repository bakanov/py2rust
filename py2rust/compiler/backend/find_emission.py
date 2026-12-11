"""Evaluate the supported filtered-generator `next` form without a temporary list."""

from __future__ import annotations

import ast
from typing import TYPE_CHECKING

from .enumeration import streaming_enumeration
from .generator_streams import borrow_stream_target, stream_call, stream_item
from .iteration_ownership import borrowed_source, transferred_source
from ..rules.iteration import render_iteration, select_iteration
from .values import Expr, Type

if TYPE_CHECKING:
    from ..service import ServiceCompiler


def collection_iteration(compiler: ServiceCompiler, source: Expr, node: ast.AST) -> tuple[Type, str]:
    if source.type.name not in {"list", "set", "dict", "tuple", "tuple_var"} or not source.type.args:
        compiler.error(f"generator requires a typed collection, got {source.type} in {ast.unparse(node)}", node)
    item_type = source.type.args[0]
    if source.type.name == "tuple" and any(item != item_type for item in source.type.args):
        compiler.error(f"generator requires homogeneous tuple items, got {source.type} in {ast.unparse(node)}", node)
    return item_type, "keys" if source.type.name == "dict" else "iter"


def emit_find(compiler: ServiceCompiler, node: ast.Call, expected: Type | None) -> Expr:
    target, value_node, conditions = node.py2rust_find
    if len(node.args) != 2:
        compiler.error("filtered next requires an iterable and default", node)
    region = ast.Module(body=[ast.Expr(expr) for expr in [*conditions, value_node, node.args[1]]], type_ignores=[])
    stream = stream_call(compiler, node.args[0], region)
    producer = streaming_enumeration(compiler, node.args[0], region)
    moved = (
        transferred_source(compiler, node.args[0])
        if compiler.comprehension_depth == 0 and producer is None and stream is None
        else None
    )
    borrowed = (
        None
        if moved is not None or producer is not None or stream is not None
        else borrowed_source(compiler, node.args[0], target, value_node, [*conditions, node.args[1]])
    )
    source = stream or (
        producer.source
        if producer is not None
        else moved or (borrowed.value if borrowed is not None else compiler.expr(node.args[0]))
    )
    if stream is None and (
        source.type.name == "Json" or source.type.name == "optional" and source.type.args[0].name == "Json"
    ):
        source = compiler.convert(source, Type("list", (Type("Json"),)), node)
    if (
        stream is None
        and source.type.name == "optional"
        and source.type.args[0].name in {"list", "set", "dict", "tuple", "tuple_var"}
    ):
        source = compiler.convert(source, source.type.args[0], node)
    default = compiler.expr(node.args[1], expected)
    result = expected or default.type
    if default.type != result:
        compiler.error("filtered next default must match the result type", node)
    if stream is not None:
        item_type, method = stream.type, ""
    else:
        item_type, method = (
            (producer.item, "") if producer is not None else collection_iteration(compiler, source, node)
        )
    before = compiler.locals.copy()
    borrowed_before = compiler.borrowed_parameters.copy()
    borrowed_str_before = compiler.borrowed_str_parameters.copy()
    target_node = ast.parse(target, mode="eval").body

    borrow_target = (
        borrow_stream_target(compiler, stream, target_node, region)
        if stream is not None
        else (
            source.borrowed
            and borrowed is not None
            and borrowed.borrow_item
            and item_type.name not in {"int", "float", "bool"}
        )
    )

    def bind(pattern: ast.expr, typ: Type) -> None:
        if isinstance(pattern, ast.Name):
            compiler.locals[pattern.id] = typ
            if borrow_target:
                compiler.borrowed_parameters.add(pattern.id)
                if typ.name == "str":
                    compiler.borrowed_str_parameters.add(pattern.id)
            else:
                compiler.borrowed_parameters.discard(pattern.id)
                compiler.borrowed_str_parameters.discard(pattern.id)
            return
        if isinstance(pattern, ast.Tuple) and typ.name == "tuple" and len(pattern.elts) == len(typ.args):
            for element, element_type in zip(pattern.elts, typ.args):
                bind(element, element_type)
            return
        compiler.error("tuple next target does not match the item type", node)

    bind(target_node, item_type)
    checks = [compiler.expr(condition, Type("bool")).code for condition in conditions]
    value = compiler.expr(value_node, result)
    if value.type != result:
        compiler.error("filtered next result must match its default type", node)
    compiler.locals = before
    compiler.borrowed_parameters = borrowed_before
    compiler.borrowed_str_parameters = borrowed_str_before
    compiler.call_counter += 1
    storage = f"__find_source_{compiler.call_counter}"
    result_name = f"__find_result_{compiler.call_counter}"
    body = ""
    if checks:
        body += "if " + " && ".join(checks) + " { "
    body += f"{result_name} = {value.code}; break;"
    if checks:
        body += " }"
    consume = stream is None and producer is None and not source.borrowed and compiler.move_safe_type(source.type)
    if consume:
        compiler.record_decision(node.args[0], "iteration", "consume", "owned_find_source")
    if stream is not None:
        iteration = storage
        body = f"let {target} = {stream_item(stream, '__stream_item', borrow_target)}; " + body
        target = "__stream_item"
    elif producer is not None:
        iteration = producer.iterator(storage)
    elif source.type.name == "tuple":
        rule = select_iteration("tuple", source.borrowed, item_type.name in {"int", "float", "bool"}, borrow_target)
        iteration = render_iteration(rule, "tuple", storage, len(source.type.args))
    elif consume:
        owned_method = "into_keys" if source.type.name == "dict" else "into_iter"
        iteration = f"{storage}.{owned_method}()"
    elif borrow_target:
        iteration = f"{storage}.{method}()"
    elif item_type.name in {"int", "float", "bool"}:
        iteration = f"{storage}.{method}().copied()"
    else:
        iteration = f"{storage}.{method}().cloned()"
    setup = producer.setup(storage) if producer is not None else f"let {storage} = {source.code}; "
    return Expr(
        f"{{ {setup}let mut {result_name}: {result.rust()} = {default.code}; "
        f"for {target} in {iteration} {{ {body} }} {result_name} }}",
        result,
    )
