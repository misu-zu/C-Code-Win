from __future__ import annotations

import json
from dataclasses import dataclass
from functools import lru_cache
from itertools import islice
from pathlib import Path

from .models import PortingBacklog, PortingModule
from .permissions import ToolPermissionContext

SNAPSHOT_PATH = Path(__file__).resolve().parent / 'reference_data' / 'tools_snapshot.json'

SIMPLE_MODE_TOOLS = {'BashTool', 'FileReadTool', 'FileEditTool'}


@dataclass(frozen=True, slots=True)
class ToolExecution:
    name: str
    source_hint: str
    payload: str
    handled: bool
    message: str


@lru_cache(maxsize=1)
def load_tool_snapshot() -> tuple[PortingModule, ...]:
    raw_entries = json.loads(SNAPSHOT_PATH.read_text())
    return tuple(
        PortingModule(
            name=entry['name'],
            responsibility=entry['responsibility'],
            source_hint=entry['source_hint'],
            status='mirrored',
        )
        for entry in raw_entries
    )


PORTED_TOOLS = load_tool_snapshot()


@lru_cache(maxsize=1)
def _tool_name_map() -> dict[str, PortingModule]:
    """O(1) case-insensitive lookup table from tool name to module."""
    return {module.name.lower(): module for module in PORTED_TOOLS}


@lru_cache(maxsize=1)
def _tool_search_haystacks() -> tuple[tuple[str, ...], tuple[str, ...]]:
    """Pre-computed lowercase name/source hints for fast substring filtering."""
    names = tuple(module.name.lower() for module in PORTED_TOOLS)
    sources = tuple(module.source_hint.lower() for module in PORTED_TOOLS)
    return names, sources


def build_tool_backlog() -> PortingBacklog:
    return PortingBacklog(title='Tool surface', modules=list(PORTED_TOOLS))


def tool_names() -> list[str]:
    return [module.name for module in PORTED_TOOLS]


def get_tool(name: str) -> PortingModule | None:
    return _tool_name_map().get(name.lower())


def filter_tools_by_permission_context(
    tools: tuple[PortingModule, ...],
    permission_context: ToolPermissionContext | None = None,
) -> tuple[PortingModule, ...]:
    if permission_context is None:
        return tools
    return tuple(module for module in tools if not permission_context.blocks(module.name))


def get_tools(
    simple_mode: bool = False,
    include_mcp: bool = True,
    permission_context: ToolPermissionContext | None = None,
) -> tuple[PortingModule, ...]:
    if not simple_mode and include_mcp and permission_context is None:
        return PORTED_TOOLS

    filtered: list[PortingModule] = []
    append = filtered.append
    for module in PORTED_TOOLS:
        if simple_mode and module.name not in SIMPLE_MODE_TOOLS:
            continue
        if not include_mcp:
            lower_name = module.name.lower()
            lower_source = module.source_hint.lower()
            if 'mcp' in lower_name or 'mcp' in lower_source:
                continue
        append(module)
    return filter_tools_by_permission_context(tuple(filtered), permission_context)


def find_tools(query: str, limit: int = 20) -> list[PortingModule]:
    needle = query.lower()
    names, sources = _tool_search_haystacks()
    return list(islice(
        (module for module, name, source in zip(PORTED_TOOLS, names, sources)
         if needle in name or needle in source),
        limit,
    ))


def execute_tool(
    name: str,
    payload: str = '',
    permission_context: ToolPermissionContext | None = None,
) -> ToolExecution:
    module = get_tool(name)
    if module is None:
        return ToolExecution(name=name, source_hint='', payload=payload, handled=False, message=f'Unknown mirrored tool: {name}')
    if permission_context and permission_context.blocks(module.name):
        return ToolExecution(name=module.name, source_hint=module.source_hint, payload=payload, handled=False, message=f"Permission denied for mirrored tool '{module.name}'.")
    if permission_context:
        scope_decision = permission_context.validate_payload_scope(module.name, payload)
        if not scope_decision.allowed:
            return ToolExecution(
                name=module.name,
                source_hint=module.source_hint,
                payload=payload,
                handled=False,
                message=(
                    f"Permission denied for mirrored tool '{module.name}': {scope_decision.reason}"
                    f" (candidate={scope_decision.candidate!r}, resolved={scope_decision.resolved!r})."
                ),
            )
    action = f"Mirrored tool '{module.name}' from {module.source_hint} would handle payload {payload!r}."
    return ToolExecution(name=module.name, source_hint=module.source_hint, payload=payload, handled=True, message=action)


def render_tool_index(limit: int = 20, query: str | None = None) -> str:
    modules = find_tools(query, limit) if query else list(islice(PORTED_TOOLS, limit))
    lines = [f'Tool entries: {len(PORTED_TOOLS)}', '']
    if query:
        lines.extend((f'Filtered by: {query}', ''))
    lines.extend(f'- {module.name} — {module.source_hint}' for module in modules)
    return '\n'.join(lines)
