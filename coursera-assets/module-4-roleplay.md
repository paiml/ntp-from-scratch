# Role Play: Module 4 — Capstone Project

## Scenario

A payments platform has been logging intermittent "certificate not yet valid" rejections and out-of-order writes across two of its fleet hosts, and the on-call engineer suspects one box's clock has drifted out of agreement with the rest. Rather than restart a daemon and hope, the team wants the suspect host's true clock offset measured from first principles, so they have asked you to finish `ntpwire` — the contract-governed Rust crate that builds a client request, queries a public Network Time Protocol (NTP) server, captures the local receive time, and computes the offset and round-trip delay from the four timestamps — and to prove the arithmetic recovers a known offset before anyone trusts its numbers.

## Tasks

### Task 1: Implement and Query With `build_client_request`

Complete `ntpwire` so `build_client_request()` produces the 48-byte version-4, mode-3 (client) packet, send those bytes over User Datagram Protocol (UDP) port 123 to a public server such as `time.cloudflare.com` or the `pool.ntp.org` pool with a single polite request, and record T1 before the send and T4 the instant the reply arrives so the four-timestamp computation has both client-side values.

### Task 2: Compute and Validate the Offset Against `chronyc`

Parse the server's mode-4 reply to extract the origin, receive, and transmit timestamps (T1, T2, T3), convert them from the 32.32 fixed-point 1900-epoch form to seconds across the 2208988800-second offset, apply `clock_offset` and `round_trip_delay` over T1 through T4, and reconcile your computed offset and delay against what `chronyc tracking` (or `timedatectl timesync-status`) reports for the same host.

## AI Persona

**Title**: Staff Site Reliability Engineer

**Overview**: A staff site reliability engineer with over a decade of running large Linux fleets, who has chased more than one production outage down to a single host whose clock had quietly drifted parts per million per day until a TLS validity window or a distributed write ordering broke. They read packet captures and `chronyc` output fluently, expect time-sync claims to be backed by measured numbers rather than restarted daemons, and review work the way they review a postmortem: blunt, specific, and unmoved by code that computes a plausible-looking offset it cannot prove correct.

## Evaluation Criteria

### Advanced

- Synthesizes the full pipeline end to end — `build_client_request` emits a valid 48-byte version-4 mode-3 packet, the single live query to a public server captures T1 and T4 around the exchange, and the parsed T2/T3 feed `clock_offset` and `round_trip_delay` whose result agrees with `chronyc tracking` within the path's jitter, with the gap explained as the half-asymmetry term `(a - b)/2`.
- Demonstrates the offset formula is correct rather than merely plausible by recovering a known injected offset and delay through the provable contract's falsification test, and articulates the trade-off that a single sample is exposed to path asymmetry whereas real clients average many.
- Produces production-quality output: `parse` is total over short, long, and garbage frames (returning `Err`, never panicking or reading out of bounds), the NTP-to-Unix conversion round-trips losslessly across the 32.32 fixed point and the 2208988800-second offset, and the single query is rate-respecting rather than a poll loop.

### Intermediate

- Correctly assembles the version-4, mode-3 client request and parses a real mode-4 reply, extracting the origin, receive, and transmit timestamps and converting them to seconds with the 1900-epoch offset applied.
- Applies `clock_offset` as `((T2 - T1) + (T3 - T4)) / 2` and `round_trip_delay` as `(T4 - T1) - (T3 - T2)` over the four timestamps and recognizes that T4 is measured locally and is never carried on the wire.
- Produces a functional computed offset and delay from a live exchange and compares them against `chronyc` or `timedatectl`, with minor gaps such as an unproven formula or an incomplete totality check on malformed input.

### Beginner

- Demonstrates basic command of the four timestamps and the build-query-compute flow, naming which values the client supplies (T1, T4) and which come from the server's reply (T2, T3).
- Attempts to build a client request and parse a response with guidance, applying the offset or delay formula to sample timestamps even if the live query, the fixed-point conversion, or the comparison to `chronyc` is not yet complete.
- Output has significant gaps — for example timestamp conversion that drops the fraction or mishandles the 1900 offset, or a `parse` that can panic on a wrong-length frame — but shows a coherent attempt at the capstone pipeline.
