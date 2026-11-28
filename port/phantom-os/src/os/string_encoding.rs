// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/os/string_encoding.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! String encodings used by OS integration (shell quoting and URI percent encoding).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeError {
    DecodeError,
}

/// Decode a buffer encoded the same way `bash`'s `printf %q` encodes a string.
/// If an error is returned garbage may have been written to the writer.
pub fn printf_q_decode(writer: &mut Vec<u8>, buf: &[u8]) -> Result<(), DecodeError> {
    let data: &[u8] = if buf.starts_with(b"$'") {
        if buf.len() < 3 || !buf.ends_with(b"'") {
            return Err(DecodeError::DecodeError);
        }
        &buf[2..buf.len() - 1]
    } else if buf.starts_with(b"'") {
        if buf.len() < 2 || !buf.ends_with(b"'") {
            return Err(DecodeError::DecodeError);
        }
        &buf[1..buf.len() - 1]
    } else {
        buf
    };

    let mut src = 0;
    while src < data.len() {
        match data[src] {
            b'\\' => {
                if src + 1 >= data.len() {
                    return Err(DecodeError::DecodeError);
                }
                let c = match data[src + 1] {
                    b' ' | b'\\' | b'"' | b'\'' | b'$' => data[src + 1],
                    b'e' => 0x1b, // std.ascii.control_code.esc
                    b'n' => b'\n',
                    b'r' => b'\r',
                    b't' => b'\t',
                    b'v' => 0x0b, // std.ascii.control_code.vt
                    _ => return Err(DecodeError::DecodeError),
                };
                writer.push(c);
                src += 2;
            }
            c => {
                writer.push(c);
                src += 1;
            }
        }
    }
    Ok(())
}

/// Decode data that was URI percent encoded. If an error is returned garbage
/// may have been written to the writer.
pub fn url_percent_decode(writer: &mut Vec<u8>, buf: &[u8]) -> Result<(), DecodeError> {
    let mut src = 0;
    while src < buf.len() {
        match buf[src] {
            b'%' => {
                if src + 2 >= buf.len() {
                    return Err(DecodeError::DecodeError);
                }
                let hi = match buf[src + 1] {
                    b'0'..=b'9' => buf[src + 1] - b'0',
                    b'a'..=b'f' => buf[src + 1] - b'a' + 10,
                    b'A'..=b'F' => buf[src + 1] - b'A' + 10,
                    _ => return Err(DecodeError::DecodeError),
                };
                let lo = match buf[src + 2] {
                    b'0'..=b'9' => buf[src + 2] - b'0',
                    b'a'..=b'f' => buf[src + 2] - b'a' + 10,
                    b'A'..=b'F' => buf[src + 2] - b'A' + 10,
                    _ => return Err(DecodeError::DecodeError),
                };
                writer.push((hi << 4) | lo);
                src += 3;
            }
            c => {
                writer.push(c);
                src += 1;
            }
        }
    }
    Ok(())
}

/// Is the given character valid in URI percent encoding?
fn is_valid_char(c: u8) -> bool {
    match c {
        b' ' | b';' | b'=' => false,
        _ => c.is_ascii_graphic() || c.is_ascii_whitespace() && c == b'\t',
    }
}

/// Write data to the writer after URI percent encoding.
pub fn url_percent_encode(writer: &mut Vec<u8>, data: &[u8]) {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    for &c in data {
        if is_valid_char(c) && c != b'%' {
            writer.push(c);
        } else {
            writer.push(b'%');
            writer.push(HEX[(c >> 4) as usize]);
            writer.push(HEX[(c & 0xf) as usize]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "printf_q 1"
    #[test]
    fn printf_q_1() {
        let mut w = Vec::new();
        let s = b"bobr\\ kurwa";
        printf_q_decode(&mut w, s).unwrap();
        assert_eq!(w.as_slice(), b"bobr kurwa");
    }

    // upstream test: "printf_q 2"
    #[test]
    fn printf_q_2() {
        let mut w = Vec::new();
        let s = b"bobr\\nkurwa";
        printf_q_decode(&mut w, s).unwrap();
        assert_eq!(w.as_slice(), b"bobr\nkurwa");
    }

    // upstream test: "printf_q 3"
    #[test]
    fn printf_q_3() {
        let mut w = Vec::new();
        let s = b"bobr\\dkurwa";
        assert_eq!(printf_q_decode(&mut w, s), Err(DecodeError::DecodeError));
    }

    // upstream test: "printf_q 4"
    #[test]
    fn printf_q_4() {
        let mut w = Vec::new();
        let s = b"bobr kurwa\\";
        assert_eq!(printf_q_decode(&mut w, s), Err(DecodeError::DecodeError));
    }

    // upstream test: "printf_q 5"
    #[test]
    fn printf_q_5() {
        let mut w = Vec::new();
        let s = b"$'bobr kurwa'";
        printf_q_decode(&mut w, s).unwrap();
        assert_eq!(w.as_slice(), b"bobr kurwa");
    }

    // upstream test: "printf_q 6"
    #[test]
    fn printf_q_6() {
        let mut w = Vec::new();
        let s = b"'bobr kurwa'";
        printf_q_decode(&mut w, s).unwrap();
        assert_eq!(w.as_slice(), b"bobr kurwa");
    }

    // upstream test: "printf_q 7"
    #[test]
    fn printf_q_7() {
        let mut w = Vec::new();
        let s = b"$'bobr kurwa";
        assert_eq!(printf_q_decode(&mut w, s), Err(DecodeError::DecodeError));
    }

    // upstream test: "printf_q 8"
    #[test]
    fn printf_q_8() {
        let mut w = Vec::new();
        let s = b"$'";
        assert_eq!(printf_q_decode(&mut w, s), Err(DecodeError::DecodeError));
    }

    // upstream test: "printf_q 9"
    #[test]
    fn printf_q_9() {
        let mut w = Vec::new();
        let s = b"'bobr kurwa";
        assert_eq!(printf_q_decode(&mut w, s), Err(DecodeError::DecodeError));
    }

    // upstream test: "printf_q 10"
    #[test]
    fn printf_q_10() {
        let mut w = Vec::new();
        let s = b"'";
        assert_eq!(printf_q_decode(&mut w, s), Err(DecodeError::DecodeError));
    }

    // upstream test: "singles percent"
    #[test]
    fn singles_percent() {
        for c in 0..255u8 {
            let mut w = Vec::new();
            let buf = format!("%{:02x}", c);
            url_percent_decode(&mut w, buf.as_bytes()).unwrap();
            assert_eq!(w.len(), 1);
            assert_eq!(w[0], c);

            let mut w = Vec::new();
            let buf = format!("%{:02X}", c);
            url_percent_decode(&mut w, buf.as_bytes()).unwrap();
            assert_eq!(w.len(), 1);
            assert_eq!(w[0], c);
        }
    }

    // upstream test: "percent 1"
    #[test]
    fn percent_1() {
        let mut w = Vec::new();
        url_percent_decode(&mut w, b"bobr%20kurwa").unwrap();
        assert_eq!(w.as_slice(), b"bobr kurwa");
    }

    // upstream test: "percent 2"
    #[test]
    fn percent_2() {
        let mut w = Vec::new();
        assert_eq!(
            url_percent_decode(&mut w, b"bobr%2kurwa"),
            Err(DecodeError::DecodeError)
        );
    }

    // upstream test: "percent 3"
    #[test]
    fn percent_3() {
        let mut w = Vec::new();
        assert_eq!(
            url_percent_decode(&mut w, b"bobr%kurwa"),
            Err(DecodeError::DecodeError)
        );
    }

    // upstream test: "percent 4"
    #[test]
    fn percent_4() {
        let mut w = Vec::new();
        assert_eq!(
            url_percent_decode(&mut w, b"bobr%%kurwa"),
            Err(DecodeError::DecodeError)
        );
    }

    // upstream test: "percent 5"
    #[test]
    fn percent_5() {
        let mut w = Vec::new();
        url_percent_decode(&mut w, b"bobr%20kurwa%20").unwrap();
        assert_eq!(w.as_slice(), b"bobr kurwa ");
    }

    // upstream test: "percent 6"
    #[test]
    fn percent_6() {
        let mut w = Vec::new();
        assert_eq!(
            url_percent_decode(&mut w, b"bobr%20kurwa%2"),
            Err(DecodeError::DecodeError)
        );
    }

    // upstream test: "percent 7"
    #[test]
    fn percent_7() {
        let mut w = Vec::new();
        assert_eq!(
            url_percent_decode(&mut w, b"bobr%20kurwa%"),
            Err(DecodeError::DecodeError)
        );
    }
}
