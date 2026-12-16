import ctypes
import os
from pathlib import Path
import subprocess
import sys

def run(args, **kw):
    return subprocess.run(args, check=True, timeout=90, **kw)

def verify(root):
    root = Path(root).resolve()
    run(["cargo", "build", "--locked", "--offline", "--example", "wire_probe"], cwd=root)
    run(["cargo", "build", "--locked", "--offline", "--manifest-path", "ffi/Cargo.toml"], cwd=root)
    exe = root / "target/debug/examples" / ("wire_probe.exe" if os.name == "nt" else "wire_probe")
    libname = "omega_abi.dll" if os.name == "nt" else "libomega_abi.dylib" if sys.platform == "darwin" else "libomega_abi.so"
    lib = ctypes.CDLL(str(root / "ffi/target/debug" / libname))
    fn = lib.omega_abi_version
    fn.argtypes = []
    fn.restype = ctypes.c_uint32
    assert fn() == 0x10000
    golden = bytes.fromhex("4f4d4741010001000400000000000100")
    result = run([str(exe), "emit"], capture_output=True)
    assert result.stdout == golden
    assert run([str(exe), "accept"], input=golden, capture_output=True).stdout == b"OK\n"
    for bad in [golden[:-1], golden+b"\x00", golden[:4]+b"\x02"+golden[5:], golden[:12]+b"\x01\x00\x01\x00"]:
        r = subprocess.run([str(exe), "accept"], input=bad, capture_output=True, timeout=5)
        assert r.returncode != 0 and not r.stdout
    print("verified exported ABI + local wire probe:", root.name)
    return exe

if __name__ == "__main__":
    verify(Path(__file__).resolve().parents[1])
