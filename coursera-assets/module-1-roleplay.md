# Role Play: Module 1 — Keeping Time on a Network

## Scenario

A payments platform has started rejecting a fraction of inbound requests with "certificate not yet valid" errors, and an on-call engineer notices that log lines from two services in the same cluster refuse to interleave in order. A clock-skew alert fired earlier in the day, and a colleague "fixed" one host by stepping its clock straight to the correct time during peak traffic — after which several duration timers and lease calculations briefly went haywire. The team needs someone who can read each host's true sync state, quantify how fast its oscillator is drifting, place every box in the stratum tree it follows, and decide how the clock should be corrected without time ever running backward again.

## Tasks

### Task 1: Diagnose the drift and synchronization state of two skewed hosts

Using `timedatectl` and `chronyc tracking` (or `ntpq` on an ntpd host), analyze each host's reported `System clock synchronized`, `NTP service`, current offset, and `Frequency` line, then convert the frequency error from parts per million (ppm) into seconds per day to quantify how far each clock would drift uncorrected. Produce a short written diagnosis that distinguishes which symptom (rejected Transport Layer Security (TLS) certificate, out-of-order logs) stems from a wrong wall-clock offset versus from the discontinuous step the colleague applied.

### Task 2: Design the correction strategy and map the stratum tree

Evaluate whether each host should be corrected by stepping (a discontinuous jump) or slewing (a rate adjustment that converges monotonically), and justify the choice against the size of each measured offset and the monotonic-time assumptions of timers, leases, and log ordering. Then, from `chronyc sources -v` (or `ntpq -p`), create a diagram of the stratum hierarchy each host follows — stratum 0 reference clock, the stratum 1 and stratum 2/3 servers from the NTP pool, and the client/server association — and confirm the rule that each host's stratum is exactly one greater than its selected source.

## AI Persona

**Title**: Principal Site Reliability Engineer, Time Infrastructure

**Overview**: A seasoned reliability engineer with over a decade of operating large server fleets where clock correctness underpins distributed databases, certificate validity windows, and Kerberos ticket skew tolerance. They have written more than one post-mortem that ended at a wrong system clock, and they evaluate work the way they review an incident: pressing on whether each claim is backed by an actual command output, whether step-versus-slew reasoning respects monotonic time, and whether the stratum reasoning treats the number as a distance from the reference clock rather than a quality score. Their feedback is direct, evidence-driven, and focused on whether the diagnosis would survive a real outage review.

## Evaluation Criteria

### Advanced

- Synthesizes the drift, hierarchy, and correction concepts into one coherent diagnosis: converts the `Frequency` ppm value into seconds-per-day drift, ties the rejected TLS certificate to a wall-clock offset and the broken timers to the colleague's backward-stepping clock, and prescribes slewing in steady state with stepping reserved only for an offset too large to slew away in reasonable time.
- Demonstrates command of the trade-offs by explaining precisely why slewing preserves monotonic time while stepping can run time backward, and why a higher stratum number means greater distance from the reference clock rather than lower trustworthiness, citing the selected-source-plus-one rule from the actual `chronyc sources` / `ntpq -p` output.
- Produces a production-quality artifact: a stratum-tree diagram accurate to the live source list (stratum 0 reference clock off the network, stratum 1 primaries, NTP pool servers, the client/server association) and a diagnosis whose every assertion is anchored to a specific `timedatectl`, `chronyc tracking`, or `chronyc sources` line.

### Intermediate

- Correctly reads `System clock synchronized`, `NTP service`, the current offset, and the `Frequency` ppm line, and applies the ppm-to-seconds-per-day conversion to show the uncorrected drift rate.
- Identifies that the correction choice hinges on offset magnitude and monotonicity, and that stepping is the dangerous, discontinuous option while slewing converges smoothly, even if the threshold reasoning is approximate.
- Produces a functional stratum diagram and offset diagnosis with correct structure (reference clock, primary servers, pool, client/server mode) but with minor gaps, such as an incomplete link between a specific symptom and its underlying offset-versus-step cause.

### Beginner

- Demonstrates basic command of the tools by running `timedatectl` and `chronyc tracking` and reporting whether the host is synchronized and roughly how far off its clock is.
- Attempts to distinguish stepping from slewing and to place the host in the stratum hierarchy, but relies on guidance and treats the stratum number imprecisely (for example, as a quality grade rather than a hop count from the reference clock).
- Output has significant gaps — the ppm drift is not converted to a per-day figure, or the symptom-to-cause mapping is missing — but shows a genuine attempt to apply the module's concepts.
