# Oreboot SystemApps

This directory defines the planned application catalogue for the future Oreboot desktop. It is a source-and-integration manifest, **not a collection of installed binaries**.

The intended installed location is:

`C:\\Oreboot\\SystemApps\\`

## Application catalogue

| Application | Planned location | Upstream | Classification |
|---|---|---|---|
| PGlove | `Browser/PGlove` | [TechAdityaBRO/PGlove](https://github.com/TechAdityaBRO/PGlove) | Browser |
| Azure Developer CLI | `Development/AzureDevCLI` | [Azure/azure-dev](https://github.com/Azure/azure-dev) | Developer CLI |
| Azure SDK | `Development/AzureSDK` | [Azure/azure-sdk](https://github.com/Azure/azure-sdk) | SDK/library collection |
| Calculator | `Productivity/Calculator` | [microsoft/calculator](https://github.com/microsoft/calculator) | Desktop application |
| PowerShell | `Development/PowerShell` | [PowerShell/PowerShell](https://github.com/PowerShell/PowerShell) | Shell and scripting runtime |
| PowerToys | `Productivity/PowerToys` | [microsoft/PowerToys](https://github.com/microsoft/PowerToys) | Utility suite |
| PWABuilder | `Development/PWABuilder` | [pwabuilder.com](https://pwabuilder.com/) | Web-based development service |
| Windows Terminal | `Terminal/WindowsTerminal` | [microsoft/Terminal](https://github.com/microsoft/Terminal) | Terminal application |
| Visual Studio Code | `Development/VSCode` | [microsoft/vscode](https://github.com/microsoft/vscode) | Code editor |
| Kubernetes Tools for VS Code | `Development/VSCodeKubernetesTools` | [vscode-kubernetes-tools](https://github.com/vscode-kubernetes-tools/vscode-kubernetes-tools) | VS Code extension |
| Windows Subsystem for Linux | `Compatibility/WSL` | [Microsoft Learn: WSL](https://learn.microsoft.com/windows/wsl) | Compatibility subsystem target |

Machine-readable metadata is in [catalog.toml](catalog.toml).

## Integration policy

1. Keep each upstream project independently versioned and preserve its licence, notices, trademarks, and attribution.
2. Do not copy upstream source into Oreboot or redistribute upstream binaries until its licence and redistribution terms have been reviewed.
3. Do not assume a Windows build runs on Oreboot. Each application needs a native port, a supported runtime, or a separately designed compatibility environment.
4. Treat SDKs and extensions as dependencies of their host tools, not as standalone desktop programs.
5. Treat PWABuilder as a web service unless a separately licensed and supported local component is identified.
6. Treat WSL as a subsystem project requiring Linux ABI, kernel, virtualization/resource, and userspace compatibility work—not as a normal app install.
7. Keep application installation separate from the kernel and boot path. A missing optional app must never prevent Oreboot from booting.

## Current status

All entries are **planned targets only**. This catalogue does not add application source code, executables, packages, a package manager, Windows API compatibility, .NET support, Linux compatibility, or a functioning desktop launcher. The current Oreboot kernel and storage limitations remain unchanged.

Before shipping an application, record its upstream version/commit, licence review, required APIs and runtimes, build recipe, package integrity, install/uninstall behavior, and automated compatibility tests.
