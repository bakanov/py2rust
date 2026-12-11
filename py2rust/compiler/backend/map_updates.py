"""Emit a scoped mutable borrow of a proven dictionary entry."""

from __future__ import annotations

import ast
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from ..service import ServiceCompiler


def emit_entry_update(compiler: ServiceCompiler, block: ast.If) -> str:
    declaration = block.body[0]
    lookup = declaration.value
    table = lookup.value.id
    local = declaration.target.id
    typ = compiler.locals.get(table)
    if (
        not compiler.optimize
        or typ is None
        or typ.name != "dict"
        or local in compiler.locals
        or table in compiler.borrowed_parameters
        or table in compiler.cached_map_bindings
        or table in compiler.defaultdicts
        or table in compiler.defaultdict_sets
        or table in compiler.counters
    ):
        return "\n".join(compiler.block(block.body, scoped=False))
    key = compiler.expr(lookup.slice, typ.args[0]).code
    previous = compiler.mutable_parameters
    compiler.mutable_parameters = previous | {local}
    compiler.locals[local] = typ.args[1]
    compiler.record_decision(
        declaration, "dictionary_entry_update", "borrow_mut", "confined_alias_and_same_key_writeback"
    )
    try:
        updates = compiler.block(block.body[1:-1])
    finally:
        compiler.mutable_parameters = previous
        del compiler.locals[local]
    binding = f'let {local} = {table}.get_mut(&({key})).ok_or("missing dict key")?;'
    return "{\n" + "\n".join([binding, *updates]) + "\n}"
