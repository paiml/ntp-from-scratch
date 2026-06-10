# NTP from Scratch

[![CI](https://github.com/paiml/ntp-from-scratch/actions/workflows/ci.yml/badge.svg)](https://github.com/paiml/ntp-from-scratch/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-1.75%2B-orange?logo=rust&logoColor=white)](https://www.rust-lang.org/)

<p align="center">
  <img src="assets/hero.svg" alt="NTP from Scratch: keeping networked clocks in sync, byte by byte" width="100%"/>
</p>

**How the internet's clocks stay in sync — from why a crystal drifts, to the four timestamps that measure the gap, to the 48 bytes on the wire — then parse a real NTP response in Rust and compute your own clock offset.**

Every machine on a network believes it knows what time it is, and every one of them is slightly wrong. Quartz oscillators drift a few parts per million, so two computers that agreed at boot disagree by lunch — until a TLS handshake is rejected as "not yet valid," two services' logs refuse to interleave, or a Kerberos ticket is declined for clock skew. NTP quietly keeps the clocks of the entire internet within milliseconds of each other, and most developers have never seen how. This course removes the mystery and ends on a real artifact: `ntpwire`, a contract-governed Rust crate that builds a request, parses a response from a public server, and computes the offset and round-trip delay.

## Table of Contents

- [What You'll Learn](#what-youll-learn)
- [Course Outline](#course-outline)
- [Hands-On: ntpwire](#hands-on-ntpwire)
- [Repository Layout](#repository-layout)
- [Capstone](#capstone)
- [Instructor](#instructor)
- [License](#license)

## What You'll Learn

Four weeks that climb from "why clocks drift" to a working SNTP client. The concepts are language-agnostic; the capstone is Rust. By the end you can:

- Explain **why clocks drift** — oscillator frequency error, temperature, and aging, measured in **parts per million** — and **why synchronization matters** for ordered logs, valid TLS certificate windows, Kerberos ticket skew, and event ordering in distributed systems.
- Distinguish **stepping** a clock (a discontinuous jump to the right time) from **slewing** it (adjusting the clock's *rate* so it converges smoothly), and explain why a server slews in steady state so time never runs backward.
- Describe the **stratum hierarchy** — **stratum 0** reference clocks (GPS, atomic), **stratum 1** servers attached to them, and the tree that adds one hop at a time — plus **client/server** vs. **symmetric-peer** modes and how the **NTP pool** spreads load across volunteer servers.
- Derive the **four-timestamp** math from **T1** (client send), **T2** (server receive), **T3** (server transmit), and **T4** (client receive): the clock **offset** `((T2 - T1) + (T3 - T4)) / 2` and round-trip **delay** `(T4 - T1) - (T3 - T2)` — and *why* the offset formula cancels symmetric path delay.
- Read and write the **48-byte NTP packet**: the **LI/VN/Mode** byte, **stratum**, **poll**, **precision**, **root delay** and **root dispersion**, the **reference id**, and the four **64-bit timestamps**.
- Convert the **NTP 64-bit timestamp** to and from Unix time — 32 bits of seconds since **1 January 1900** plus a 32-bit fraction (**32.32 fixed point**) — using the **2208988800-second** 1900→1970 offset, and explain the **2036 era rollover**.
- **Build an SNTP client** that sends a single polite request to `pool.ntp.org` or `time.cloudflare.com`, parses the response, and computes the local clock's actual offset and round-trip delay — then sanity-checks it against `chronyc tracking`.

## Course Outline

A four-week arc, twelve lessons plus the capstone. Each lesson ships a short concept video, key-terms and reflection readings, and a runnable lab; each week closes with a role-play practice assignment. Full detail in [`outline.md`](outline.md); runnable commands in [`labs.md`](labs.md).

| Module | Lesson | Focus |
|---|---|---|
| **1. Keeping Time on a Network** | 1.1 Why Clocks Drift | Oscillator drift in ppm; why sync matters (logs, TLS, distributed ordering, Kerberos); step vs. slew |
| | 1.2 The Stratum Hierarchy | Stratum 0 reference clocks, stratum 1 servers, the stratum tree; client/server vs. symmetric-peer; the NTP pool |
| | 1.3 The Four Timestamps | T1–T4; deriving offset and delay; why the formula cancels symmetric path delay |
| **2. The Wire Format** | 2.1 The NTP Packet | The 48-byte header: LI/VN/Mode byte, stratum, poll, precision, root delay/dispersion, reference id |
| | 2.2 The NTP Timestamp Format | The 64-bit timestamp: 32-bit seconds since 1900 plus a 32-bit fraction (32.32 fixed point); the 2036 rollover |
| | 2.3 The Timestamps in the Packet | The reference, origin, receive, and transmit timestamps and where each lives in the header |
| **3. Build an SNTP Client** | 3.1 Building a Request | Mode 3, version 4, an empty packet with a stamped transmit timestamp; `build_client_request` |
| | 3.2 Parsing the Response | Reading the header big-endian; extracting T2/T3; total `parse` that never panics |
| | 3.3 Computing Offset and Delay | Measuring T1/T4 locally, computing `clock_offset` and `round_trip_delay` from T1–T4 |
| **4. Capstone Project** | 4.1 Capstone: Build ntpwire | Build, query a real server, compute; the crate under provable contracts |

## Hands-On: ntpwire

The course's spine is the opposite of most NTP material: instead of pointing a daemon at a pool and reading `chronyc`, you *parse* the 48-byte response and *compute the offset yourself*. The artifact is [`ntpwire/`](ntpwire/) — a small, dependency-free, contract-governed crate that turns the protocol into code you can read byte by byte.

Its public API maps one-to-one onto the four-timestamp math:

```rust
pub const PACKET_LEN: usize = 48;
pub const NTP_UNIX_EPOCH_OFFSET: u64 = 2_208_988_800; // seconds between 1900 and 1970

pub mod mode {
    pub const CLIENT: u8 = 3;
    pub const SERVER: u8 = 4;
}

pub struct NtpPacket { /* LI/VN/Mode, stratum, poll, precision, root delay/dispersion, ref id, 4 timestamps */ }

impl NtpPacket {
    pub fn to_bytes(&self) -> [u8; PACKET_LEN];
    pub fn parse(buf: &[u8]) -> Result<NtpPacket, NtpError>;
}

pub fn build_client_request() -> NtpPacket;            // version 4, mode 3 (client)
pub fn ntp_to_unix(ts: u64) -> f64;                    // 32.32 fixed point, 1900 epoch
pub fn unix_to_ntp(unix_secs: f64) -> u64;
pub fn clock_offset(t1: f64, t2: f64, t3: f64, t4: f64) -> f64;       // ((T2-T1)+(T3-T4))/2
pub fn round_trip_delay(t1: f64, t2: f64, t3: f64, t4: f64) -> f64;   // (T4-T1)-(T3-T2)
```

The four-timestamp computation is the whole point. T1 is when the client sends, T2 when the server receives, T3 when the server transmits, and T4 when the client receives the reply:

```rust
// The clock's offset from the server, and the round trip it took to measure it.
let offset = ((t2 - t1) + (t3 - t4)) / 2.0;   // clock_offset(t1, t2, t3, t4)
let delay  = (t4 - t1) - (t3 - t2);           // round_trip_delay(t1, t2, t3, t4)
```

The offset formula averages the two one-way trips (`T2 - T1` outbound, `T3 - T4` return). If the path is symmetric, the equal-and-opposite latencies cancel, so the client recovers the true offset **without ever knowing the one-way network latency** — one of the prettiest ideas in systems, and a result the contract *proves*.

`ntpwire` is built **contract-first under provable contracts** (`pv`). The kernel contract [`contracts/ntpwire-v1.yaml`](contracts/ntpwire-v1.yaml) (with its [binding](contracts/ntpwire-binding.yaml)) specifies the invariants *before* any code, and the crate turns the contract's falsification tests into `cargo test` cases. The governing properties:

- **Packet round-trip** — `NtpPacket::parse(p.to_bytes()) == p` for every valid packet, with byte 0 correctly packing the leap / version / mode subfields.
- **Timestamp round-trip + epoch correctness** — `ntp_to_unix(unix_to_ntp(t))` recovers `t`; the 1900→1970 offset is exactly `2208988800` seconds; the NTP epoch maps to Unix time 0.
- **Clock-offset / delay correctness** — for T1–T4 built from a known injected offset and path delay, `clock_offset` recovers the offset and `round_trip_delay` recovers a non-negative delay.
- **`build_client_request` validity** — the produced bytes parse back to version 4, mode 3 (client), in exactly 48 bytes.
- **`parse` totality** — `parse` returns `Ok` or `Err` for *any* input slice (short, long, or garbage), never a panic and never an out-of-bounds read.

Build and exercise the crate with the repo's targets:

```bash
make rust          # fmt-check + clippy -D warnings + cargo test on ntpwire
make lint-contracts # pv validate of contracts/ntpwire-v1.yaml
make check         # full gate: lint + contracts + compliance + rust + structure
```

**Politeness note:** querying a public NTP server (the pool, `time.cloudflare.com`) is the protocol's normal, intended use, but be a courteous client — send a *single* request, never poll in a loop, and never run your own public server or a load test. The deterministic tests parse bytes you build or capture; the one live query is a single SNTP request, exactly what every laptop sends at boot.

## Repository Layout

```text
ntp-from-scratch/
├── README.md            # this file
├── outline.md           # the four-week, twelve-lesson course outline
├── labs.md              # runnable labs (timedatectl, chronyc, tcpdump, xxd, ntpwire)
├── capstone.md          # the capstone brief — build, test, and query with ntpwire
├── ntpwire/             # the contract-governed Rust crate (the capstone artifact)
│   ├── Cargo.toml
│   └── src/lib.rs       # NtpPacket codec, NTP↔Unix conversion, offset/delay, build_client_request
├── contracts/           # provable contracts (pv)
│   ├── ntpwire-v1.yaml      # kernel contract: invariants written before the code
│   └── ntpwire-binding.yaml # maps each contract equation to its Rust function
├── coursera-assets/     # key-terms, reflections, role-plays, course-page, banners (SVG/MD)
├── slides/              # title-slide SVG animations (one per lesson)
├── assets/hero.svg      # the hero image at the top of this README
├── Makefile             # lint, lint-contracts, rust, validate, check
├── .github/workflows/ci.yml  # CI gate: markdown lint, structure, fmt/clippy/test, pv/pmat
└── LICENSE              # MIT
```

Per the project's check-in policy, **SVG, Markdown, and Lua source are committed; rendered PNG and MP4 media are not** — they regenerate from source.

## Capstone

**Implement and test `ntpwire`** — an SNTP client that builds a request, parses a real response from a public NTP server, and computes the clock offset and round-trip delay. You ship the 48-byte packet codec, NTP↔Unix timestamp conversion with the 2208988800-second 1900 offset, `build_client_request`, a total `parse`, and the `clock_offset` / `round_trip_delay` math — all under the provable contract — then send a single polite query to `pool.ntp.org` or `time.cloudflare.com` and verify your computed offset against `chronyc tracking`.

Full deliverables, the evaluation rubric, and the LinkedIn sharing prompt are in [`capstone.md`](capstone.md).

## Instructor

- **[Noah Gift](https://github.com/noahgift)** — Founder, Pragmatic AI Labs · Duke University faculty

## License

Course content © Pragmatic AI Labs. Code examples — including the `ntpwire` crate — are released under the [MIT License](LICENSE).
