# OMEGA wire v1 (experimental)

Canonical specification location: [Runtimes-OM](https://github.com/Pierreg99/Runtimes-OM/blob/omega/wave-01-foundation/docs/WIRE-V1.md). Exact replicated codec for independent builds, parity verification pending.

12-byte header: ASCII OMGA, version u16 LE = 1, nonzero opcode u16 LE, payload length u32 LE <= 65536. Exact total length; reject trailing bytes, unknown versions and opcode zero. Golden hex: 4f4d47410100020003000000616263. No authentication, transport, opcode registry or native ABI implemented; never use as a security boundary.
