"""Find scalar list storage that a loop can clear and reuse."""

from . import ir

_SCALARS = frozenset({"builtins.int", "builtins.float", "builtins.bool", "None"})
_LIST_METHODS = frozenset({"append", "extend", "clear", "pop", "reverse"})
_LIST_READS = frozenset({"builtins.len", "builtins.bool"})


def scalar(typ: ir.ValueType) -> bool:
    return typ.name in _SCALARS or typ.name == "tuple" and all(scalar(item) for item in typ.arguments)


def local_use(expr: ir.Expression, binding: str, allow_binding: bool = False, *, initialized: bool) -> bool:
    if expr.operation == "name":
        return expr.value != binding or allow_binding
    if expr.operation == "assign_expr" and expr.value == binding:
        return False
    allow_first = initialized and (
        (expr.operation == "method_call" and expr.value in _LIST_METHODS)
        or (expr.operation == "call" and expr.value in _LIST_READS)
        or (expr.operation == "index" and scalar(expr.type))
        or expr.operation == "truthy"
    )
    return all(
        local_use(operand, binding, allow_first and index == 0, initialized=initialized)
        for index, operand in enumerate(expr.operands)
    )


def local_region(body: tuple[ir.Statement, ...], binding: str, *, initialized: bool) -> bool:
    for statement in body:
        if statement.target == binding:
            return False
        if not all(
            local_use(
                expr, binding, initialized and statement.operation == "for" and index == 0, initialized=initialized
            )
            for index, expr in enumerate(statement.expressions)
        ):
            return False
        if not all(local_region(block, binding, initialized=initialized) for block in statement.blocks):
            return False
        if not all(
            handler.binding != binding and local_region(handler.body, binding, initialized=initialized)
            for handler in statement.handlers
        ):
            return False
    return True


def scratch_declarations(loop: ir.Statement) -> frozenset[str]:
    """Only reuse fresh, scope-local lists whose full value never escapes."""
    result = set()
    body = loop.blocks[0]
    for index, statement in enumerate(body):
        binding, typ = statement.target, statement.target_type
        if (
            statement.operation != "assign"
            or not statement.declaration
            or binding is None
            or typ is None
            or typ.name != "builtins.list"
            or not scalar(typ.arguments[0])
            or statement.expressions[0].operation != "list"
            or statement.expressions[0].operands
        ):
            continue
        if (
            all(local_use(expr, binding, initialized=False) for expr in loop.expressions)
            and local_region(body[:index], binding, initialized=False)
            and local_region(body[index + 1 :], binding, initialized=True)
        ):
            result.add(binding)
    return frozenset(result)
