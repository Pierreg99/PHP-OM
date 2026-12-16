"""OMEGA authenticated local pipe SDK v1, trusted launcher/child only."""
import hashlib
import hmac
import os
from pathlib import Path
import secrets
import struct
import subprocess
import sys

HEADER = struct.Struct("<4sB16sIH")
MAX_PAYLOAD = 256
MAX_FRAMES = 4
TAG = 32
MAX_BATCH = MAX_FRAMES * (HEADER.size + MAX_PAYLOAD + TAG)
HELLO = bytes.fromhex("4f4d4741010001000400000000000100")

class ProtocolError(ValueError):
    pass

def pack(key, session, seq, payload, direction):
    if len(key) != 32 or len(session) != 16 or direction not in (1, 2):
        raise ProtocolError("invalid session")
    if not 0 <= seq < MAX_FRAMES or len(payload) > MAX_PAYLOAD:
        raise ProtocolError("limit")
    body = HEADER.pack(b"OMAU", direction, session, seq, len(payload)) + payload
    return body + hmac.digest(key, body, "sha256")

def unpack_batch(data, key, session, direction):
    if not data or len(data) > MAX_BATCH:
        raise ProtocolError("batch limit")
    out, pos = [], 0
    while pos < len(data):
        if len(out) >= MAX_FRAMES or len(data)-pos < HEADER.size+TAG:
            raise ProtocolError("truncation or limit")
        magic, kind, sid, seq, length = HEADER.unpack_from(data, pos)
        end = pos+HEADER.size+length
        if magic != b"OMAU" or kind != direction or sid != session or seq != len(out) or length > MAX_PAYLOAD or end+TAG > len(data):
            raise ProtocolError("header or replay")
        if not hmac.compare_digest(hmac.digest(key, data[pos:end], "sha256"), data[end:end+TAG]):
            raise ProtocolError("authentication")
        out.append(data[pos+HEADER.size:end])
        pos = end+TAG
    return out

def worker(probe):
    key = bytes.fromhex(os.environ.pop("OMEGA_SESSION_KEY", ""))
    session = bytes.fromhex(os.environ.pop("OMEGA_SESSION_ID", ""))
    if len(key) != 32 or len(session) != 16:
        raise ProtocolError("missing session")
    data = sys.stdin.buffer.read(MAX_BATCH+1)
    messages = unpack_batch(data, key, session, 1)
    # Validate entire batch before performing the read-only, allowlisted probe.
    if any(m != HELLO for m in messages):
        raise ProtocolError("unsupported operation")
    out = []
    for i, msg in enumerate(messages):
        r = subprocess.run([str(probe), "accept"], input=msg, capture_output=True, timeout=3, check=True)
        if r.stdout != b"OK\n":
            raise ProtocolError("native probe rejected")
        out.append(pack(key, session, i, b"OK", 2))
    sys.stdout.buffer.write(b"".join(out))

def launch(probe, data, key, session, worker_path=None):
    env = dict(os.environ, OMEGA_SESSION_KEY=key.hex(), OMEGA_SESSION_ID=session.hex())
    script = Path(worker_path or __file__).resolve()
    probe = Path(probe).resolve(strict=True)
    return subprocess.run([sys.executable, "-I", str(script), "--worker", str(probe)],
                          input=data, capture_output=True, env=env, timeout=20)

def exchange(probe, messages, worker_path=None):
    if not 1 <= len(messages) <= MAX_FRAMES:
        raise ProtocolError("batch limit")
    key, session = secrets.token_bytes(32), secrets.token_bytes(16)
    data = b"".join(pack(key, session, i, m, 1) for i,m in enumerate(messages))
    result = launch(probe, data, key, session, worker_path)
    if result.returncode:
        raise ProtocolError("worker failed")
    replies = unpack_batch(result.stdout, key, session, 2)
    if replies != [b"OK"] * len(messages):
        raise ProtocolError("response mismatch")
    return replies

if __name__ == "__main__":
    try:
        if len(sys.argv) != 3 or sys.argv[1] != "--worker":
            raise ProtocolError("worker mode required")
        worker(Path(sys.argv[2]).resolve(strict=True))
    except (ValueError, OSError, subprocess.SubprocessError):
        print("OMEGA IPC rejected", file=sys.stderr)
        sys.exit(2)
