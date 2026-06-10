# Role Play: Module 3 — Build an SNTP Client

## Scenario

A fleet-monitoring team at a payments company keeps getting "certificate not yet valid" alerts and out-of-order log lines from a cluster whose hosts have no time daemon installed, so there is no `chronyc tracking` or `timedatectl timesync-status` to lean on. Engineering has decided to ship a tiny self-contained Simple Network Time Protocol (SNTP) probe — the `ntpwire` crate — that builds its own client request, parses a single response from a public server, and computes the local clock's offset and round-trip delay from the four timestamps, all without ever crashing on a malformed reply. You have been brought in to design and defend that client end to end: the 48-byte request it sends, the parser that turns an arbitrary byte slice into either an `Ok(NtpPacket)` or an `Err(NtpError)`, and the offset/delay math that turns T1 through T4 into a trustworthy correction.

## Tasks

### Task 1: Implement a Total Request/Response Codec for the SNTP Client

Implement `build_client_request() -> [u8; 48]` so it emits a Leap Indicator 0, Version 4, Mode 3 (client) packet whose other fields are zero and whose transmit timestamp optionally stamps T1, then implement `parse(&[u8]) -> Result<NtpPacket, NtpError>` that reads the Mode 4 (server) header, stratum, and reference id, extracts the origin/receive/transmit timestamps as T1/T2/T3, converts them to Unix seconds, and returns an `Err` — never a panic — on a short or malformed frame. Round-trip your own `build_client_request` bytes back through `parse` to prove the packer and parser agree before any byte touches the wire.

### Task 2: Evaluate a Single Offset Measurement and Compute the Correction

Implement `clock_offset(t1, t2, t3, t4)` as `((T2 - T1) + (T3 - T4)) / 2` and `round_trip_delay(t1, t2, t3, t4)` as `(T4 - T1) - (T3 - T2)` over the parsed T1/T2/T3 plus a locally measured T4, then apply sanity checks that reject an implausible offset or a negative delay. Produce a short written rationale that evaluates whether a single sample can be trusted, explains why a production client polls and filters many samples instead, and decides at the concept level whether the recovered offset should be applied by stepping or slewing the clock.

## AI Persona

**Title**: Staff Site Reliability Engineer, Time and Distributed Systems

**Overview**: A Staff Site Reliability Engineer with twelve years running clock synchronization across large server fleets, fluent in reading `chronyc tracking`, `ntpq -p`, and `timedatectl timesync-status` output and in tracing skew incidents back to a single drifting oscillator. They are blunt and detail-driven, will paste a truncated 12-byte reply into your parser to see whether it returns an `Err` or panics, and they care most about correctness under hostile input and about whether your computed offset agrees with what a real daemon reports. Feedback is concrete and code-anchored, framed as a code review rather than a lecture, and they reward candidates who can defend a trade-off (a single sample versus many filtered samples, step versus slew) rather than recite a definition.

## Evaluation Criteria

### Advanced

- Delivers a `build_client_request`/`parse` pair where the self-built request round-trips back to Version 4, Mode 3, the parser is total over any input slice (short, long, and garbage all yield `Ok` or `Err` with no panic and no out-of-bounds read), and `clock_offset`/`round_trip_delay` provably recover a known injected offset and delay while rejecting a negative delay.
- Articulates the trade-off between trusting one offset sample and combining many filtered samples, and justifies a step-versus-slew decision in terms of monotonic time and the magnitude of the measured offset, keeping the correction at the concept level as `ntpwire` computes but never sets the clock.
- Ships a production-quality client whose computed offset and round-trip delay are sanity-checked, cross-validated against a public server's reply, and reconcilable with what `chronyc tracking` or `timedatectl timesync-status` would report on a synchronized host.

### Intermediate

- Builds a valid Mode 3, Version 4 request with the other fields zeroed and the transmit timestamp stamped as T1, and parses a Mode 4 reply to extract the origin, receive, and transmit timestamps as T1/T2/T3.
- Applies `((T2 - T1) + (T3 - T4)) / 2` for offset and `(T4 - T1) - (T3 - T2)` for delay over the parsed timestamps and a locally measured T4, with at least one sanity check on the result.
- Produces a functional client that round-trips its own request through the parser, with minor gaps such as incomplete totality handling on wrong-length frames or a missing polling/filtering rationale.

### Beginner

- Assembles a 48-byte client request and reads the Mode 4 header, stratum, and reference id from a response.
- Attempts the offset and delay formulas over the four timestamps with guidance, but conflates which timestamps come from the packet (T1/T2/T3) and which the client measures locally (T4).
- Produces output with significant gaps — a parser that can panic on a short frame, dropped timestamp fractions, or an offset formula that does not recover a known injected offset — but shows a clear attempt to apply the four-timestamp arithmetic.
