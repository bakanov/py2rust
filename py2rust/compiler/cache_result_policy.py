"""Recognize functions that compute and store a cached result on lookup miss."""

from . import ir
from .view_policy import statements


def memoized_results(modules: tuple[ir.Module, ...]) -> frozenset[str]:
    functions = [function for module in modules for function in module.functions]
    cache_getters = {
        function.name
        for function in functions
        if function.result.name == "builtins.dict"
        and len(function.body) == 1
        and function.body[0].operation == "return"
        and function.body[0].expressions
        and function.body[0].expressions[0].operation == "cached_property"
    }
    return frozenset(function.name for function in functions if cache_result(function, cache_getters))


def cache_result(function: ir.Function, cache_getters: set[str]) -> bool:
    if len(function.body) < 4 or function.result.name not in {
        "builtins.tuple",
        "tuple",
        "builtins.str",
        "builtins.bytes",
    }:
        return False
    *prologue, lookup, branch, returned = function.body
    if (
        lookup.operation != "assign"
        or lookup.target in {parameter.name for parameter in function.parameters}
        or returned.operation != "return"
        or not returned.expressions
        or not named(returned.expressions[0], lookup.target)
        or branch.operation != "if"
        or len(branch.expressions) != 1
        or len(branch.blocks) != 2
        or branch.blocks[1]
        or len(branch.blocks[0]) < 2
    ):
        return False
    get = lookup.expressions[0]
    test = branch.expressions[0]
    if (
        get.operation != "method_call"
        or get.value != "get"
        or len(get.operands) != 2
        or test.operation != "compare_chain"
        or test.operators != ("is",)
        or not named(test.operands[0], lookup.target)
        or test.operands[1].operation != "literal"
        or test.operands[1].value is not None
    ):
        return False
    cache, key = get.operands
    if (
        cache.operation != "name"
        or cache.type.name != "builtins.dict"
        or key.operation != "name"
        or cache.type.arguments != (key.type, function.result)
    ):
        return False
    leading = statements(tuple(prologue))
    if any(item.operation == "return" or item.target == lookup.target for item in leading):
        return False
    aliases = [item for item in leading if item.target == cache.value]
    if (
        len(aliases) != 1
        or not any(item is aliases[0] for item in prologue)
        or aliases[0].operation != "assign"
        or cache.value in {parameter.name for parameter in function.parameters}
        or aliases[0].expressions[0].operation != "call"
        or aliases[0].expressions[0].value not in cache_getters
    ):
        return False
    *miss, compute, store = branch.blocks[0]
    if (
        compute.operation != "assign"
        or compute.target != lookup.target
        or compute.expressions[0].type != function.result
        or store.operation != "store_index"
        or len(store.expressions) != 3
        or not named(store.expressions[0], lookup.target)
        or not named(store.expressions[1], cache.value)
        or not named(store.expressions[2], key.value)
    ):
        return False
    protected = {lookup.target, key.value, cache.value}
    return all(
        item.operation != "return"
        and item.target not in protected
        and all(safe(expr, protected) for expr in item.expressions)
        for item in statements(tuple(miss))
    ) and safe(compute.expressions[0], protected)


def named(expression: ir.Expression, name: object) -> bool:
    return expression.operation == "name" and expression.value == name


def safe(expression: ir.Expression, protected: set[object]) -> bool:
    if expression.operation in {"name", "assign_expr"} and expression.value in protected:
        return False
    return all(safe(operand, protected) for operand in expression.operands)
