# Capstone: NTP from Scratch

## Project Overview

Build `ntpwire` end to end: a small, contract-governed Rust crate that builds an
SNTP client request, sends a single polite query to a public NTP server, captures
the local receive time `T4`, parses the 48-byte reply, converts NTP timestamps to
Unix seconds, and computes the clock **offset** and round-trip **delay** of this
host. The project exercises everything from the four modules: why clocks drift and
why a daemon slews rather than steps, the stratum hierarchy, the four-timestamp
math, the NTP wire format and its 32.32 fixed-point timestamps over the 1900 epoch,
and the SNTP request/response exchange.

The spine of the course — and of this capstone — is that you do not merely *run* a
time daemon, you *parse the protocol and do the math yourself*. The clock offset is
four subtractions over four timestamps:

```text
offset = ((T2 - T1) + (T3 - T4)) / 2      delay = (T4 - T1) - (T3 - T2)
```

with `T1` = client send, `T2` = server receive, `T3` = server transmit, `T4` =
client receive. The beautiful part is *why* the offset formula works: it assumes the
two one-way trips take equal time, so the unknown path delay cancels and you recover
the true offset without ever measuring one-way latency. You will prove that property,
not just assert it.

Like every PAIML Rust artifact, `ntpwire` is built **contract-first under provable
contracts** (`pv`). The kernel contract `contracts/ntpwire-v1.yaml` specifies the
invariants *before* any code, and its falsification tests (`FALSIFY-NTP-001` through
`FALSIFY-NTP-004`) ship as `cargo test` cases. You either implement against the
contract from scratch or read the reference crate at `ntpwire/src/lib.rs` — either
way, `make check` gates the result.

## Politeness Note

Read this before you write any network code. Querying public NTP servers — the NTP
pool (`pool.ntp.org`) and `time.cloudflare.com` — is the protocol's normal, intended
use; every laptop on the planet sends exactly this query at boot. But be a courteous
client. **Send a single request and wait for a single reply. Do not poll in a loop,
run a load test, or hammer a server.** A tight query loop against a public stratum-1
or stratum-2 server is abuse and gets you rate-limited or blocked. The crate's
default examples print bytes and parse a checked-in fixture; the one live query is
opt-in behind a required `--confirm` flag and sends exactly one packet. `ntpwire`
*computes* an offset — it never sets the system clock.

## Sample Data

To keep evaluations comparable and the test suite deterministic, the crate ships a
checked-in 48-byte server reply at `ntpwire/tests/fixtures/reply.bin`, captured once
with `tcpdump` and anchored on `2024-01-01 00:00:00 UTC` so every field reads
cleanly. That instant is NTP seconds `0xe93c7f00` (3 913 056 000) and Unix seconds
1 704 067 200; the NTP-to-Unix epoch difference is exactly 2 208 988 800 seconds (the
gap from 1900-01-01 to 1970-01-01). The fixture's four timestamps are:

```text
origin/T1   = 2024-01-01T00:00:00.000Z   (0xe93c7f00.00000000)  our transmit time, echoed
receive/T2  = 2024-01-01T00:00:00.625Z   (0xe93c7f00.a0000000)  server received the request
transmit/T3 = 2024-01-01T00:00:00.750Z   (0xe93c7f00.c0000000)  server sent the reply
```

With a local receive time `T4 = 2024-01-01T00:00:00.375Z`, this client is exactly
`+0.5000 s` slow of the server and the round trip is `0.2500 s` — a known offset and
delay your code must recover.

## Deliverables

### 1. The `ntpwire` crate

A Cargo library crate at `ntpwire/` (governed by `contracts/ntpwire-v1.yaml`) with a
deliberate public API:

- `const PACKET_LEN: usize = 48` and `const NTP_UNIX_EPOCH_OFFSET: u64 =
  2_208_988_800` — the fixed packet length and the 1900-to-1970 epoch difference.
- A `mode` module with `CLIENT = 3` and `SERVER = 4` (the only modes your laptop
  ever uses) plus the symmetric/broadcast modes for completeness.
- `struct NtpPacket` holding the decoded header: `leap`, `version`, `mode`,
  `stratum`, `poll: i8`, `precision: i8`, `root_delay: u32`, `root_dispersion: u32`,
  `ref_id: [u8; 4]`, and the four 64-bit timestamps `ref_ts`, `origin_ts` (T1),
  `recv_ts` (T2), `transmit_ts` (T3).
- `enum NtpError` implementing `std::error::Error` and `Display`, with at least a
  `WrongLength { got: usize }` variant for under-length buffers.

### 2. Packet codec — 48 bytes, lossless

- `NtpPacket::to_bytes(&self) -> [u8; PACKET_LEN]` packs the header big-endian, with
  byte 0 packing leap (bits 7-6), version (5-3), and mode (2-0); the two 32-bit
  short-format fields at bytes 4-11; the reference id at 12-15; and the four 64-bit
  timestamps at 16-23, 24-31, 32-39, and 40-47.
- `NtpPacket::parse(buf: &[u8]) -> Result<NtpPacket, NtpError>` is **total**: it
  returns `Ok` or `Err` for *any* input slice — short, long, or garbage — and never
  panics or reads out of bounds. Fewer than 48 bytes is an `Err`; 48 or more always
  parses.
- The round-trip `NtpPacket::parse(&p.to_bytes()) == p` holds for every valid packet.

### 3. Timestamp conversion — 32.32 fixed point over the 1900 epoch

- `ntp_to_unix(ts: u64) -> f64` splits the 64-bit timestamp into 32 bits of seconds
  since 1900 plus a 32-bit fraction (scaled by 2^32), then subtracts
  `NTP_UNIX_EPOCH_OFFSET` to land on Unix seconds.
- `unix_to_ntp(unix_secs: f64) -> u64` is the inverse (era 0), saturating to 0 for
  inputs before the 1900 epoch.
- The conversion round-trips (`ntp_to_unix(unix_to_ntp(t))` recovers `t`) and honors
  the epoch: `ntp_to_unix(NTP_UNIX_EPOCH_OFFSET << 32)` is `0.0` (the Unix epoch is
  exactly 2 208 988 800 NTP seconds). The 2036 era rollover — when the 32-bit second
  count wraps — is documented and demonstrated by a unit test, not silently ignored.

### 4. Request builder and clock math

- `build_client_request() -> NtpPacket` produces a version-4, mode-3 (client) packet
  with all timestamps zero (the server fills them in). The bytes it emits parse back
  via `parse` to version 4 and `mode::CLIENT`, and are exactly 48 bytes — byte 0 is
  `0x23`.
- `clock_offset(t1, t2, t3, t4) -> f64` implements `((t2 - t1) + (t3 - t4)) / 2` and
  `round_trip_delay(t1, t2, t3, t4) -> f64` implements `(t4 - t1) - (t3 - t2)`, both
  over `f64` seconds.

### 5. The live query, end to end

A runnable example (`ntpwire/examples/query_live.rs`) that, behind a required
`--confirm` flag, sends **exactly one** request to a public server over UDP port 123,
records `T1` before send and `T4` after receipt, parses the reply for `T2`/`T3`, and
prints the computed offset and delay:

```bash
cargo run --manifest-path ntpwire/Cargo.toml --example query_live -- \
  --server time.cloudflare.com --confirm
# sent 48-byte request to time.cloudflare.com:123 (T1 stamped)
# recv 48-byte reply: Mode=Server stratum=3 refid=...
# clock_offset     = +0.000412 s
# round_trip_delay =  0.012318 s
```

Set a socket read timeout so a dropped reply fails cleanly instead of hanging, and
bind to an ephemeral local port. Then **compare your computed offset to what the
system daemon reports** — they should agree to within a few milliseconds:

```bash
chronyc tracking 2>/dev/null | grep -E 'System time|Last offset' \
  || timedatectl timesync-status 2>/dev/null | grep -E 'Offset|Delay'
```

### 6. Contract falsification tests

The crate's `cargo test` suite encodes the contract's proof obligations. Each test
maps to a `FALSIFY-NTP-*` rule in `contracts/ntpwire-v1.yaml`:

- **`FALSIFY-NTP-001` — packet round-trip:** a randomized `NtpPacket` survives
  `to_bytes` then `parse` unchanged, and byte 0 packs leap/version/mode correctly.
- **`FALSIFY-NTP-002` — timestamp round-trip + epoch correctness:** the offset is
  2 208 988 800, the NTP epoch maps to Unix 0, and conversion round-trips to
  sub-millisecond precision.
- **`FALSIFY-NTP-003` — clock math:** for `T1..T4` constructed from a *known* injected
  offset and one-way delay, `clock_offset` recovers the offset and `round_trip_delay`
  recovers twice the one-way delay (and is non-negative).
- **`FALSIFY-NTP-004` — request + response:** `build_client_request` parses back as
  v4/mode-3, and a parsed server reply yields a finite offset and delay.
- **`parse` totality:** feeding the parser empty, truncated, and random buffers always
  yields `Ok` or `Err`, never a panic.

### 7. A passing quality gate

The full repository gate must pass:

```bash
cargo fmt    --manifest-path ntpwire/Cargo.toml -- --check
cargo clippy --manifest-path ntpwire/Cargo.toml --all-targets -- -D warnings
cargo test   --manifest-path ntpwire/Cargo.toml
make lint-contracts   # pv validate over contracts/*-v*.yaml
make check            # markdown + contracts + rust + structure
```

## Evaluation Criteria

### Distinction

- A working SNTP client: `build_client_request` emits a valid v4/mode-3 request, the
  live query sends exactly one packet to a public server, and the computed offset
  agrees with `chronyc tracking` (or `timedatectl timesync-status`) to within a few
  milliseconds.
- The packet codec round-trips field-for-field and `parse` passes a totality test —
  any input slice is `Ok` or `Err`, **never a panic and never an out-of-bounds read**.
- Timestamp conversion is lossless with proven epoch correctness (the Unix epoch lands
  on exactly 2 208 988 800 NTP seconds), and the 2036 era rollover is documented with
  a unit test rather than ignored.
- `clock_offset` and `round_trip_delay` recover a *known* injected offset and delay
  exactly, and the delay is non-negative for consistent inputs — demonstrated by
  `FALSIFY-NTP-003`.
- The contract validates (`pv validate contracts/ntpwire-v1.yaml`), all
  `FALSIFY-NTP-*` tests pass, and the build is clippy-clean under `-D warnings`.
- No `unwrap` or `expect` on any path that handles untrusted bytes or network input;
  errors are propagated through `NtpError`.

### Proficient

- The crate builds and parses packets correctly — the header fields, the LI/VN/Mode
  subfields, and the four timestamps — and converts NTP to and from Unix time.
- Offset and delay are computed from a real (live or fixture) reply with the correct
  formulas.
- The contract's round-trip and clock-math tests pass and `cargo clippy` passes with
  default lints, but the `parse` totality fuzzing, the 2036-rollover test, or the
  daemon comparison is incomplete.

### Developing

- The crate builds a request and parses a response, but timestamp conversion drops the
  fraction or mishandles the 2 208 988 800-second 1900 offset.
- The offset or delay formula is off (sign error, wrong pairing of timestamps), or
  `parse` can panic on a wrong-length or malformed input.
- Tests cover only the happy path; clippy warnings are present.

## Resources

Authoritative specifications and standard library documentation you will use
throughout:

- **RFC 5905 — Network Time Protocol Version 4:** the 48-byte header format and the
  LI/VN/Mode byte (§7.3), the 64-bit timestamp format and the 1900 epoch (§6), and the
  on-wire protocol with the offset/delay equations (§8): <https://www.rfc-editor.org/rfc/rfc5905>
- **RFC 4330 — Simple Network Time Protocol (SNTP) Version 4:** the SNTP client subset
  this capstone implements — a single request/response, mode 3 to mode 4, the same
  48-byte packet and arithmetic without the full NTPv4 peer state: <https://www.rfc-editor.org/rfc/rfc4330>
- **`std::net::UdpSocket`** — bind, `send_to`, `recv_from`, and `set_read_timeout` for
  the single live query: <https://doc.rust-lang.org/std/net/struct.UdpSocket.html>
- **`std::time::SystemTime`** and `UNIX_EPOCH` — stamping `T1` and `T4` on the local
  clock: <https://doc.rust-lang.org/std/time/struct.SystemTime.html>
- **`u64::to_be_bytes` / `from_be_bytes`** — the big-endian field encoding the codec
  relies on: <https://doc.rust-lang.org/std/primitive.u64.html#method.to_be_bytes>
- **The Rust Book** for ownership, `Result`, and error handling: <https://doc.rust-lang.org/book/>

Operational tools for the comparison step:

- **chrony / `chronyc(1)`** — `chronyc tracking` (offset, frequency drift in ppm, root
  delay/dispersion) and `chronyc sources -v` (per-source stratum and offset): <https://chrony-project.org/documentation.html>
- **`timedatectl(1)`** (systemd) — `timedatectl` and `timedatectl timesync-status` for
  the systemd-timesyncd sync state, stratum, offset, and delay: <https://www.freedesktop.org/software/systemd/man/timedatectl.html>
- **`tcpdump(1)`** — capture one NTP exchange with the `udp port 123` filter (`-c 2`,
  `-v`, `-X`) to generate your own `reply.bin` fixture: <https://www.tcpdump.org/manpages/tcpdump.1.html>

The reference implementation and contract live in the course repository:

- **`ntpwire` reference crate and `ntpwire-v1.yaml` contract:** <https://github.com/paiml/ntp-from-scratch>

## Share Your Work

Add this capstone to your LinkedIn profile as a portfolio project:

1. On your LinkedIn profile, choose **Add profile section** then **Projects**.
2. **Title:** *NTP from Scratch — built `ntpwire`, an SNTP client codec in Rust*.
3. **Description:** Summarize the deliverables — the 48-byte packet codec, NTP-to-Unix
   timestamp conversion over the 1900 epoch, `build_client_request`, and the
   `clock_offset` / `round_trip_delay` math — and note that you sent a single polite
   query to a public NTP server and your computed offset matched `chronyc tracking` to
   within milliseconds, with `parse` provably total and the clock formula proven to
   recover a known offset under a `pv` contract.
4. **Link:** the URL to your public GitHub repository for the project.
