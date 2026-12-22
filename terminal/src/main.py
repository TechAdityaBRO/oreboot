#!/usr/bin/env python3
"""Host-side prototype of Oreboot's Python command environment.

This is a developer prototype, not a kernel shell. Commands are deliberately
limited to a small built-in set; arbitrary system command execution is omitted.
"""

from __future__ import annotations

import shlex
import sys

VERSION = "Oreboot Terminal Prototype 0.1.0"

HELP = """Commands:
  help             Show this help
  version          Show terminal version
  echo <text...>   Print text
  clear            Clear the terminal display
  exit             Leave the terminal
"""


def execute(line: str) -> bool:
    """Execute one built-in command. Return False when the REPL should exit."""
    try:
        parts = shlex.split(line)
    except ValueError as error:
        print(f"parse error: {error}")
        return True

    if not parts:
        return True

    command, *args = parts

    if command == "help":
        print(HELP, end="")
    elif command == "version":
        print(VERSION)
    elif command == "echo":
        print(" ".join(args))
    elif command == "clear":
        # ANSI clear sequence; no external process is launched.
        print("\033[2J\033[H", end="", flush=True)
    elif command in {"exit", "quit"}:
        return False
    else:
        print(f"oreboot: unknown command: {command}")
        print("Type 'help' to see available commands.")

    return True


def main() -> int:
    print(f"{VERSION}\nType 'help' for commands.")
    while True:
        try:
            line = input("oreboot> ")
        except EOFError:
            print()
            return 0
        except KeyboardInterrupt:
            print()
            continue

        if not execute(line):
            return 0


if __name__ == "__main__":
    raise SystemExit(main())
