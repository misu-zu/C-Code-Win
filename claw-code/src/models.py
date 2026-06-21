from __future__ import annotations

from dataclasses import dataclass, field
from functools import lru_cache


@dataclass(frozen=True, slots=True)
class Subsystem:
    name: str
    path: str
    file_count: int
    notes: str


@dataclass(frozen=True, slots=True)
class PortingModule:
    name: str
    responsibility: str
    source_hint: str
    status: str = 'planned'


@dataclass(frozen=True, slots=True)
class PermissionDenial:
    tool_name: str
    reason: str
    status: str = 'blocked'


@dataclass(frozen=True, slots=True)
class UsageSummary:
    input_tokens: int = 0
    output_tokens: int = 0

    def add_turn(self, prompt: str, output: str) -> 'UsageSummary':
        return UsageSummary(
            input_tokens=self.input_tokens + word_count(prompt),
            output_tokens=self.output_tokens + word_count(output),
        )


@dataclass(slots=True)
class PortingBacklog:
    title: str
    modules: list[PortingModule] = field(default_factory=list)

    def summary_lines(self) -> list[str]:
        return [
            f'- {module.name} [{module.status}] — {module.responsibility} (from {module.source_hint})'
            for module in self.modules
        ]


@lru_cache(maxsize=1024)
def word_count(text: str) -> int:
    """Return the number of whitespace-separated tokens in *text*.

    This is a fast, allocation-light approximation of ``len(text.split())``.
    It avoids building an intermediate list of words, which matters when the
    text is large (e.g. long tool outputs or compacted summaries).
    """
    count = 0
    in_word = False
    for char in text:
        if char.isspace():
            if in_word:
                in_word = False
        else:
            if not in_word:
                count += 1
                in_word = True
    return count
