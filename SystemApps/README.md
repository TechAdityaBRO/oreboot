# Oreboot SystemApps

Intended install location: C:\Oreboot\SystemApps\

| Application | Location | Current status |
|---|---|---|
| Oreboot Calculator | Productivity/Calculator | Native C++20 calculator core; not yet a boot-connected app window |
| PGlove | Browser/PGlove | Planned; requires browser/runtime integration |
| Azure Developer CLI | Development/AzureDevCLI | Planned; requires supported host/runtime |
| Azure SDK | Development/AzureSDK | SDK/library collection, not a standalone app |
| Microsoft Calculator | Upstream reference | Reference only; Oreboot uses its own native calculator core |
| PowerShell | Development/PowerShell | Planned; requires .NET/runtime and OS services |
| PowerToys | Productivity/PowerToys | Planned; requires Windows-specific services and APIs |
| PWABuilder | Development/PWABuilder | Web service |
| Windows Terminal | Terminal/WindowsTerminal | Planned; requires terminal and process services |
| Visual Studio Code | Development/VSCode | Planned; requires supported runtime and platform services |
| Kubernetes Tools for VS Code | Development/VSCodeKubernetesTools | VS Code extension; depends on VS Code |
| WSL | Compatibility/WSL | Compatibility-subsystem target, not a normal app |

Machine-readable metadata is in catalog.toml.

## Integration rules
1. Preserve upstream licences, notices, trademarks and attribution.
2. Do not redistribute upstream source or binaries before licence review.
3. Windows executables are not assumed to run on Oreboot; native ports or a
   separately implemented compatibility layer are required.
4. SDKs and extensions are dependencies of their host tools. PWABuilder is a
   web service.
5. Optional applications must never prevent the OS from booting.

## What is real today
The Calculator directory contains native C++20 arithmetic and input-state
logic with automated host tests. It is not yet wired to a booted desktop
session. Other catalogue entries remain planned targets. No claim is made
that PGlove, PowerShell, VS Code, PowerToys, Windows Terminal, WSL or the
other upstream projects currently execute on Oreboot.
