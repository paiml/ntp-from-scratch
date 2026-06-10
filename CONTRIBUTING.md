# Contributing

This repository contains **NTP from Scratch**, a single PAIML course on how networked clocks stay in sync, with a contract-governed Rust capstone crate (`ntpwire`).

Contributions that fix errors, sharpen explanations, tighten the contract, or improve the labs are welcome. Please read this guide first so your change passes the same gate that CI runs.

## Repository Structure

- `outline.md` — Week-by-week module and lesson map (4 weeks).
- `labs.md` — Runnable lab recipes (`timedatectl`, `chronyc`, `tcpdump`, byte decoding, then the crate).
- `capstone.md` — The capstone brief: build and test `ntpwire`. Must contain `## Deliverables`, `## Evaluation Criteria`, and `## Share Your Work`.
- `coursera-assets/` — Per-lesson key terms, reflections, role-plays, the course page, and banner SVGs (Markdown + SVG).
- `slides/` — Title-slide SVG animation frames (one `*-title.svg` per lesson, plus frames).
- `ntpwire/` — The Rust capstone crate (48-byte packet codec, NTP↔Unix conversion, `clock_offset`, `round_trip_delay`).
- `contracts/` — Provable contracts: `ntpwire-v1.yaml` (invariants and pre/postconditions) and `ntpwire-binding.yaml` (maps the contract to implemented functions).
- `assets/` — The `hero.svg` and shared visual assets.
- `Makefile`, `.github/workflows/ci.yml`, `.githooks/` — Build, gate, and the pre-commit hook.

## What Makes a Good Artifact

- **Concept-accurate and RFC-grounded.** Time math and wire-format claims must match RFC 5905 (NTPv4) and RFC 4330 (SNTPv4). The offset is `((T2 - T1) + (T3 - T4)) / 2` and the round-trip delay is `(T4 - T1) - (T3 - T2)`; the 1900→1970 offset is exactly `2208988800` seconds; the timestamp is 64-bit 32.32 fixed point. Do not paraphrase these loosely.
- **General systems, not ML.** This course teaches drift, step vs slew, the stratum hierarchy, the four timestamps, the wire format, and an SNTP client. Keep examples language-agnostic at the concept level; the capstone is the only Rust-specific piece.
- **Polite networking.** The crate parses bytes you build or capture. The single live query in the capstone sends **one** request to a public server (the NTP pool or `time.cloudflare.com`) on UDP port 123. Never add a polling loop, a load test, or your own public server. Tests parse a checked-in captured response and require no network.
- **Contract-first.** Public behavior in `ntpwire` is specified in `contracts/ntpwire-v1.yaml` before it is implemented, and every contract invariant has a falsification test in `cargo test` (packet round-trip, timestamp round-trip with epoch correctness, known-offset/delay recovery, and `parse` totality over wrong-length and garbage input).
- **markdownlint-friendly Markdown.** Single H1, blank lines around headings, lists, and fenced blocks, a language on every fence, no literal tabs, and a trailing newline. `make lint` rejects tabs.

## Check-In Policy

Commit **source only**. Rendered media is regenerated, never committed.

- **Commit:** `.svg`, `.md`, and `.lua` (the slide and banner sources, the lessons, and `course.lua`).
- **Do not commit:** rendered previews and exports — `.png`, `.jpg`, `.gif`, `.webp`, `.mp4`, `.mov`, `.webm`, `.pdf`. These are already in `.gitignore`.

The SVG is the source of record; a PNG is a build product. If a reviewer needs to see a frame, regenerate it locally (see below) rather than checking it in.

## Development Workflow

### Run all checks before committing

```bash
make check
```

This is the full gate, identical to CI. It runs:

- `make lint` — Markdown lint (rejects literal tabs).
- `make lint-contracts` — `pv validate` on every `contracts/*-v*.yaml` (skipped if `pv` is not installed).
- `make comply` — `pmat` quality gate (skipped if `pmat` is not installed).
- `make rust` — `cargo fmt --check`, `cargo clippy -- -D warnings`, and `cargo test` on `ntpwire`.
- `make validate` — Structural checks: `outline.md` and `capstone.md` exist, `capstone.md` has its three required sections, `coursera-assets/` and `slides/` are populated, and `README.md` names the course.

### Pre-commit hook

Point git at the bundled hook so `make check` runs automatically before each commit:

```bash
git config core.hooksPath .githooks
```

The hook is `.githooks/pre-commit`, which runs `set -e; make check`. A failing gate aborts the commit.

### Regenerate rendered previews

Rendered PNGs are not committed, so generate them on demand from the SVG sources with `rmedia`:

```bash
rmedia svg2png slides/1.1-title.svg
rmedia svg2png coursera-assets/1.1-key-terms-banner.svg
```

Generated `.png` files are ignored by git, so they will not show up in `git status` or sneak into a commit.

### Available targets

```bash
make help            # Show all targets
make lint            # Markdown lint (no tabs)
make lint-contracts  # pv validate the provable contracts
make comply          # pmat quality gate
make rust            # fmt-check + clippy + test the ntpwire crate
make validate        # Structural checks (outline, capstone, assets, README)
make check           # Full gate: lint + lint-contracts + comply + rust + validate
make clean           # Remove build and tooling artifacts
```

## Submitting a Change

1. Create a feature branch: `git checkout -b fix/short-description`.
2. Make your change. If it touches `ntpwire` behavior, update `contracts/ntpwire-v1.yaml` (and `ntpwire-binding.yaml`) first, then the implementation and its falsification test.
3. Run `make check` until the full gate passes.
4. Push the branch and open a pull request against `main`. CI runs the same gate; it must pass before merge.

## References

- RFC 5905 — Network Time Protocol Version 4: <https://www.rfc-editor.org/rfc/rfc5905>
- RFC 4330 — Simple Network Time Protocol (SNTP) Version 4: <https://www.rfc-editor.org/rfc/rfc4330>
- `timedatectl(1)` — read clock and synchronization state.
- `chronyc(1)` — inspect peers and measured offset (`chronyc tracking`, `chronyc sources`).
- The Rust Book: <https://doc.rust-lang.org/book/>

## License

This repository is released under the [MIT License](LICENSE). By contributing, you agree that your contributions are licensed under the same terms.
