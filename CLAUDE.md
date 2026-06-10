# ntp-from-scratch

NTP from Scratch — a single PAIML course on networked timekeeping (clock drift, the stratum hierarchy, the four-timestamp offset/delay math, the 48-byte wire format) whose capstone is the contract-governed Rust crate `ntpwire`. Styled after `paiml/rust-de-specialization`.

## Structure

- `outline.md` — 4-week / 5-module course outline (weeks map to modules)
- `labs.md` — runnable inspection and build labs (`timedatectl`, `chronyc`, `tcpdump`, `xxd`, then `ntpwire`)
- `capstone.md` — the `ntpwire` capstone brief (`## Deliverables`, `## Evaluation Criteria`, `## Share Your Work`)
- `coursera-assets/` — key-terms, reflections, role-plays, course-page, banners (SVG/MD)
- `slides/` — per-lesson title-slide and frame SVG animations
- `ntpwire/` — the Rust crate (48-byte packet codec, NTP↔Unix conversion, clock math, SNTP client request)
- `contracts/` — `ntpwire-v1.yaml` (provable contract) + `ntpwire-binding.yaml` (contract → function map)
- `assets/hero.svg` — course hero image
- `Makefile`, `.github/workflows/ci.yml`, `LICENSE` (MIT)

## Theme

Time synchronization as a **general systems** topic — not ML. Why a quartz oscillator drifts (parts per million) and why sync matters for ordered logs, TLS validity windows, Kerberos skew, and distributed-system event ordering; **step** (jump) vs. **slew** (rate adjustment); the **stratum** tree (stratum 0 reference clocks → stratum 1 → ...); the four-timestamp offset/delay math; and the 48-byte NTP packet on the wire. The capstone parses bytes you build or capture and sends a single polite SNTP query to a public server.

## Commands

```bash
make lint            # Markdown lint: reject literal tabs (lint-md)
make lint-contracts  # pv validate contracts/*-v*.yaml (skips if pv absent)
make comply          # pmat quality-gate (complexity, dead-code, satd, security, duplicates, provability)
make rust            # fmt --check + clippy -D warnings + cargo test for ntpwire
make validate        # Structural checks: outline, capstone 3 sections, assets, slides, README
make check           # Full gate: lint + lint-contracts + comply + rust + validate
make score           # pmat unified score
make clean           # Remove build/tooling artifacts
```

## Code Search

**MANDATORY: Use `pmat query` for ALL code search. NEVER use grep, rg, Glob, or Grep.**

```bash
pmat query "parse" --include-source --limit 5
pmat query "clock_offset" --literal --limit 10
pmat query "ntp_to_unix" --faults --exclude-tests
```

## Contracts

`ntpwire` is built **contract-first**: `contracts/ntpwire-v1.yaml` specifies the invariants before any code, `contracts/ntpwire-binding.yaml` maps each equation to its function, and `make lint-contracts` (`pv validate`) gates them.

```bash
pv validate contracts/ntpwire-v1.yaml
pv lint contracts/ntpwire-v1.yaml
pv scaffold contracts/ntpwire-v1.yaml   # Generate trait stubs
```

Functions governed by `pv` (see `ntpwire/src/lib.rs`):

- `NtpPacket::to_bytes(&self) -> [u8; 48]` / `NtpPacket::parse(&[u8]) -> Result<NtpPacket, NtpError>` — the 48-byte codec. Round-trips losslessly: `parse(p.to_bytes()) == p`. Byte 0 packs leap (bits 7-6), version (5-3), mode (2-0). All fields are big-endian at fixed offsets. `parse` is **total**: fewer than `PACKET_LEN` (48) bytes returns `Err(WrongLength)`, never a panic or out-of-bounds read.
- `ntp_to_unix(u64) -> f64` / `unix_to_ntp(f64) -> u64` — the 64-bit **32.32 fixed-point** NTP timestamp (32 bits of seconds since the **1900 epoch** plus a 32-bit fraction). The 1900→1970 offset is exactly `NTP_UNIX_EPOCH_OFFSET = 2_208_988_800` seconds, so the NTP epoch maps to Unix time 0 and conversion round-trips to sub-millisecond precision.
- `clock_offset(t1, t2, t3, t4) -> f64` — `((T2 - T1) + (T3 - T4)) / 2`. Symmetric path delay cancels, so it recovers the true offset.
- `round_trip_delay(t1, t2, t3, t4) -> f64` — `(T4 - T1) - (T3 - T2)`, non-negative for consistent timestamps.
- `build_client_request() -> NtpPacket` — a well-formed 48-byte request that parses back as **version 4, mode 3 (client)** with the server timestamps left zero.

The four timestamps: **T1** client send (origin), **T2** server receive, **T3** server transmit, **T4** client receive.

## Politeness

Querying public NTP servers (the pool, `time.cloudflare.com`) over UDP port 123 is the protocol's normal, intended use. Be a courteous client: send a **single** request, never poll in a tight loop or load-test. `ntpwire` parses bytes you build or capture; the live demo transmits exactly one small packet — the same query every laptop sends at boot. References: RFC 5905 (NTPv4), RFC 4330 (SNTP), `timedatectl`, `chronyc tracking`, `ntpq -p`.

## Check-in policy

Commit **source**: SVG, Markdown, Lua, and the `ntpwire` Rust crate. **Never** commit rendered media (PNG/JPG/GIF/WebP/MP4/MOV/PDF) — it is regenerated from source and is ignored by `.gitignore`.

## Quality Gates

- No literal tabs in Markdown (`make lint`); markdownlint-friendly (single H1, blank lines around headings/lists/fences, a language on every fence, trailing newline)
- All contracts valid (`pv validate`, via `make lint-contracts`)
- Zero clippy warnings (`-D warnings`) and `cargo fmt --check` clean for `ntpwire` (`make rust`)
- `ntpwire` falsification tests pass (`cargo test`): packet round-trip, timestamp/epoch round-trip, known-offset/delay recovery, and `parse` totality over arbitrary and wrong-length bytes
- `pmat quality-gate` passes for complexity, dead-code, satd, security, duplicates, and provability (`make comply`)
- Structure intact: `outline.md`, `capstone.md` with its three required sections, `coursera-assets/`, `slides/`, and the README course title (`make validate`)
- The full gate is `make check`
