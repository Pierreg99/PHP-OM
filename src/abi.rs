//! Experimental scalar C calling convention and wire negotiation.
//! No exported dynamic-library symbol or native packaging yet.
pub const ABI_MAJOR: u16 = 1;
pub const ABI_MINOR: u16 = 0;
pub const ABI_VERSION: u32 = ((ABI_MAJOR as u32) << 16) | ABI_MINOR as u32;
pub extern "C" fn omega_abi_version() -> u32 { ABI_VERSION }
pub fn compatible(peer: u32) -> bool {
    (peer >> 16) == ABI_MAJOR as u32 && (peer & 0xffff) <= ABI_MINOR as u32
}
pub const HELLO_OPCODE: u16 = 1;
pub fn hello() -> Vec<u8> {
    crate::wire::encode(HELLO_OPCODE, &ABI_VERSION.to_le_bytes()).expect("fixed valid hello")
}
pub fn accept_hello(bytes: &[u8]) -> bool {
    let Ok(frame) = crate::wire::decode(bytes) else { return false; };
    if frame.opcode != HELLO_OPCODE { return false; }
    let Ok(raw) = <[u8; 4]>::try_from(frame.payload) else { return false; };
    compatible(u32::from_le_bytes(raw))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn scalar_call() {
        let call: extern "C" fn() -> u32 = omega_abi_version;
        assert_eq!(call(), 0x0001_0000);
        assert!(!compatible(0x0002_0000));
        assert!(!compatible(0x0001_0001));
    }
    #[test] fn shared_fixture() {
        let fixture = b"OMGA\x01\x00\x01\x00\x04\x00\x00\x00\x00\x00\x01\x00";
        assert_eq!(hello(), fixture);
        assert!(accept_hello(fixture));
        assert!(!accept_hello(&fixture[..15]));
        assert!(!accept_hello(&crate::wire::encode(2, &ABI_VERSION.to_le_bytes()).unwrap()));
    }
}
