"""Find small, function-local list results that can live in stack arena slots."""

from . import ir
from .parameter_policy import statement_targets

MAX_SLOT_ITEMS = 16
MAX_ARENA_ITEMS = 64


def arena_item(typ: ir.ValueType) -> bool:
    if typ.name in {"builtins.int", "builtins.float", "builtins.bool", "None"}:
        return True
    if typ.name == "optional":
        return arena_item(typ.arguments[0])
    return (
        typ.name == "tuple"
        and len(typ.arguments) <= 4
        and all(item.name in {"builtins.int", "builtins.float", "builtins.bool", "None"} for item in typ.arguments)
    )


def capacity(value: ir.Expression) -> int:
    if value.operation == "list":
        return len(value.operands)
    if value.operation == "comprehend" and value.operators and value.operators[0] == "1":
        source = value.operands[1]
        if source.type.name == "tuple":
            return len(source.type.arguments)
        if source.operation == "list":
            return len(source.operands)
    return 0


def local_read(value: ir.Expression, binding: str, direct: bool = False) -> bool:
    if value.operation == "name":
        return value.value != binding or direct
    if value.operation == "assign_expr" and value.value == binding:
        return False
    allowed: tuple[int, ...] | range = ()
    if (
        value.operation in {"index", "truthy", "find"}
        or value.operation == "call"
        and value.value in {"builtins.len", "builtins.bool"}
    ):
        allowed = (0,)
    elif value.operation == "comprehend":
        allowed = range(1, 1 + int(value.operators[0]))
    elif value.operation == "compare_chain" and value.operators in {("in",), ("not in",)}:
        allowed = (1,)
    return all(local_read(item, binding, index in allowed) for index, item in enumerate(value.operands))


def read_region(body: tuple[ir.Statement, ...], binding: str) -> bool:
    return all(
        binding not in statement_targets(statement)
        and all(
            local_read(value, binding, statement.operation == "for" and index == 0)
            for index, value in enumerate(statement.expressions)
        )
        and all(read_region(block, binding) for block in statement.blocks)
        and all(handler.binding != binding and read_region(handler.body, binding) for handler in statement.handlers)
        for statement in body
    )


def arena_declarations(function: ir.Function, captured: set[str]) -> dict[ir.Statement, int]:
    if function.generator:
        return {}
    slots = {}
    remaining = MAX_ARENA_ITEMS
    external_bindings = {parameter.name for parameter in function.parameters} | captured
    for index, statement in enumerate(function.body):
        typ, name = statement.target_type, statement.target
        if (
            statement.operation != "assign"
            or name is None
            or name in external_bindings
            or typ is None
            or typ.name != "builtins.list"
            or not typ.arguments
            or not arena_item(typ.arguments[0])
        ):
            continue
        size = capacity(statement.expressions[0])
        if (
            0 < size <= min(MAX_SLOT_ITEMS, remaining)
            and read_region(function.body[:index], name)
            and read_region(function.body[index + 1 :], name)
        ):
            slots[statement] = size
            remaining -= size
    return slots
