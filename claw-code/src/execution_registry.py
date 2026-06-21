from __future__ import annotations

from dataclasses import dataclass
from functools import lru_cache

from .commands import PORTED_COMMANDS, execute_command
from .tools import PORTED_TOOLS, execute_tool


@dataclass(frozen=True, slots=True)
class MirroredCommand:
    name: str
    source_hint: str

    def execute(self, prompt: str) -> str:
        return execute_command(self.name, prompt).message


@dataclass(frozen=True, slots=True)
class MirroredTool:
    name: str
    source_hint: str

    def execute(self, payload: str) -> str:
        return execute_tool(self.name, payload).message


@dataclass(frozen=True, slots=True)
class ExecutionRegistry:
    commands: dict[str, MirroredCommand]
    tools: dict[str, MirroredTool]

    def command(self, name: str) -> MirroredCommand | None:
        return self.commands.get(name.lower())

    def tool(self, name: str) -> MirroredTool | None:
        return self.tools.get(name.lower())


@lru_cache(maxsize=1)
def build_execution_registry() -> ExecutionRegistry:
    return ExecutionRegistry(
        commands={module.name.lower(): MirroredCommand(module.name, module.source_hint) for module in PORTED_COMMANDS},
        tools={module.name.lower(): MirroredTool(module.name, module.source_hint) for module in PORTED_TOOLS},
    )
