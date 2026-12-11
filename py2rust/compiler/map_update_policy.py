"""Recognize dictionary entry aliases with a confined mutation and writeback."""

from . import ir
from .parameter_policy import write_reasons
from .view_policy import statements

MUTATORS = frozenset({"add", "append", "clear", "discard", "extend", "insert", "update", "reverse", "sort"})


def mentions(value: ir.Expression, names: set[str]) -> bool:
    return (
        value.operation in {"name", "assign_expr"}
        and value.value in names
        or any(mentions(operand, names) for operand in value.operands)
    )


def region_mentions(body: tuple[ir.Statement, ...], names: set[str]) -> bool:
    return any(
        item.target in names or any(mentions(value, names) for value in item.expressions) for item in statements(body)
    )


def same_place(left: ir.Expression, right: ir.Expression) -> bool:
    return left.operation == right.operation and left.value == right.value and left.type == right.type


def immutable_key(typ: ir.ValueType) -> bool:
    return typ.name in {"builtins.int", "builtins.bool", "builtins.str", "builtins.bytes", "None"} or (
        typ.name in {"tuple", "builtins.tuple"} and all(immutable_key(item) for item in typ.arguments)
    )


def mutation_region(body: tuple[ir.Statement, ...], local: str, table: str, key: ir.Expression) -> bool:
    updated = False
    for item in statements(body):
        if item.operation in {"return", "raise", "reraise", "break", "continue", "try", "resource_scope"}:
            return False
        if item.target in {local, table}:
            return False
        for expression in item.expressions:
            if mentions(expression, {table}):
                return False
            if not mentions(expression, {local}):
                continue
            if (
                item.operation != "expression"
                or expression.operation != "method_call"
                or expression.value not in MUTATORS
                or expression.operands[0].operation != "name"
                or expression.operands[0].value != local
                or any(mentions(value, {local}) for value in expression.operands[1:])
            ):
                return False
            updated = True
    if key.operation == "name":
        function = ir.Function("", (), ir.ValueType("None"), body, key.source)
        if write_reasons(function, {str(key.value)}):
            return False
    return updated


def entry_updates(body: tuple[ir.Statement, ...]) -> tuple[tuple[int, int], ...]:
    found = []
    end = -1
    for start, declaration in enumerate(body):
        if start <= end or declaration.operation != "assign" or declaration.target is None:
            continue
        lookup = declaration.expressions[0]
        if lookup.operation != "index" or lookup.type.name not in {"builtins.list", "builtins.set"}:
            continue
        table, key = lookup.operands
        if (
            table.operation != "name"
            or table.type.name != "builtins.dict"
            or key.operation not in {"name", "literal"}
            or not immutable_key(key.type)
        ):
            continue
        local = declaration.target
        for index in range(start + 2, len(body)):
            commit = body[index]
            if commit.operation != "store_index":
                continue
            value, destination, where = commit.expressions
            if value.operation != "name" or value.value != local or not same_place(table, destination):
                continue
            if not same_place(key, where) or region_mentions(body[index + 1 :], {local}):
                break
            if mutation_region(body[start + 1 : index], local, str(table.value), key):
                found.append((start, index))
                end = index
            break
    return tuple(found)
