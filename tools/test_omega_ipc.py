import os
from pathlib import Path
import unittest
import omega_ipc as ipc

class AuthenticatedPipeTests(unittest.TestCase):
    def setUp(self):
        self.key = bytes(range(32))
        self.sid = bytes(range(16))
        self.frame = ipc.pack(self.key, self.sid, 0, ipc.HELLO, 1)
        self.probe = Path(__file__).resolve().parents[1] / "target/debug/examples" / ("wire_probe.exe" if os.name == "nt" else "wire_probe")

    def reject(self, data, key=None, sid=None):
        r = ipc.launch(self.probe, data, key or self.key, sid or self.sid)
        self.assertNotEqual(r.returncode, 0)
        self.assertEqual(r.stdout, b"")

    def test_roundtrip(self):
        self.assertEqual(ipc.exchange(self.probe, [ipc.HELLO]*4), [b"OK"]*4)

    def test_tamper(self):
        self.reject(self.frame[:-1]+bytes([self.frame[-1]^1]))

    def test_wrong_key(self):
        self.reject(self.frame, key=b"x"*32)

    def test_wrong_session(self):
        self.reject(self.frame, sid=b"x"*16)

    def test_replay(self):
        self.reject(self.frame*2)

    def test_truncated(self):
        self.reject(self.frame[:-1])

    def test_direction(self):
        self.reject(ipc.pack(self.key,self.sid,0,ipc.HELLO,2))

    def test_sequence_gap(self):
        self.reject(ipc.pack(self.key,self.sid,1,ipc.HELLO,1))

    def test_unknown_operation(self):
        self.reject(ipc.pack(self.key,self.sid,0,b"not hello",1))

    def test_oversized(self):
        self.reject(b"x"*(ipc.MAX_BATCH+1))
        with self.assertRaises(ipc.ProtocolError):
            ipc.pack(self.key,self.sid,0,b"x"*(ipc.MAX_PAYLOAD+1),1)

if __name__ == "__main__":
    unittest.main()
