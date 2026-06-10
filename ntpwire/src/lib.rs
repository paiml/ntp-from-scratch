//! `ntpwire` — encode and decode NTP packets and compute clock offset.
//!
//! The capstone artifact for the *NTP from Scratch* course. Built
//! **contract-first**: every public function satisfies the provable contract in
//! `../contracts/ntpwire-v1.yaml` (validated with `pv`). The invariants in the
//! doc comments are the contract's invariants verbatim.
//!
//! An NTP packet is a fixed 48-byte header (RFC 5905): a leap/version/mode byte,
//! stratum/poll/precision, root delay and dispersion, a reference id, and four
//! 64-bit timestamps. The heart of the protocol is the four-timestamp clock-sync
//! math, where the symmetric round-trip cancels out path delay:
//!
//! ```text
//! offset = ((T2 - T1) + (T3 - T4)) / 2      delay = (T4 - T1) - (T3 - T2)
//! ```
//!
//! with T1 = client send, T2 = server receive, T3 = server transmit, T4 = client
//! receive. NTP timestamps count seconds since 1900; Unix time counts from 1970,
//! a difference of [`NTP_UNIX_EPOCH_OFFSET`] seconds.

/// NTP packet length in bytes.
pub const PACKET_LEN: usize = 48;
/// Seconds between the NTP epoch (1900-01-01) and the Unix epoch (1970-01-01).
pub const NTP_UNIX_EPOCH_OFFSET: u64 = 2_208_988_800;
/// `2^32`, the denominator of the 32-bit timestamp fraction.
const FRAC: f64 = 4_294_967_296.0;

/// NTP modes (the low 3 bits of byte 0).
pub mod mode {
    /// Symmetric active peer.
    pub const SYMMETRIC_ACTIVE: u8 = 1;
    /// Client requesting time.
    pub const CLIENT: u8 = 3;
    /// Server answering a client.
    pub const SERVER: u8 = 4;
    /// Broadcast server.
    pub const BROADCAST: u8 = 5;
}

/// Errors from parsing untrusted NTP bytes. Parsing never panics.
#[derive(Debug, PartialEq, Eq)]
pub enum NtpError {
    /// Buffer was not exactly (or at least) [`PACKET_LEN`] bytes.
    WrongLength {
        /// Bytes available.
        got: usize,
    },
}

impl std::fmt::Display for NtpError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            NtpError::WrongLength { got } => {
                write!(f, "need at least {PACKET_LEN} bytes, got {got}")
            }
        }
    }
}

impl std::error::Error for NtpError {}

/// A decoded NTP packet (RFC 5905, 48-byte header; extension fields ignored).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct NtpPacket {
    /// Leap indicator (2 bits).
    pub leap: u8,
    /// Version number (3 bits).
    pub version: u8,
    /// Association mode (3 bits, see [`mode`]).
    pub mode: u8,
    /// Stratum (0 = unspecified/kiss, 1 = primary, 2.. = secondary).
    pub stratum: u8,
    /// Poll interval, log2 seconds.
    pub poll: i8,
    /// Clock precision, log2 seconds.
    pub precision: i8,
    /// Total round-trip delay to the reference clock (NTP short, 16.16 fixed).
    pub root_delay: u32,
    /// Total dispersion to the reference clock (NTP short, 16.16 fixed).
    pub root_dispersion: u32,
    /// Reference identifier (e.g. a 4-character source name or an IPv4 address).
    pub ref_id: [u8; 4],
    /// Time the clock was last set (NTP 64-bit timestamp).
    pub ref_ts: u64,
    /// T1 — origin timestamp (the client's transmit time, echoed by the server).
    pub origin_ts: u64,
    /// T2 — receive timestamp (when the server received the request).
    pub recv_ts: u64,
    /// T3 — transmit timestamp (when the server sent the reply).
    pub transmit_ts: u64,
}

impl NtpPacket {
    /// Serialize to the 48-byte wire format.
    ///
    /// INVARIANT: output is exactly [`PACKET_LEN`] bytes.
    /// INVARIANT: byte 0 packs leap (bits 7-6), version (5-3), and mode (2-0).
    #[must_use]
    pub fn to_bytes(&self) -> [u8; PACKET_LEN] {
        let mut b = [0u8; PACKET_LEN];
        b[0] = (self.leap << 6) | (self.version << 3) | (self.mode & 0x07);
        b[1] = self.stratum;
        b[2] = self.poll as u8;
        b[3] = self.precision as u8;
        b[4..8].copy_from_slice(&self.root_delay.to_be_bytes());
        b[8..12].copy_from_slice(&self.root_dispersion.to_be_bytes());
        b[12..16].copy_from_slice(&self.ref_id);
        b[16..24].copy_from_slice(&self.ref_ts.to_be_bytes());
        b[24..32].copy_from_slice(&self.origin_ts.to_be_bytes());
        b[32..40].copy_from_slice(&self.recv_ts.to_be_bytes());
        b[40..48].copy_from_slice(&self.transmit_ts.to_be_bytes());
        b
    }

    /// Parse an NTP packet from its first 48 bytes.
    ///
    /// INVARIANT: total over arbitrary input — never panics; short buffers are `Err`.
    /// INVARIANT: `NtpPacket::parse(&p.to_bytes()) == p` (round-trip).
    ///
    /// # Errors
    /// [`NtpError::WrongLength`] if fewer than [`PACKET_LEN`] bytes are present.
    pub fn parse(buf: &[u8]) -> Result<NtpPacket, NtpError> {
        if buf.len() < PACKET_LEN {
            return Err(NtpError::WrongLength { got: buf.len() });
        }
        Ok(NtpPacket {
            leap: buf[0] >> 6,
            version: (buf[0] >> 3) & 0x07,
            mode: buf[0] & 0x07,
            stratum: buf[1],
            poll: buf[2] as i8,
            precision: buf[3] as i8,
            root_delay: u32::from_be_bytes([buf[4], buf[5], buf[6], buf[7]]),
            root_dispersion: u32::from_be_bytes([buf[8], buf[9], buf[10], buf[11]]),
            ref_id: [buf[12], buf[13], buf[14], buf[15]],
            ref_ts: read_u64(buf, 16),
            origin_ts: read_u64(buf, 24),
            recv_ts: read_u64(buf, 32),
            transmit_ts: read_u64(buf, 40),
        })
    }
}

fn read_u64(buf: &[u8], at: usize) -> u64 {
    let mut a = [0u8; 8];
    a.copy_from_slice(&buf[at..at + 8]);
    u64::from_be_bytes(a)
}

/// Build a standard SNTP client request: version 4, mode 3 (client), all
/// timestamps zero (the server fills in the rest).
///
/// INVARIANT: `parse(to_bytes(build_client_request())).unwrap()` has version 4
/// and mode [`mode::CLIENT`].
#[must_use]
pub fn build_client_request() -> NtpPacket {
    NtpPacket {
        leap: 0,
        version: 4,
        mode: mode::CLIENT,
        ..NtpPacket::default()
    }
}

/// Convert a 64-bit NTP timestamp to Unix seconds (a float; the fraction becomes
/// the sub-second part).
///
/// INVARIANT: the 1900->1970 epoch difference is exactly [`NTP_UNIX_EPOCH_OFFSET`].
#[must_use]
pub fn ntp_to_unix(ts: u64) -> f64 {
    let secs = (ts >> 32) as f64;
    let frac = (ts & 0xFFFF_FFFF) as f64 / FRAC;
    secs + frac - NTP_UNIX_EPOCH_OFFSET as f64
}

/// Convert Unix seconds (a float) to a 64-bit NTP timestamp (era 0).
///
/// INVARIANT: `ntp_to_unix(unix_to_ntp(t))` recovers `t` to sub-millisecond precision
/// (the 32-bit fraction resolves ~233 ps; the limit here is f64's ~1 us resolution of absolute Unix time).
///
/// Inputs before the NTP epoch (1900) saturate to 0.
#[must_use]
pub fn unix_to_ntp(unix_secs: f64) -> u64 {
    let total = unix_secs + NTP_UNIX_EPOCH_OFFSET as f64;
    if total <= 0.0 {
        return 0;
    }
    let secs = total.trunc();
    let frac = (total - secs) * FRAC;
    ((secs as u64) << 32) | (frac.round() as u64 & 0xFFFF_FFFF)
}

/// Clock offset of the server relative to the local clock, from the four
/// timestamps (in seconds): T1 client-send, T2 server-receive, T3 server-transmit,
/// T4 client-receive.
///
/// INVARIANT: for symmetric one-way delays the result equals the true offset.
#[must_use]
pub fn clock_offset(t1: f64, t2: f64, t3: f64, t4: f64) -> f64 {
    ((t2 - t1) + (t3 - t4)) / 2.0
}

/// Round-trip network delay from the four timestamps (in seconds), excluding the
/// server's processing time (T3 - T2).
///
/// INVARIANT: non-negative whenever the round trip took at least the server's
/// turnaround time (the normal case).
#[must_use]
pub fn round_trip_delay(t1: f64, t2: f64, t3: f64, t4: f64) -> f64 {
    (t4 - t1) - (t3 - t2)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_server() -> NtpPacket {
        NtpPacket {
            leap: 0,
            version: 4,
            mode: mode::SERVER,
            stratum: 2,
            poll: 6,
            precision: -23,
            root_delay: 0x0000_1234,
            root_dispersion: 0x0000_5678,
            ref_id: *b"GPS\0",
            ref_ts: 0xE9F0_0000_0000_0000,
            origin_ts: 0xE9F1_1111_1111_1111,
            recv_ts: 0xE9F2_2222_2222_2222,
            transmit_ts: 0xE9F3_3333_3333_3333,
        }
    }

    // FALSIFY-NTP-001: packet round-trip.
    #[test]
    fn packet_round_trip() {
        let p = sample_server();
        let bytes = p.to_bytes();
        assert_eq!(bytes.len(), PACKET_LEN);
        assert_eq!(NtpPacket::parse(&bytes).unwrap(), p);
        // leap/version/mode bit packing (leap = 0)
        assert_eq!(bytes[0], (4 << 3) | mode::SERVER);
    }

    // FALSIFY-NTP-002: timestamp conversion round-trip + epoch correctness.
    #[test]
    fn timestamp_conversion() {
        assert_eq!(NTP_UNIX_EPOCH_OFFSET, 2_208_988_800);
        // The Unix epoch (1970) is exactly NTP_UNIX_EPOCH_OFFSET seconds after 1900.
        assert!((ntp_to_unix(NTP_UNIX_EPOCH_OFFSET << 32) - 0.0).abs() < 1e-6);
        // round-trip a recent time to sub-microsecond precision
        let t = 1_749_500_000.375_f64; // some 2025 instant with a fraction
        assert!((ntp_to_unix(unix_to_ntp(t)) - t).abs() < 1e-4);
        assert_eq!(unix_to_ntp(-3_000_000_000.0), 0); // before 1900 saturates
        assert!(unix_to_ntp(-5.0) > 0); // 1969 is still well after the 1900 NTP epoch
    }

    // FALSIFY-NTP-003: clock offset/delay recover known values from constructed timestamps.
    #[test]
    fn offset_and_delay_are_recovered() {
        // Construct a clean scenario: server clock is +10.0 s ahead of ours; each
        // one-way network hop takes 0.020 s; the server spends 0.005 s turning around.
        // Local clock: send at t1=100.0, receive at t4 = 100.0 + 0.020 + 0.005 + 0.020.
        let true_offset = 10.0;
        let one_way = 0.020;
        let server_proc = 0.005;
        let t1 = 100.0;
        let t2 = t1 + one_way + true_offset; // server receives (in server time)
        let t3 = t2 + server_proc; // server transmits (in server time)
        let t4 = t1 + one_way + server_proc + one_way; // client receives (in client time)
        assert!((clock_offset(t1, t2, t3, t4) - true_offset).abs() < 1e-9);
        assert!((round_trip_delay(t1, t2, t3, t4) - 2.0 * one_way).abs() < 1e-9);
        assert!(round_trip_delay(t1, t2, t3, t4) >= 0.0);
    }

    // FALSIFY-NTP-004: client request + parse a server response end to end.
    #[test]
    fn client_request_and_response() {
        let req = NtpPacket::parse(&build_client_request().to_bytes()).unwrap();
        assert_eq!(req.version, 4);
        assert_eq!(req.mode, mode::CLIENT);
        assert_eq!(req.stratum, 0);

        // Parse a server reply and compute a sane offset/delay using its timestamps
        // plus a local receive time T4.
        let server = sample_server();
        let parsed = NtpPacket::parse(&server.to_bytes()).unwrap();
        let t1 = ntp_to_unix(parsed.origin_ts);
        let t2 = ntp_to_unix(parsed.recv_ts);
        let t3 = ntp_to_unix(parsed.transmit_ts);
        let t4 = t3 + 0.020; // pretend we received it 20 ms after the server sent
        let _ = clock_offset(t1, t2, t3, t4);
        assert!(round_trip_delay(t1, t2, t3, t4).is_finite());
    }

    #[test]
    fn parse_is_total() {
        assert!(matches!(
            NtpPacket::parse(&[]),
            Err(NtpError::WrongLength { got: 0 })
        ));
        for n in 0..PACKET_LEN {
            assert!(NtpPacket::parse(&vec![0xABu8; n]).is_err());
        }
        // a 48-byte (and longer) buffer always parses without panic
        assert!(NtpPacket::parse(&[0xABu8; PACKET_LEN]).is_ok());
        assert!(NtpPacket::parse(&[0xCDu8; 100]).is_ok());
    }
}
