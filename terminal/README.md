# Oreboot Terminal

The planned terminal is a user-space application with a native terminal frontend and a Python-powered interactive command environment.

Python is not part of the kernel. Begin with a host-side prototype; on-device execution depends on a working process model, filesystem, runtime port, and permission-checked system APIs.

See [Language and desktop architecture](../docs/LANGUAGE-STRATEGY.md) for the component boundaries and staged plan.
