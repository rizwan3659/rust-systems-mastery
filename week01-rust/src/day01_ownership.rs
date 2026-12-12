//! Day 1 — Task 1: Borrow a Diameter message without taking ownership.
//!
//! Diameter header (RFC 6733, section 3), first 4 bytes:
//!
//! ```text
//!  byte 0      bytes 1..4
//! +---------+---------------------------+
//! | Version |  Message Length (24-bit)  |
//! +---------+---------------------------+
//! ```
//!
//! Message Length is big-endian and counts the WHOLE message, header included.
//!
//! YOUR JOB: replace each `todo!()` with your implementation.
//! Do not change the function signatures.

/// Returns the Diameter version byte (byte 0), or `None` if `msg` is empty.
pub fn version(msg: &[u8]) -> Option<u8> {
    todo!("Day 1 Task 1: implement version()")
}

/// Returns the 24-bit big-endian Message Length from bytes 1, 2 and 3,
/// or `None` if `msg` has fewer than 4 bytes.
pub fn message_length(msg: &[u8]) -> Option<u32> {
    todo!("Day 1 Task 1: implement message_length()")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fake 20-byte Diameter header: version 1, length 20 (0x000014).
    fn sample_header() -> Vec<u8> {
        vec![
            0x01, 0x00, 0x00, 0x14, // version, message length
            0x80, 0x00, 0x01, 0x01, // flags, command code (257 = CER)
            0x00, 0x00, 0x00, 0x00, // application id
            0x00, 0x00, 0x00, 0x01, // hop-by-hop id
            0x00, 0x00, 0x00, 0x02, // end-to-end id
        ]
    }

    #[test]
    fn version_of_sample_header() {
        let msg = sample_header();
        assert_eq!(version(&msg), Some(1));
    }

    #[test]
    fn version_of_empty_message_is_none() {
        assert_eq!(version(&[]), None);
    }

    #[test]
    fn length_of_sample_header() {
        let msg = sample_header();
        assert_eq!(message_length(&msg), Some(20));
    }

    #[test]
    fn length_uses_all_three_bytes() {
        // 0x01_02_03 = 66_051
        let msg = [0x01, 0x01, 0x02, 0x03];
        assert_eq!(message_length(&msg), Some(66_051));
    }

    #[test]
    fn length_of_short_message_is_none() {
        assert_eq!(message_length(&[0x01, 0x00, 0x00]), None);
        assert_eq!(message_length(&[]), None);
    }

    // TODO (you): write `msg_is_still_usable_after_borrowing` here.
    // See the task description for what it must prove.
}
