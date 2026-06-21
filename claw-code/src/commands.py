from __future__ import annotations

import json
from dataclasses import dataclass
from functools import lru_cache
from itertools import islice
from pathlib import Path
from typing import Iterable

from .models import PortingBacklog, PortingModule

SNAPSHOT_PATH = Path(__file__).resolve().parent / 'reference_data' / 'commands_snapshot.json'


@dataclass(frozen=True, slots=True)
class CommandExecution:
    name: str
    source_hint: str
    prompt: str
    handled: bool
    message: str


@lru_cache(maxsize=1)
def load_command_snapshot() -> tuple[PortingModule, ...]:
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


PORTED_COMMANDS = load_command_snapshot()

COMMAND_ALIASES = {
    'plugins': 'plugin',
    'marketplace': 'plugin',
}


@lru_cache(maxsize=1)
def _command_name_map() -> dict[str, PortingModule]:
    """O(1) case-insensitive lookup table from command name to module."""
    return {module.name.lower(): module for module in PORTED_COMMANDS}


@lru_cache(maxsize=1)
def built_in_command_names() -> frozenset[str]:
    return frozenset(module.name for module in PORTED_COMMANDS)


def build_command_backlog() -> PortingBacklog:
    return PortingBacklog(title='Command surface', modules=list(PORTED_COMMANDS))


def command_names() -> list[str]:
    return [module.name for module in PORTED_COMMANDS]


def get_command(name: str) -> PortingModule | None:
    needle = COMMAND_ALIASES.get(name.lower(), name.lower())
    return _command_name_map().get(needle)


def get_commands(
    cwd: str | None = None,
    include_plugin_commands: bool = True,
    include_skill_commands: bool = True,
) -> tuple[PortingModule, ...]:
    if include_plugin_commands and include_skill_commands:
        return PORTED_COMMANDS

    filtered: list[PortingModule] = []
    append = filtered.append
    for module in PORTED_COMMANDS:
        source = module.source_hint.lower()
        if not include_plugin_commands and 'plugin' in source:
            continue
        if not include_skill_commands and 'skills' in source:
            continue
        append(module)
    return tuple(filtered)


def find_commands(query: str, limit: int = 20) -> list[PortingModule]:
    needle = query.lower()
    return list(islice(
        (module for module in PORTED_COMMANDS
         if needle in module.name.lower() or needle in module.source_hint.lower()),
        limit,
    ))


def execute_command(name: str, prompt: str = '') -> CommandExecution:
    module = get_command(name)
    if module is None:
        return CommandExecution(name=name, source_hint='', prompt=prompt, handled=False, message=f'Unknown mirrored command: {name}')
    action = f"Mirrored command '{module.name}' from {module.source_hint} would handle prompt {prompt!r}."
    return CommandExecution(name=module.name, source_hint=module.source_hint, prompt=prompt, handled=True, message=action)


def render_command_index(limit: int = 20, query: str | None = None) -> str:
    modules = find_commands(query, limit) if query else list(islice(PORTED_COMMANDS, limit))
    lines = [f'Command entries: {len(PORTED_COMMANDS)}', '']
    if query:
        lines.extend((f'Filtered by: {query}', ''))
    lines.extend(f'- {module.name} — {module.source_hint}' for module in modules)
    return '\n'.join(lines)
