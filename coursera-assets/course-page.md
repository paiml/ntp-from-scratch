# NTP from Scratch

> **Computer Networking · Time Synchronization · Intermediate**
> Instructor: Noah Gift · In partnership with Pragmatic AI Labs

Learn how networked clocks stay in sync, from why a crystal drifts to the bytes on the wire, and then parse a real NTP response in Rust and compute your own clock offset against a public server. Every machine on a network believes it knows the time, and every one of them is slightly wrong. NTP is the arithmetic that makes them agree anyway. This course removes the mystery.

---

## Course description

Every quartz oscillator runs slightly fast or slow, so two hosts that agreed at boot disagree by lunch. That drift is invisible until it breaks something: a TLS certificate rejected as "not yet valid," logs that refuse to interleave, a Kerberos ticket declined for clock skew, a distributed database that cannot order two writes. NTP quietly keeps the internet's clocks within milliseconds of each other, and most developers have never seen how.

This course teaches time synchronization from the wire up. You will distinguish stepping a clock from slewing it, map the stratum tree from stratum-0 reference clocks down through the NTP pool, and derive the four-timestamp math that turns T1, T2, T3, and T4 into a clock offset and a round-trip delay. You will then decode the 48-byte NTP packet byte by byte, the LI/VN/Mode byte, stratum, poll, precision, root delay and dispersion, reference id, and the four 64-bit 32.32 fixed-point timestamps over the 1900 epoch. The capstone builds `ntpwire`, a contract-governed Rust SNTP client that constructs a request, parses a real response, converts timestamps, and computes the offset, then checks it against `chronyc`. You parse the protocol and do the math yourself, instead of just running the daemon.

---

## Estimated workload

4 weeks of study, 4-6 hours/week

## Recommended background

Comfort in a Linux/macOS shell and Rust at the level of structs, enums, `Result`, `match`, slices, and `u32`/`u64`/`f64` arithmetic. A rough idea of UDP and UTC.

## Skill tags

- Network Time Protocol (NTP)
- Time synchronization
- SNTP client
- Clock offset and round-trip delay
- The stratum hierarchy
- Binary wire-format parsing
- Fixed-point timestamps
- Rust systems programming

---

## What you will learn

- **Why clocks drift and how NTP corrects them.** Oscillator frequency error in parts per million, why sync matters for logs, TLS validity, Kerberos, and distributed ordering, and the difference between stepping and slewing a clock so time never runs backward.
- **The stratum hierarchy and the four timestamps.** Stratum 0 reference clocks, stratum 1 servers, the stratum tree, client/server and symmetric peer modes, and how the offset `((T2 - T1) + (T3 - T4)) / 2` and delay `(T4 - T1) - (T3 - T2)` cancel symmetric path delay.
- **The wire format and a working SNTP client.** Decode the 48-byte packet and the 32.32 fixed-point timestamp over the 1900 epoch, then build `ntpwire`: a `build_client_request`, a total `parse`, NTP-to-Unix conversion, and the clock math, all under a provable contract.

---

## Modules

| # | Module | What you build |
|---|--------|----------------|
| 1 | **Keeping Time on a Network** | Read your host's sync state with `timedatectl` and the drift it corrects with `chronyc tracking`; reason about clock drift, why sync matters, and step versus slew. |
| 2 | **The Wire Format** | Decode the 48-byte packet by hand: the first byte (leap indicator, version, mode), stratum/poll/precision, root delay and dispersion, reference id, and the 64-bit 32.32 timestamps over the 1900 epoch, the 2208988800-second offset, and the 2036 rollover. |
| 3 | **Build an SNTP Client** | Assemble a mode-3, version-4 request, parse a response while reading the header and extracting T1/T2/T3, convert to seconds, then apply the offset and delay formulas with sanity checks. |
| 4 | **Capstone Project** | Build, query, and compute with `ntpwire`: construct a client request, send one polite query, capture T4 on receipt, and compute the offset and delay under provable contracts. |

---

## FAQs

**Is this just "install chrony and read the output"?**
No. Most NTP material is operational. Here the spine is the opposite: you parse the 48-byte response and compute the offset yourself from the four timestamps, so time sync becomes arithmetic you can reproduce byte by byte. You do read `chronyc tracking` and `timedatectl` to confirm your computed offset matches the daemon's.

**Do I need deep timekeeping or protocol-internals experience?**
No. You should have used a synchronized clock and know roughly what UTC is, but the course supplies the rest. The on-the-wire request is a single fixed 48-byte packet and the core clock math is four subtractions.

**Will I be hammering public NTP servers?**
No. Querying public servers like the NTP pool or `time.cloudflare.com` is the protocol's intended use, and the labs send exactly one polite request, the same query every laptop sends at boot. The `ntpwire` crate computes an offset from bytes you build or capture; it never sets the system clock and never polls in a loop.

---

## Image guidance

- **Logo image (square, 800x800 to 1200x1200):** A clean monochrome stratum tree rendered as a small node-and-edge diagram, a single stratum-0 reference clock fanning down to stratum 1, 2, and 3, set on the brand blue (#2563EB). Alternatively, a stylized four-timestamp timeline (T1, T2, T3, T4 between a client line and a server line) reduced to an iconic mark in Inter type.
- **Marketing image (1200x600, 2:1):** A split composition: on the left, a hex dump of a 48-byte NTP packet with the LI/VN/Mode first byte and a 32.32 timestamp subtly highlighted; on the right, the offset and delay formulas in a crisp monospace overlaid on the client/server timeline. Brand blue accents on a dark systems-console background, conveying "parse the bytes, do the math."
