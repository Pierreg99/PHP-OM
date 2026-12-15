//! Experimental OMEGA wire format v1. No transport or authentication.
pub const MAX_PAYLOAD: usize = 65_536;
pub const HEADER: usize = 12;
#[derive(Debug, PartialEq, Eq)]
pub enum FrameError { Magic, Version, Opcode, Length }
#[derive(Debug, PartialEq, Eq)]
pub struct Frame<'a> { pub opcode: u16, pub payload: &'a [u8] }

pub fn encode(opcode: u16, payload: &[u8]) -> Result<Vec<u8>, FrameError> {
    if opcode == 0 { return Err(FrameError::Opcode); }
    if payload.len() > MAX_PAYLOAD { return Err(FrameError::Length); }
    let mut out = Vec::with_capacity(HEADER + payload.len());
    out.extend_from_slice(b"OMGA");
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&opcode.to_le_bytes());
    out.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    out.extend_from_slice(payload);
    Ok(out)
}

pub fn decode(bytes: &[u8]) -> Result<Frame<'_>, FrameError> {
    if bytes.len() < HEADER { return Err(FrameError::Length); }
    if &bytes[..4] != b"OMGA" { return Err(FrameError::Magic); }
    if u16::from_le_bytes([bytes[4], bytes[5]]) != 1 { return Err(FrameError::Version); }
    let opcode = u16::from_le_bytes([bytes[6], bytes[7]]);
    if opcode == 0 { return Err(FrameError::Opcode); }
    let len = u32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]) as usize;
    if len > MAX_PAYLOAD || bytes.len() != HEADER + len { return Err(FrameError::Length); }
    Ok(Frame { opcode, payload: &bytes[HEADER..] })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn golden() {
        let wire = b"OMGA\x01\x00\x02\x00\x03\x00\x00\x00abc";
        assert_eq!(encode(2, b"abc").unwrap(), wire);
        assert_eq!(decode(wire), Ok(Frame { opcode: 2, payload: b"abc" }));
    }
    #[test] fn bad_headers() {
        let mut wire = encode(2, b"abc").unwrap();
        wire[4] = 2;
        assert_eq!(decode(&wire), Err(FrameError::Version));
        wire[0] = 0;
        assert_eq!(decode(&wire), Err(FrameError::Magic));
        assert_eq!(encode(0, b""), Err(FrameError::Opcode));
    }
    #[test] fn bounds() {
        let mut wire = encode(2, b"abc").unwrap();
        assert_eq!(decode(&wire[..11]), Err(FrameError::Length));
        wire.push(0);
        assert_eq!(decode(&wire), Err(FrameError::Length));
        assert_eq!(encode(2, &vec![0; MAX_PAYLOAD + 1]), Err(FrameError::Length));
    }
}
