"""Keep a proven scratch list's allocation across loop iterations."""

from __future__ import annotations

import ast
from contextlib import contextmanager
from typing import TYPE_CHECKING, Iterator

from .values import Type

if TYPE_CHECKING:
    from ..service import ServiceCompiler


def stack_arenas(compiler: ServiceCompiler, statements: list[ast.stmt]) -> list[str]:
    groups: dict[Type, list[tuple[ast.AnnAssign, int]]] = {}
    if not compiler.optimize_iteration:
        return []
    for declaration in statements:
        if not isinstance(declaration, ast.AnnAssign):
            continue
        size = getattr(declaration, "py2rust_arena_size", 0)
        if size:
            typ = compiler.typ(declaration.annotation)
            groups.setdefault(typ.args[0], []).append((declaration, size))
    setup = []
    for index, (typ, declarations) in enumerate(groups.items()):
        arena = f"__scratch_arena_{index}"
        total = sum(size for _, size in declarations)
        setup.append(f"let mut {arena}: [{typ.rust()}; {total}] = [Default::default(); {total}];")
        rest = f"&mut {arena}[..]"
        for offset, (declaration, size) in enumerate(declarations):
            slot = f"__scratch_slot_{index}_{offset}"
            compiler.arena_slots[id(declaration)] = slot
            if offset == len(declarations) - 1:
                setup.append(f"let {slot} = {rest};")
            else:
                next_rest = f"__scratch_rest_{index}_{offset}"
                setup.append(f"let ({slot}, {next_rest}) = ({rest}).split_at_mut({size});")
                rest = next_rest
    return setup


def bind_arena_list(compiler: ServiceCompiler, node: ast.AnnAssign, typ: Type) -> str | None:
    slot = compiler.arena_slots.get(id(node))
    if slot is None:
        return None
    if isinstance(node.value, ast.List):
        items = ", ".join(compiler.expr(value, typ.args[0]).code for value in node.value.elts)
        code = f"{{ {slot}.copy_from_slice(&[{items}]); &*{slot} }}"
    else:
        from .comprehension_emission import emit_comprehension

        code = emit_comprehension(compiler, node.value, typ, arena_slot=slot).code
    name = node.target.id
    compiler.locals[name] = typ
    compiler.borrowed_parameters.add(name)
    compiler.record_decision(node, "scratch_buffer", "stack_arena", "bounded_list_does_not_escape_function")
    return f"let {name}: &[{typ.args[0].rust()}] = {code};"


@contextmanager
def scratch_storage(compiler: ServiceCompiler, node: ast.For | ast.While) -> Iterator[list[str]]:
    before = compiler.scratch_buffers.copy()
    setup = []
    if compiler.optimize_iteration:
        for declaration in node.body:
            if not getattr(declaration, "py2rust_scratch_buffer", False):
                continue
            name = declaration.target.id
            if name in compiler.locals:
                continue
            typ = compiler.typ(declaration.annotation)
            setup.append(f"let mut {name}: {typ.rust()} = Vec::new();")
            compiler.scratch_buffers[id(declaration)] = name
            compiler.record_decision(declaration, "scratch_buffer", "reuse", "scalar_list_does_not_escape_iteration")
    try:
        yield setup
    finally:
        compiler.scratch_buffers = before
    return
