"""Render synchronous comprehensions as nested result-construction loops."""

from __future__ import annotations

import ast
from typing import TYPE_CHECKING

from .enumeration import streaming_enumeration
from .find_emission import collection_iteration
from .generator_streams import borrow_stream_target, stream_call, stream_item
from .iteration_ownership import borrowed_source, dynamic_type, transferred_source
from ..rules.iteration import render_iteration, select_iteration
from .values import Expr, Type

if TYPE_CHECKING:
    from ..service import ServiceCompiler


def bind_target(compiler: ServiceCompiler, target: str, item_type: Type, node: ast.Call, borrowed: bool) -> None:
    target_node = ast.parse(target, mode="eval").body

    def bind(pattern: ast.expr, typ: Type) -> None:
        if isinstance(pattern, ast.Name):
            compiler.locals[pattern.id] = typ
            if borrowed:
                compiler.borrowed_parameters.add(pattern.id)
                if typ.name == "str":
                    compiler.borrowed_str_parameters.add(pattern.id)
            else:
                compiler.borrowed_parameters.discard(pattern.id)
                compiler.borrowed_str_parameters.discard(pattern.id)
            return
        if isinstance(pattern, ast.Tuple) and typ.name == "tuple" and len(pattern.elts) == len(typ.args):
            for item, item_type in zip(pattern.elts, typ.args):
                bind(item, item_type)
            return
        compiler.error("tuple comprehension target does not match the item type", node)

    bind(target_node, item_type)


def emit_comprehension(
    compiler: ServiceCompiler, node: ast.Call, expected: Type | None, *, arena_slot: str | None = None
) -> Expr:
    targets, value_node, sources, conditions, result_kind = node.py2rust_comprehension
    reduction, lazy = getattr(node, "py2rust_reduction", ("", False))
    if reduction:
        # The outer expression coerces the result, never the individual items.
        expected = None
    if expected is not None and expected.name == "optional":
        expected = expected.args[0]
    if expected is not None and expected.name == "Json":
        expected = Type("list", (Type("Json"),))
    expected_item = (
        Type("tuple", expected.args)
        if expected is not None and expected.name == "dict"
        else expected.args[0] if expected is not None and expected.name in {"list", "set"} and expected.args else None
    )
    before = compiler.locals.copy()
    borrowed_before = compiler.borrowed_parameters.copy()
    borrowed_str_before = compiler.borrowed_str_parameters.copy()
    depth = compiler.comprehension_depth
    compiler.comprehension_depth = depth + 1
    assignments = {
        target.target.id
        for expression in (*sources, *(condition for group in conditions for condition in group), value_node)
        for target in ast.walk(expression)
        if isinstance(target, ast.NamedExpr)
    }
    from .legacy_adapter import annotation

    for expression in (*sources, *(condition for group in conditions for condition in group), value_node):
        for target in ast.walk(expression):
            if isinstance(target, ast.NamedExpr) and target.target.id in assignments:
                value_type = getattr(target.value, "py2rust_value_type", None)
                if value_type is not None:
                    compiler.locals[target.target.id] = compiler.typ(annotation(value_type))
    levels = []
    for index, (target, source_node) in enumerate(zip(targets, sources)):
        compiler.call_counter += 1
        storage = f"__comprehension_source_{compiler.call_counter}"
        later = [
            value_node,
            *sources[index + 1 :],
            *(condition for group in conditions[index:] for condition in group),
        ]
        region = ast.Module(body=[ast.Expr(expression) for expression in later], type_ignores=[])
        stream = stream_call(compiler, source_node, region)
        if stream is not None:
            borrowed = borrow_stream_target(compiler, stream, ast.parse(target, mode="eval").body, region)
            bind_target(compiler, target, stream.type, node, borrowed)
            checks = [compiler.expr(condition, Type("bool")).code for condition in conditions[index]]
            item = f"__stream_item_{compiler.call_counter}"
            levels.append((item, "", stream.code, checks, "", f"let {target} = {stream_item(stream, item, borrowed)}; "))
            continue
        producer = streaming_enumeration(compiler, source_node, region)
        if producer is not None:
            bind_target(compiler, target, producer.item, node, False)
            checks = [compiler.expr(condition, Type("bool")).code for condition in conditions[index]]
            levels.append(
                (target, producer.setup(storage), producer.iterator(storage), checks, producer.capacity(storage), "")
            )
            continue
        moved = transferred_source(compiler, source_node) if index == 0 and depth == 0 else None
        borrowed = (
            None if moved is not None else borrowed_source(compiler, source_node, target, value_node, conditions[index])
        )
        source = moved or (borrowed.value if borrowed is not None else compiler.expr(source_node))
        if source.type.name == "Json" or source.type.name == "optional" and source.type.args[0].name == "Json":
            source = compiler.convert(source, Type("list", (Type("Json"),)), node)
        if source.type.name == "optional" and source.type.args[0].name in {"list", "set", "dict", "tuple", "tuple_var"}:
            source = compiler.convert(source, source.type.args[0], node)
        item_type, method = collection_iteration(compiler, source, node)
        borrow_target = (
            source.borrowed
            and borrowed is not None
            and borrowed.borrow_item
            and not dynamic_type(item_type)
            and item_type.name not in {"int", "float", "bool"}
        )
        bind_target(compiler, target, item_type, node, borrow_target)
        checks = [compiler.expr(condition, Type("bool")).code for condition in conditions[index]]

        def dynamic(typ: Type) -> bool:
            return typ.name == "union" or any(dynamic(item) for item in typ.args)

        consume = dynamic(item_type) or (not source.borrowed and compiler.move_safe_type(source.type))
        if consume and not dynamic(item_type):
            compiler.record_decision(source_node, "iteration", "consume", "owned_comprehension_source")
        if source.type.name == "tuple":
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
        setup = f"let {storage} = ({source.code}); "
        capacity = str(len(source.type.args)) if source.type.name == "tuple" else f"{storage}.len()"
        levels.append((target, setup, iteration, checks, capacity, ""))
    value = compiler.expr(value_node, expected_item)
    declarations = " ".join(
        f"let mut {compiler.binding(target)}: {compiler.locals[target].rust()};" for target in sorted(assignments)
    )
    compiler.locals = before
    compiler.borrowed_parameters = borrowed_before
    compiler.borrowed_str_parameters = borrowed_str_before
    compiler.comprehension_depth = depth
    compiler.call_counter += 1
    result_name = f"__comprehension_result_{compiler.call_counter}"
    if reduction:
        mode = "short_circuit" if lazy and reduction in {"any", "all"} else "fold"
        compiler.record_decision(node, "comprehension_reduction", mode, reduction)
    label = ""
    source_setup = ""
    if reduction in {"any", "all"}:
        if value.type.name not in {"bool", "int"}:
            compiler.error(f"{reduction} requires Boolean or integer items, got {value.type}", node)
        predicate = value.code if value.type.name == "bool" else f"({value.code}) != 0"
        result = Type("bool")
        identity = "true" if reduction == "all" else "false"
        if lazy:
            label = f"'{result_name}: "
            decisive = f"!({predicate})" if reduction == "all" else predicate
            answer = "false" if reduction == "all" else "true"
            body = f"if {decisive} {{ break '{result_name} {answer}; }}"
            initialize = ""
            final = identity
        else:
            update = "&=" if reduction == "all" else "|="
            body = f"{result_name} {update} ({predicate});"
            initialize = f"let mut {result_name}: bool = {identity};"
            final = result_name
    elif reduction == "sum":
        if value.type.name not in {"bool", "int", "float"}:
            compiler.error(f"sum requires numeric items, got {value.type}", node)
        result = Type("float") if value.type.name == "float" else Type("int")
        zero = "0.0" if result.name == "float" else "0"
        term = f"({value.code}) as i64" if value.type.name == "bool" else value.code
        initialize = f"let mut {result_name}: {result.rust()} = {zero};"
        body = f"{result_name} += {term};"
        final = result_name
    else:
        if expected is not None and expected.name == "tuple" and all(item == value.type for item in expected.args):
            expected = Type("list", (value.type,))
        result = expected or Type(
            result_kind.removeprefix("builtins.") if result_kind in {"builtins.set", "builtins.dict"} else "list",
            value.type.args if result_kind == "builtins.dict" else (value.type,),
        )
        if result not in {
            Type("list", (value.type,)),
            Type("set", (value.type,)),
            Type("dict", value.type.args) if value.type.name == "tuple" else Type("dict"),
        }:
            compiler.error(f"comprehension result does not match its expected type: {result} from {value.type}", node)
        if arena_slot is not None:
            length = f"{result_name}_len"
            body = f"{arena_slot}[{length}] = {value.code}; {length} += 1;"
            initialize = f"let mut {length} = 0usize;"
            final = f"&{arena_slot}[..{length}]"
        elif result.name == "dict":
            body = f"{{ let (__key, __value) = {value.code}; {result_name}.insert(__key, __value); }}"
            empty = "indexmap::IndexMap::new()"
        else:
            method = "insert" if result.name == "set" else "push"
            body = f"{result_name}.{method}({value.code});"
            empty = "std::collections::BTreeSet::new()" if result.name == "set" else "Vec::new()"
        if (
            arena_slot is None
            and compiler.optimize_iteration
            and result.name == "list"
            and len(levels) == 1
            and not levels[0][3]
            and levels[0][4]
        ):
            _, source_setup, _, _, capacity, _ = levels[0]
            empty = f"Vec::with_capacity({capacity})"
            compiler.record_decision(node, "result_capacity", "preallocate", "one_result_per_source_item")
        if arena_slot is None:
            initialize = f"let mut {result_name}: {result.rust()} = {empty};"
            final = result_name
    for target, setup, iteration, checks, _, unpack in reversed(levels):
        if checks:
            body = "if " + " && ".join(checks) + " { " + body + " }"
        body = f"for {target} in {iteration} {{ {unpack}{body} }}"
        if not source_setup:
            body = setup + body
    return Expr(
        f"{label}{{ {declarations} {source_setup}{initialize} {body} {final} }}",
        result,
        borrowed=arena_slot is not None,
    )
