# Oreboot Terminal

The terminal is a user-space application with a Python-powered command environment prototype.

## Run the host-side prototype

From the repository root:

```sh
python3 terminal/src/main.py
```

Run its unit tests:

```sh
python3 -m unittest discover -s terminal/src -p 'test_*.py'
```

The current command set is intentionally small: `help`, `version`, `echo`, `clear`, and `exit`. It does not execute arbitrary host commands, and it is not yet connected to an Oreboot kernel or terminal window.

Python is not part of the kernel. On-device execution depends on a working process model, filesystem, runtime port, and permission-checked system APIs.

See [Language and desktop architecture](../docs/LANGUAGE-STRATEGY.md).
