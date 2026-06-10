# Lab Commands — NTP from Scratch

> 🔒 **PRIVATE — Internal Research — Confidential to Pragmatic AI Labs.** Companion lab/command reference for the *NTP from Scratch* course idea. Not a released course.

Every command below is real and runnable on a Linux box with `timedatectl` (systemd), an NTP client to inspect (`chronyc` from chrony, or `ntpq` from ntpd), `tcpdump`, `hexdump`/`xxd`, and `python3` installed, plus a Rust toolchain for the capstone crate. The labs build from the top down and then from the bytes up: first you *read* your own host's sync state and the drift it is correcting, then you look up the **stratum hierarchy** your clock follows, then you watch a **single** NTP exchange on the wire and learn the **four timestamps** that turn it into a clock correction, then you decode a 48-byte NTP packet **byte by byte** — the LI/VN/Mode byte, stratum/poll/precision, the reference id, and the 64-bit 32.32 timestamps — and finally you build, test, and drive `ntpwire`: a contract-governed Rust crate that builds a client request, parses a real response, converts NTP timestamps, and computes the clock offset and round-trip delay without ever panicking on a short frame.

These are systems fundamentals, not toy examples. The exact 48-byte packet you decode by hand in Module 4 is the same buffer `ntpwire` packs, parses, and bounds-checks in Module 5; the offset/delay arithmetic you derive in Module 3 is the same `f64` math the crate proves correct against a known injected offset.

> 🛑 **Politeness note — read first.** Querying public NTP servers (the **NTP pool**, `time.cloudflare.com`) is the protocol's normal, intended use — every laptop on the planet sends exactly this query at boot. But be a courteous client. **Send a single request; do NOT poll in a loop, run a load test, or hammer a server.** A tight query loop against a public stratum-1/2 server is abuse and gets you rate-limited or blocked. The live labs below each send **one** packet and wait for **one** reply. The `ntpwire` crate builds and parses **bytes you construct or capture**; by default its examples print bytes and parse a checked-in fixture, and the one live query is opt-in and clearly flagged. `ntpwire` *computes* an offset — it never sets the system clock.

> **Conventions.** NTP uses **UDP port 123** for both ends. Times in examples are anchored at **2024-01-01 00:00:00 UTC**, which is **NTP seconds `0xe93c7f00` (3 913 056 000)** and **Unix seconds `1704067200`** — a clean value so you can read every byte by hand. The NTP↔Unix epoch difference is **2 208 988 800 seconds** (the gap from 1900-01-01 to 1970-01-01). Server/refid placeholders (`time.cloudflare.com`, `pool.ntp.org`, the four-byte refid) are examples — substitute what your own output shows. The Rust crate lives at `ntpwire/` and is governed by the provable contract `contracts/ntpwire-v1.yaml`, exactly like `netprobe`/`miniproto`/`pktmangle`/`dnswire`/`dhcpwire`.
>
> **Client dialect.** Labs show both `chronyc` (chrony, the default time daemon on modern distros) and `ntpq` (the classic ntpd query tool). Use whichever is running on *your* host: `timedatectl` tells you which. If neither daemon is installed, the `ntpwire` crate (Module 5) sends its own single query, so you can still do the live measurement.

---

## What you're really learning

You are learning that **every clock on a network is wrong, and NTP is the arithmetic that makes them agree anyway**. A quartz oscillator drifts a few parts per million — seconds per day — so two hosts that agreed at boot disagree by lunch. NTP fixes this not by trusting one master clock but by *measuring* the gap to a better clock with four timestamps and four subtractions, then nudging the local clock to close it. Once you can read the four-message math and the bytes that carry it, time sync stops being a daemon that "just works" and becomes something you can inspect, build, and reason about byte by byte.

- **Clocks drift** because oscillators have a frequency error — measured in **parts per million (ppm)** — that varies with temperature and aging. That is why sync matters: **logs** from two services won't interleave, a **TLS** certificate is rejected as "not yet valid," a **Kerberos** ticket is refused for clock skew, and a **distributed database** can't order two writes. The fix is to **step** the clock (jump it to the right time — fast but discontinuous, time can go *backward*) or **slew** it (speed it up or slow it down so it converges smoothly and monotonically). Steady-state NTP slews so time never runs backward; it only steps when the error is large.
- **The stratum hierarchy** is how accuracy fans out. **Stratum 0** is a reference clock (GPS, atomic) that is *not* on the network itself. **Stratum 1** servers are directly attached to a stratum-0 source. Each hop down the tree adds one: a server that syncs from a stratum-1 is stratum 2, and so on — a **higher number means further from the true source** (and slightly less accurate). The **NTP pool** spreads load across thousands of volunteer stratum-2/3 servers. The association modes are **client/server** (your laptop → a server) and **symmetric peers** (two servers that sync each other).
- **The four timestamps** are the heart of it. **T1** = client transmit (origin), **T2** = server receive, **T3** = server transmit, **T4** = client receive. From them: clock **offset** = `((T2 - T1) + (T3 - T4)) / 2` and round-trip **delay** = `(T4 - T1) - (T3 - T2)`. The beautiful part is *why* the offset formula works: it assumes the two one-way trips take equal time, so the unknown path delay **cancels** — you can correct a clock across a network whose latency you never measured. An **asymmetric** path (one direction slower) leaks in as error: half the asymmetry shows up directly in the offset.
- **The wire format** is the literacy underneath everything: a fixed **48-byte packet**. The first byte packs three fields — **Leap Indicator (2 bits)**, **Version (3 bits)**, **Mode (3 bits)**. Then **stratum**, **poll** (log2 seconds between polls), **precision** (a signed log2-seconds), the **root delay** and **root dispersion** (16.16 fixed point — accumulated delay and error back to the reference clock), the four-byte **reference id**, and four **64-bit timestamps** (reference, origin, receive, transmit). Each timestamp is **32.32 fixed point**: 32 bits of **seconds since 1900-01-01** and 32 bits of **fraction**. The 1900 epoch and the **2036** rollover (when the 32-bit second count wraps) are the "the representation is the hard part" gotchas.
- **`ntpwire`** is where it lands: a Rust crate that packs/unpacks the 48-byte packet, converts NTP↔Unix timestamps over the 32.32 format and the 2 208 988 800-second offset, `build_client_request`s a valid v4/mode-3 query, `parse`s a real response **without ever panicking on a short or garbage frame**, and computes `clock_offset`/`round_trip_delay` from T1..T4 — all governed by a provable contract that proves the round-trips and recovers a *known* injected offset.

These transfer everywhere clocks must agree: distributed databases and consensus, log correlation across a fleet, certificate and token validity windows, financial timestamping, and every "why is this box's clock wrong?" post-mortem you will ever run. The course is general systems fundamentals — time synchronization as a systems topic — and the fixed-point and byte-parsing skills are protocol-agnostic.

---

## Module 1 — Keeping time on a network

A networked host doesn't keep perfect time; it keeps *corrected* time. Its quartz oscillator drifts, and a time daemon (chrony or ntpd) continuously measures the gap to better clocks and nudges the local clock to close it. This module reads your host's sync state, the drift it is correcting, and the crucial distinction between **stepping** (jumping) and **slewing** (rate-adjusting) the clock.

> Everything here *reads* your own host's clock state. Nothing is sent on the wire yet and nothing sets your clock. See the **Politeness note** above.

### Read your sync state — `timedatectl`

```bash
# timedatectl is the systemd front door to the system clock. It tells you the current time,
# the timezone, whether the RTC is in UTC, and — the key line — whether NTP sync is ACTIVE.
timedatectl
#                Local time: Mon 2024-01-01 00:00:00 UTC
#            Universal time: Mon 2024-01-01 00:00:00 UTC
#                  RTC time: Mon 2024-01-01 00:00:00
#                 Time zone: Etc/UTC (UTC, +0000)
# System clock synchronized: yes        <- the local clock is being disciplined by a time source
#               NTP service: active     <- a time daemon (chrony/ntpd/systemd-timesyncd) is running
#           RTC in local TZ: no
```

```bash
# If systemd-timesyncd (the lightweight built-in SNTP client) is the daemon, this shows the
# server it follows and the last measured offset/delay. (chrony/ntpd hosts: skip to below.)
timedatectl timesync-status 2>/dev/null
#        Server: 162.159.200.123 (time.cloudflare.com)
#   Poll interval: 34min 8s (min: 32s; max 34min 8s)
#          Leap: normal
#       Version: 4
#       Stratum: 3                 <- how far THIS host is from a reference clock (Module 1.2)
#     Reference: C0248F0E
#     Precision: 1us (-20)
#  Root distance: 30.500ms (max: 5s)
#        Offset: +0.412ms          <- how far our clock is from the server's (the gap NTP closes)
#         Delay: 12.318ms          <- round-trip network delay to the server
#        Jitter: 0.287ms
```

> **What to look for:** the two facts that say "this host's clock is being kept honest" — **System clock synchronized: yes** and **NTP service: active**. The `timesync-status` view (when `systemd-timesyncd` is the client) is the whole game in miniature: a **server**, a **stratum**, and a measured **offset** (how wrong we are) and **delay** (the round trip). Those last two are what you will compute by hand from the four timestamps in Module 3.

### Read the drift the daemon is correcting — `chronyc tracking` / `ntpq`

```bash
# chrony hosts: `chronyc tracking` is the rich view. It shows the source the clock follows,
# the current offset, and — the heart of "why clocks drift" — the FREQUENCY error in ppm.
chronyc tracking
#   Reference ID    : A29FC87B (time.cloudflare.com)
#   Stratum         : 3                       <- our distance from a reference clock
#   Ref time (UTC)  : Mon Jan 01 00:00:00 2024
#   System time     : 0.000123 seconds slow of NTP time   <- current OFFSET (we are 123us behind)
#   Last offset     : +0.000041 seconds
#   RMS offset      : 0.000156 seconds
#   Frequency       : 12.345 ppm slow         <- our oscillator runs 12.345 ppm SLOW (the DRIFT)
#   Residual freq   : +0.002 ppm
#   Skew            : 0.150 ppm
#   Root delay      : 0.012318 seconds        <- accumulated delay back to the reference clock
#   Root dispersion : 0.000512 seconds        <- accumulated error bound back to the reference
#   Update interval : 64.2 seconds
#   Leap status     : Normal

# ntpd hosts use ntpq instead. The peers view (-p) shows offset/jitter per source:
#   ntpq -p
# and the system variables (offset, frequency, jitter) come from:
#   ntpq -c rv
```

```bash
# Turn that "Frequency ... ppm" line into intuition: ppm = microseconds of error PER SECOND,
# so a few ppm is SECONDS PER DAY. This is why an UNCORRECTED clock visibly drifts.
PPM=12.345        # <- replace with YOUR "Frequency" value from chronyc tracking
python3 -c "p=$PPM; print(f'{p} ppm  =  {p:.3f} us/s  =  {p*86400/1e6:.3f} s/day  =  {p*86400*30/1e6:.2f} s/month')"
#   12.345 ppm  =  12.345 us/s  =  1.067 s/day  =  32.01 s/month
# Without NTP, this host's clock would drift ~1 second every day. NTP measures that rate and
# steers the clock to cancel it — which is why a synced host's offset stays in the microseconds.
```

> **What to look for:** `chronyc tracking` exposes the two numbers the whole protocol exists to manage. **System time / Last offset** is *how far off you are right now* (microseconds on a healthy host). **Frequency ... ppm** is *how fast your oscillator drifts* — convert it and you'll see it's seconds per day. The daemon measures that drift continuously and steers the clock to cancel it. **Root delay/dispersion** are the accumulated delay and error back to the reference clock — exactly the 16.16 fixed-point fields you'll decode in the packet in Module 4.

### Step vs. slew — jump the clock or steer its rate

```text
# There are two ways to correct a wrong clock, and the difference matters enormously:
#
#   STEP  — JUMP the clock straight to the right time. Fast, but DISCONTINUOUS: time can go
#           BACKWARD (if we were ahead) or skip forward. That breaks anything that assumes
#           monotonic time — timers, "duration = end - start" math, log ordering, leases.
#           NTP only steps when the error is LARGE (chrony default: > 1 second at startup).
#
#   SLEW  — Don't jump; change the clock's RATE. To gain 0.5 s, run the clock ~slightly fast
#           for a while until it has caught up, then resume normal rate. Time never goes
#           backward and never skips. This is the STEADY-STATE correction NTP uses.
#
#   |---- we are 0.5 s SLOW ----|
#   step:  ___/`````````````````   (instant +0.5 s jump — discontinuity)
#   slew:  ___,-'''''''''''''''''   (run faster; smooth, monotonic catch-up)
```

```bash
# How long does a SLEW take? A daemon caps the slew RATE (chrony's default corrtimeratio /
# max slew is conservative so apps don't notice). At a typical 1x... well below 1x, a small
# offset is absorbed gently. Estimate the time to slew away a given offset at a max slew rate:
OFFSET=0.5        # seconds of error to correct
SLEWPPM=500       # max slew rate in ppm (500 ppm = correct 500 us per second = 0.5 s per 1000 s)
python3 -c "o=$OFFSET; r=$SLEWPPM; print(f'slewing {o} s at {r} ppm takes {o/(r/1e6):.0f} s = {o/(r/1e6)/60:.1f} min')"
#   slewing 0.5 s at 500 ppm takes 1000 s = 16.7 min   <- slow but smooth; time never jumps

# chrony's tracking output reports its slew decisions; the config decides the step threshold.
# `makestep` in chrony.conf says "step (don't slew) if the offset exceeds N seconds, but only
# for the first M updates" — i.e. step ONCE at boot to get close fast, then slew forever after:
grep -E '^\s*makestep' /etc/chrony/chrony.conf 2>/dev/null || echo "makestep 1.0 3   # (chrony default-ish: step >1s for first 3 updates, then slew)"
```

> **What to look for:** the conceptual fork at the center of clock discipline. **Stepping** is a discontinuous jump — correct instantly but time can run *backward*, which violates the monotonic assumption everything from timers to log ordering relies on. **Slewing** changes the clock's *rate* so it converges smoothly and never reverses. NTP **slews in steady state** and only **steps** when the error is too large to slew away in reasonable time (the `makestep` threshold). `ntpwire` only ever *computes* an offset — deciding to step or slew, and actually adjusting the clock, is the daemon's job (`adjtime`/`adjtimex`), kept strictly conceptual here.

---

## Module 2 — The stratum hierarchy

NTP doesn't trust one master clock; it builds a tree. **Stratum 0** is a reference clock (GPS, atomic) not on the network. **Stratum 1** servers attach directly to a stratum-0 source. Every hop down adds one — a server syncing from a stratum-1 is stratum 2 — so a *higher* number means *further* from the true source. This module reads the strata your host follows and queries a public server to see where it sits in the tree.

> Reading your daemon's source list is local. The one query in this module (`chronyc ntpdata` / a single `ntpdate -q`) sends exactly **one** request to **one** server. See the **Politeness note**.

### Read your sources and their strata — `chronyc sources -v` / `ntpq -p`

```bash
# chrony hosts: `chronyc sources -v` lists every source, its stratum, and the live offset/
# jitter. The -v flag prints a legend explaining each column — read it once and the table
# is self-documenting.
chronyc sources -v
#   .-- Source mode  '^' = server, '=' = peer, '#' = local clock.
#  / .- Source state '*' = current best, '+' = combined, '-' = not combined,
# | /   '?' = unreachable, 'x' = falseticker, '~' = too variable.
# ||                                                 .- xxxx [ yyyy ] +/- zzzz
# ||      Reachability register (octal) -.           |  xxxx = adjusted offset,
# ||      Log2(Polling interval) --.      |          |  yyyy = measured offset,
# ||                                \     |           |  zzzz = estimated error.
# ||                                 |    |           \
# MS Name/IP address         Stratum Poll Reach LastRx Last sample
# ===============================================================================
# ^* time.cloudflare.com           3   6   377    21   +412us[ +453us] +/-   12ms
# ^+ ntp1.example.org              2   6   377    19   -1.2ms[ -1.1ms] +/-   18ms
# ^- pool-c.ntp.org                3   6   377    23   +2.4ms[ +2.5ms] +/-   24ms
#   ^* = the SELECTED best source. Stratum column = its distance from a reference clock.
#   Reach 377 (octal) = the last 8 polls all succeeded (all bits set). Offset/error in []/+-.
```

```bash
# ntpd hosts: `ntpq -p` is the equivalent peers table. The columns map one-to-one to chrony's.
# (Run whichever your host has; timedatectl told you which daemon is active.)
ntpq -p 2>/dev/null
#      remote           refid      st t when poll reach   delay   offset  jitter
# ==============================================================================
# *time.cloudflare 10.21.3.1        3 u   21   64  377   12.318   +0.412   0.287
# +ntp1.example.or .GPS.            2 u   19   64  377   18.044   -1.201   0.654
# -pool-c.ntp.org  162.159.200.1    3 u   23   64  377   24.510   +2.388   1.102
#   st     = STRATUM (the source's distance from a reference clock)
#   refid  = the source's OWN upstream: a 4-char name (.GPS./.PPS.) for stratum 1, else an IP
#   reach  = octal reachability register; 377 = last 8 polls all answered
#   offset = our clock's offset vs. this source (ms); jitter = its variability
#   the leading '*' marks the SELECTED source; '+' a combine candidate; '-' not used
```

> **What to look for:** the **Stratum** (`st`) column is the hierarchy made visible — your selected source (`*` / `^*`) is at some stratum N, meaning your host is at N+1. The **refid** tells you what *that* source syncs from: a four-character code like `.GPS.` / `.PPS.` means it's a stratum-1 server attached to a reference clock; an IPv4 address means it syncs from another server upstream. **reach 377** (octal, all 8 bits set) means the last eight polls all answered — a healthy source. The **offset** and **jitter** here are the *measured* versions of what you'll compute from raw timestamps in Module 3.

### Stratum 0 / 1 / 2 — what the tree means

```text
# The stratum tree, top to bottom. Stratum 0 is NOT on the network — it's the physical clock.
#
#   STRATUM 0  [ GPS receiver / atomic clock / radio (DCF77, WWVB) ]   <- reference clock, not networked
#                         |  (serial / PPS pulse — a wire, not NTP)
#                         v
#   STRATUM 1  [ primary server directly attached to stratum 0 ]      <- refid = .GPS./.PPS./.PTP.
#                    /         |          \   (NTP over the network)
#                   v          v           v
#   STRATUM 2  [ server ]  [ server ]  [ server ]   <- syncs FROM a stratum-1; the NTP pool lives here
#                   |          |           |
#                   v          v           v
#   STRATUM 3  [ your laptop / your daemon ]         <- syncs from a stratum-2
#
#   RULE: stratum number = (stratum of the source you sync from) + 1.
#   HIGHER number = FURTHER from the reference clock = (slightly) less authoritative.
#   Stratum 16 = "unsynchronized" (a server that has no good source reports stratum 16).
```

```bash
# Confirm the rule on your own host: your stratum should be exactly one MORE than your
# selected source's stratum. Pull both numbers from chrony and check:
chronyc tracking 2>/dev/null | grep -E '^(Stratum|Reference)'
chronyc sources  2>/dev/null | grep -E '^\^\*'
#   Our "Stratum : 3" should be 1 + the selected source's stratum (a stratum-2 source -> us 3).
# A server reporting stratum 16 has NO usable source — never sync from it.
```

> **What to look for:** **stratum is a hop count from the physical clock.** Stratum 0 is the GPS/atomic source itself (connected by a pulse, not by NTP). Stratum 1 attaches directly to it (its refid is a `.GPS.`-style code). Each NTP hop adds one. Your laptop is typically stratum 2 or 3. The numbers aren't a quality score so much as a *distance* — and **stratum 16 means unsynchronized**, a source to avoid. This is why NTP scales: you don't need millions of stratum-1 servers, just a tree that fans accuracy outward.

### The NTP pool and a single polite query to a public server

```bash
# The NTP POOL (pool.ntp.org) is DNS round-robin across thousands of volunteer servers. Each
# lookup returns a DIFFERENT set of addresses, spreading load. Look it up TWICE to see rotation:
getent hosts pool.ntp.org
getent hosts time.cloudflare.com
#   The pool returns several A records; resolving again often yields different ones. This is
#   how the pool load-balances without any single server being overwhelmed.
```

```bash
# A SINGLE polite query to a public server, to read where IT sits in the tree. chrony's
# `ntpdata` triggers one measurement to a named server and prints the full per-packet detail:
chronyc ntpdata time.cloudflare.com 2>/dev/null | grep -E 'Stratum|Reference ID|Offset|Peer delay|Root delay|Mode|Version|Poll'
#   Version       : 4
#   Mode          : 4 (Server)        <- the REPLY is mode 4; our request was mode 3 (client)
#   Stratum       : 3
#   Poll interval : 6 (64 seconds)
#   Reference ID  : C0248F0E ()
#   Root delay    : 0.001083 seconds
#   Offset        : +0.000412 seconds  <- one-shot offset to this server
#   Peer delay    : 0.012318 seconds   <- round-trip delay to this server

# No chrony? Send exactly one query with ntpdate's query-only mode (-q never sets the clock):
#   ntpdate -q time.cloudflare.com     # ONE query, prints offset/delay, does NOT touch the clock
# Either way: ONE request, ONE reply. Do not loop these. (Politeness note.)
```

> **What to look for:** the **pool** is DNS round-robin — `getent hosts pool.ntp.org` returns a different rotation each time, which is how thousands of volunteer servers share the load. A single `chronyc ntpdata` (or `ntpdate -q`) is the *one polite query* this module sends: it reports the server's **Stratum**, its **Mode 4 (Server)** reply (your request was **Mode 3, client** — the client/server association), its **refid** (its own upstream), and the **offset/delay** for that single exchange. Symmetric **peers** (mode 1/2) are how two servers discipline each other; your laptop only ever uses client/server (mode 3 → 4). Those very fields are the bytes you decode in Module 4 and the exchange you compute in Module 3.

---

## Module 3 — The four timestamps

This is the heart of NTP: four timestamps and four subtractions. The client stamps **T1** when it sends and **T4** when the reply arrives (both on the *client's* clock); the server stamps **T2** when it receives and **T3** when it transmits (both on the *server's* clock). From these four numbers you recover both the clock **offset** and the round-trip **delay** — and the offset is correct *even though you never measured the one-way network latency*. This module derives the formulas, proves why they work, and shows the asymmetry that breaks them.

> The one capture here watches a **single** exchange you trigger yourself. No looping. See the **Politeness note**.

### The four timestamps and the two formulas

```text
# The exchange, on a timeline. Note the two clocks: the CLIENT clock stamps T1 and T4; the
# SERVER clock stamps T2 and T3. The whole trick is to compare them without trusting either.
#
#   CLIENT  ----T1---------------------------------T4---->   (client's clock)
#                \                                /
#                 \  request (one-way delay)     /  reply (one-way delay)
#                  \                            /
#   SERVER  --------T2------------T3----------------------->  (server's clock)
#
#   T1 = client TRANSMIT time   (a.k.a. the ORIGIN timestamp the server echoes back)
#   T2 = server RECEIVE time    (in the packet: the "receive timestamp")
#   T3 = server TRANSMIT time   (in the packet: the "transmit timestamp")
#   T4 = client RECEIVE time    (the client measures this LOCALLY; it is NOT in the packet)
#
#   clock OFFSET  theta = ((T2 - T1) + (T3 - T4)) / 2     <- how far the client clock is off
#   round-trip DELAY  d = (T4 - T1) - (T3 - T2)            <- network round trip (minus server time)
#
#   Apply the correction: corrected_client_time = local_time + theta.
#   Positive theta -> the client is BEHIND (slow); add theta to catch up.
```

### Why the offset formula cancels the path delay (the derivation)

```text
# Let the true clock OFFSET be  theta  (server_clock = client_clock + theta) and let the
# one-way network delays be  a  (client->server) and  b  (server->client).
#
#   T2 = T1 + a + theta        request arrives after delay a; read on the server clock (+theta)
#   T4 = T3 - theta + b        reply arrives after delay b; read back on the client clock (-theta)
#
# Now plug into the two formulas:
#
#   T2 - T1 =  a + theta
#   T3 - T4 =  T3 - (T3 - theta + b) = theta - b
#   => offset = ((a + theta) + (theta - b)) / 2 = theta + (a - b)/2
#
#   T4 - T1 = (T3 - theta + b) - T1
#   T3 - T2 = T3 - (T1 + a + theta)
#   => delay = (T4 - T1) - (T3 - T2) = a + b        (the theta and T3 terms cancel)
#
# THE PAYOFF: if the path is SYMMETRIC (a == b), then (a - b)/2 = 0 and offset = theta EXACTLY.
# You recovered the true offset WITHOUT EVER KNOWING a or b. That is the whole beautiful idea.
# The delay = a + b is the full round trip with the server's processing time (T3 - T2) removed.
```

### Prove it numerically — recover a known offset

```bash
# Inject a KNOWN offset theta = 0.5 s and a KNOWN one-way delay d = 0.125 s (symmetric), build
# the four timestamps the way the network would, then run the formulas and watch theta come back.
python3 - <<'PY'
THETA = 0.5      # the client is 0.5 s BEHIND the server (true offset to recover)
d     = 0.125    # one-way delay each direction (so round trip = 0.25 s)

# Build the four timestamps from the model (server_clock = client_clock + THETA):
T1 = 0.000                       # client sends (client clock)
T2 = T1 + d + THETA              # server receives: after delay d, read on server clock
T3 = T2                          # server replies immediately (T3 == T2 for the clean demo)
T4 = T3 - THETA + d              # client receives: after delay d, back on the client clock

offset = ((T2 - T1) + (T3 - T4)) / 2
delay  = (T4 - T1) - (T3 - T2)
print(f"T1={T1:.3f}  T2={T2:.3f}  T3={T3:.3f}  T4={T4:.3f}")
print(f"recovered offset = {offset:+.4f} s   (injected THETA = {THETA:+.4f})")
print(f"recovered delay  = {delay:.4f} s    (injected 2*d   = {2*d:.4f})")
PY
#   T1=0.000  T2=0.625  T3=0.625  T4=0.250
#   recovered offset = +0.5000 s   (injected THETA = +0.5000)
#   recovered delay  = 0.2500 s    (injected 2*d   = 0.2500)
# The formula recovered the EXACT injected offset and delay. This is the ntpwire contract's
# "clock-offset / delay correctness" property (Module 5), proven over random injected values.
```

### Watch a real exchange — one polite query under `tcpdump`

```bash
# TERMINAL 1 — capture NTP on the wire. Port 123 carries it both ways. -v decodes the NTP
# fields (mode, stratum, the timestamps); -c 2 stops after two packets (one request, one reply)
# so this can NEVER turn into a loop. -i any captures on all interfaces.
sudo tcpdump -i any -v -c 2 'udp port 123'
# Leave this; it exits on its own after the two packets the next command generates.

# TERMINAL 2 — send EXACTLY ONE query. Any of these sends a single request and waits for one
# reply (pick whichever your host has). NONE of them loops; NONE sets the clock.
chronyc ntpdata time.cloudflare.com >/dev/null 2>&1 \
  || ntpdate -q time.cloudflare.com \
  || sntp time.cloudflare.com
```

```text
# In TERMINAL 1 you see the two-packet exchange. The REQUEST is mode 3 (client); the REPLY is
# mode 4 (server) and carries the stratum, refid, and the timestamps that become T2 and T3:
#
#  1.  IP host.51234 > time.cloudflare.com.123: NTPv4, Client, length 48
#        Leap indicator 0, Stratum 0, poll 6, precision -23
#        Originator Timestamp 0.000000000          <- our request; transmit ts = our T1
#
#  2.  IP time.cloudflare.com.123 > host.51234: NTPv4, Server, length 48
#        Leap indicator 0, Stratum 3, poll 6, precision -23
#        Reference ID: ...                          <- the server's own upstream (Module 2)
#        Originator Timestamp <our T1 echoed back>   <- the server echoes our transmit time
#        Receive   Timestamp  <server T2>            <- when the server received our request
#        Transmit  Timestamp  <server T3>            <- when the server sent the reply
#
#  T1 = our transmit time (we know it). T2, T3 = read from the reply. T4 = our local receive
#  time, which the client records the instant packet 2 arrives — it is NOT on the wire.
#  Both packets are "length 48": the fixed 48-byte NTP packet you decode in Module 4.
```

### The cost of asymmetry — when the formula leaks error

```bash
# The offset formula is EXACT only if the two directions are equally fast. Make them UNEQUAL
# (a != b) and watch error leak into the offset — exactly (a - b)/2, as the derivation predicts.
python3 - <<'PY'
def measure(theta, a, b):
    T1 = 0.0
    T2 = T1 + a + theta          # request: forward delay a
    T3 = T2                      # reply immediately
    T4 = T3 - theta + b          # reply: return delay b
    offset = ((T2 - T1) + (T3 - T4)) / 2
    delay  = (T4 - T1) - (T3 - T2)
    return offset, delay

theta = 0.5
print(f"{'forward a':>9} {'return b':>9} {'offset':>10} {'delay':>8}   error from true theta")
for a, b in [(0.125, 0.125), (0.200, 0.050), (0.050, 0.200)]:
    off, dly = measure(theta, a, b)
    print(f"{a:9.3f} {b:9.3f} {off:+10.4f} {dly:8.4f}   {off-theta:+.4f}  (= (a-b)/2 = {(a-b)/2:+.4f})")
PY
#   forward a  return b     offset    delay   error from true theta
#       0.125     0.125    +0.5000   0.2500   +0.0000  (= (a-b)/2 = +0.0000)
#       0.200     0.050    +0.5750   0.2500   +0.0750  (= (a-b)/2 = +0.0750)
#       0.050     0.200    +0.4250   0.2500   -0.0750  (= (a-b)/2 = -0.0750)
# DELAY is unaffected (it's always a + b). But the OFFSET picks up exactly HALF the asymmetry.
# This is why NTP prefers low, symmetric-latency paths, and why real clients filter many samples.
```

> **What to look for:** four timestamps, two clocks, and the cancellation. **T1/T4** are stamped on the client's clock, **T2/T3** on the server's; the offset `((T2-T1)+(T3-T4))/2` and delay `(T4-T1)-(T3-T2)` are four subtractions. The derivation shows *why* offset reduces to `theta + (a-b)/2`: if the path is **symmetric** the unknown delay cancels and you recover the true offset exactly — without ever measuring one-way latency. The asymmetry demo shows the failure mode: half the imbalance leaks straight into the offset (delay is unaffected), which is why real clients average and filter many samples and prefer short, symmetric paths. The `tcpdump` capture is the same exchange on real bytes — a single polite query, one request, one reply, both exactly 48 bytes.

---

## Module 4 — The wire format: decode an NTP packet by hand

An NTP packet is a fixed **48 bytes** (the header; SNTP uses no extensions). The first byte packs three fields — **Leap Indicator (2 bits)**, **Version (3 bits)**, **Mode (3 bits)**. Then one byte each of **stratum**, **poll**, and **precision**; two 32-bit 16.16 fixed-point fields (**root delay**, **root dispersion**); a four-byte **reference id**; and four **64-bit timestamps** (reference, origin, receive, transmit). Each timestamp is **32.32 fixed point**: 32 bits of **seconds since 1900** and 32 bits of **fraction**. All multi-byte integers are **big-endian**. The trickiest part for the parser (Module 5) is **totality**: a short or garbage buffer must become an `Err`, never an out-of-bounds read.

> Capturing your *own* host's NTP and decoding the bytes is fine; the traffic is yours. `tcpdump` needs `sudo`/`CAP_NET_RAW`. The capture sends no traffic itself — it observes the one query you trigger.

### The 48-byte NTP packet layout (RFC 5905 §7.3)

```text
 0                   1                   2                   3   (byte offsets at right)
 0 1 2 3 4 5 6 7 8 9 0 1 2 3 4 5 6 7 8 9 0 1 2 3 4 5 6 7 8 9 0 1
+-+-+-+-+-+-+-+-+---------------+---------------+---------------+
|LI | VN  |Mode |   stratum (1) |    poll (1)   |  precision(1) |  bytes 0-3
+-+-+-+-+-+-+-+-+---------------+---------------+---------------+
|                       root delay (4)                          |  bytes 4-7    16.16 fixed
+---------------------------------------------------------------+
|                    root dispersion (4)                        |  bytes 8-11   16.16 fixed
+---------------------------------------------------------------+
|                      reference id (4)                         |  bytes 12-15  4-char code or IPv4
+---------------------------------------------------------------+
|                                                               |
|              reference timestamp (8)  = 32.32                 |  bytes 16-23  when server clock set
|                                                               |
+---------------------------------------------------------------+
|                                                               |
|               origin timestamp (8)  = T1 (echoed)             |  bytes 24-31  client transmit (echo)
|                                                               |
+---------------------------------------------------------------+
|                                                               |
|              receive timestamp (8)  = T2                      |  bytes 32-39  server receive
|                                                               |
+---------------------------------------------------------------+
|                                                               |
|              transmit timestamp (8)  = T3                     |  bytes 40-47  server transmit
|                                                               |
+---------------------------------------------------------------+
                          (T4 is measured LOCALLY by the client — never on the wire)

 The packed FIRST byte (bits, MSB first):  L L V V V M M M
   LI   (2 bits) leap indicator: 0 = no warning, 1 = +1s, 2 = -1s, 3 = unsynchronized
   VN   (3 bits) version: 4 for NTPv4 / SNTPv4
   Mode (3 bits) 3 = client, 4 = server, 1/2 = symmetric peers, 5 = broadcast
   => a CLIENT request is  0 100 011 = 0x23 ;  a SERVER reply is  0 100 100 = 0x24

 The other header bytes:
   stratum    distance from a reference clock (0=unspec/kiss, 1=primary, 2..15, 16=unsynced)
   poll       log2 of the seconds between polls: poll 6 -> 2^6 = 64 s
   precision  SIGNED log2 of the clock precision in seconds: -23 -> 2^-23 s ~ 119 ns
   root delay / root dispersion  16.16 fixed point: total delay / error bound to the reference
   reference id  stratum 1: a 4-char source code (.GPS.); stratum >=2: the upstream IPv4 address
```

### The NTP 64-bit timestamp: 32.32 fixed point, the 1900 epoch, the 2036 rollover

```text
# Each of the four timestamps is a 64-bit fixed-point number:
#
#   +----------------------------------+----------------------------------+
#   |  seconds since 1900-01-01 (32)   |    fraction of a second (32)     |
#   +----------------------------------+----------------------------------+
#    high 32 bits: integer seconds       low 32 bits: fraction; value = frac / 2^32
#
#   THE 1900 EPOCH: NTP counts seconds from 1900-01-01 00:00:00 UTC, NOT the Unix 1970 epoch.
#   THE OFFSET:     1900 -> 1970 is exactly 2 208 988 800 seconds  ( = (70*365 + 17) * 86400,
#                   where 17 is the number of leap days in 1900..1969 ).
#       ntp_seconds = unix_seconds + 2208988800
#       unix_seconds = ntp_seconds - 2208988800
#
#   THE FRACTION:   32 bits of fraction means a resolution of 1 / 2^32 s ~ 233 picoseconds.
#                   fraction 0x80000000 = 0.5 s ; 0xA0000000 = 0.625 s ; 0xC0000000 = 0.75 s.
#
#   THE 2036 ROLLOVER: 32 unsigned bits of seconds wrap after 2^32 s. Starting at 1900, the
#                   counter overflows on 2036-02-07 06:28:16 UTC. NTPv4 disambiguates with an
#                   "era" number; SNTP clients (ntpwire) document the hazard and pin to era 0.
```

```bash
# Convert NTP <-> Unix <-> date by hand. Anchor on 2024-01-01 00:00:00 UTC (a clean value).
python3 - <<'PY'
import datetime
NTP_UNIX_OFFSET = 2208988800

# Sanity: the offset really is (70 years + 17 leap days) of seconds.
assert (70*365 + 17) * 86400 == NTP_UNIX_OFFSET
print("epoch offset      :", NTP_UNIX_OFFSET, "s   = (70*365 + 17 leap days) * 86400")

# The Unix epoch itself, in NTP seconds, is exactly the offset (ntpwire's epoch-correctness test):
print("1970-01-01 in NTP : %d  (must equal the offset)" % (0 + NTP_UNIX_OFFSET))

# Our anchor date -> Unix -> NTP (and the hex you will see in the packet below):
unix = int(datetime.datetime(2024,1,1,0,0,0,tzinfo=datetime.timezone.utc).timestamp())
ntp  = unix + NTP_UNIX_OFFSET
print("2024-01-01 00:00  : unix=%d  ntp=%d  ntp_hex=0x%08x" % (unix, ntp, ntp))

# Decode a 64-bit NTP timestamp (seconds || fraction) back to a date:
def ntp64_to_utc(sec, frac):
    u = (sec - NTP_UNIX_OFFSET) + frac / 2**32
    return datetime.datetime.fromtimestamp(u, tz=datetime.timezone.utc), frac / 2**32
dt, f = ntp64_to_utc(0xe93c7f00, 0xa0000000)   # the receive timestamp (T2) from the packet below
print("ts 0xe93c7f00.a0000000 -> %s  (fraction = +%.3f s)" % (dt.isoformat(), f))

# The 2036 rollover: when the 32-bit second count wraps.
roll = datetime.datetime(1900,1,1,tzinfo=datetime.timezone.utc) + datetime.timedelta(seconds=2**32)
print("2036 rollover     :", roll.isoformat(), " (32-bit seconds wrap here)")
PY
#   epoch offset      : 2208988800 s   = (70*365 + 17 leap days) * 86400
#   1970-01-01 in NTP : 2208988800  (must equal the offset)
#   2024-01-01 00:00  : unix=1704067200  ntp=3913056000  ntp_hex=0xe93c7f00
#   ts 0xe93c7f00.a0000000 -> 2024-01-01T00:00:00.625000+00:00  (fraction = +0.625 s)
#   2036 rollover     : 2036-02-07T06:28:16+00:00  (32-bit seconds wrap here)
```

### Capture and dump a real packet

```bash
# Capture ONE request + ONE reply to a file (the two-packet cap can't loop), then read the
# raw bytes back. -w writes the pcap; the udp port 123 filter limits to NTP (your own traffic).
sudo tcpdump -i any -c 2 -w /tmp/ntp.pcap 'udp port 123'
# In another shell, trigger the single query that fills those two packets:
#   chronyc ntpdata time.cloudflare.com >/dev/null 2>&1 || ntpdate -q time.cloudflare.com

# Dump the SERVER reply's bytes in hex. The NTP message is the 48 bytes AFTER the Ethernet+IP+UDP
# headers; with "-i any" the link header varies, so the goal is to FIND the 48-byte NTP payload:
sudo tcpdump -r /tmp/ntp.pcap -X 'udp src port 123' | head -n 12
# The last 48 bytes of the hex dump are the NTP packet: first byte 0x24 (server), then stratum,
# poll, precision, root delay/disp, refid, and the four 8-byte timestamps you decode next.
```

### Decode a 48-byte server reply, field by field

```bash
# A representative 48-byte SERVER reply, anchored on 2024-01-01 so every field reads cleanly.
# This is the exact buffer ntpwire parses in Module 5. Lay out the bytes with hexdump first:
printf '\x24\x02\x06\xe9\x00\x01\x00\x00\x00\x00\x80\x00\x43\x46\x4c\x41\xe9\x3c\x7e\xc0\x00\x00\x00\x00\xe9\x3c\x7f\x00\x00\x00\x00\x00\xe9\x3c\x7f\x00\xa0\x00\x00\x00\xe9\x3c\x7f\x00\xc0\x00\x00\x00' | hexdump -C
# Expected output (exact):
# 00000000  24 02 06 e9 00 01 00 00  00 00 80 00 43 46 4c 41  |$...........CFLA|
# 00000010  e9 3c 7e c0 00 00 00 00  e9 3c 7f 00 00 00 00 00  |.<~......<......|
# 00000020  e9 3c 7f 00 a0 00 00 00  e9 3c 7f 00 c0 00 00 00  |.<.......<......|
```

```bash
# Now decode every field, the way the parser does — big-endian, the first byte unpacked into
# its three bitfields, and each 64-bit timestamp split into seconds || fraction.
python3 - <<'PY'
import struct, datetime
NTP_UNIX_OFFSET = 2208988800
b = bytes.fromhex(
    "240206e9"          # byte0=0x24 (LI/VN/Mode), stratum=2, poll=6, precision=0xe9
    "00010000"          # root delay      (16.16)
    "00008000"          # root dispersion (16.16)
    "43464c41"          # reference id  "CFLA"  (4-char source code)
    "e93c7ec0" "00000000"   # reference timestamp  (when the server clock was last set)
    "e93c7f00" "00000000"   # origin    timestamp  = T1 (our transmit time, echoed back)
    "e93c7f00" "a0000000"   # receive   timestamp  = T2 (server received our request)
    "e93c7f00" "c0000000"   # transmit  timestamp  = T3 (server sent the reply)
)
assert len(b) == 48, len(b)

b0 = b[0]
print("byte0 = 0x%02x -> LI=%d  VN=%d  Mode=%d (%s)" % (
    b0, (b0 >> 6) & 3, (b0 >> 3) & 7, b0 & 7,
    {3: "client", 4: "server", 1: "sym-active", 2: "sym-passive", 5: "broadcast"}.get(b0 & 7, "?")))
print("stratum   =", b[1])
poll = b[2]; prec = struct.unpack("b", b[3:4])[0]          # precision is SIGNED
print("poll      = %d  -> 2^%d = %d s" % (poll, poll, 2**poll))
print("precision = %d  -> 2^%d s = %.3g s" % (prec, prec, 2.0**prec))
rd = int.from_bytes(b[4:8], "big"); rdisp = int.from_bytes(b[8:12], "big")
print("root delay      = 0x%08x = %.4f s (16.16)" % (rd, rd / 65536))
print("root dispersion = 0x%08x = %.4f s (16.16)" % (rdisp, rdisp / 65536))
print("reference id    = %r" % b[12:16].decode("ascii", "replace"))

def show(name, off):
    sec  = int.from_bytes(b[off:off+4], "big")
    frac = int.from_bytes(b[off+4:off+8], "big")
    dt   = datetime.datetime.fromtimestamp(sec - NTP_UNIX_OFFSET, tz=datetime.timezone.utc)
    print("%-11s sec=0x%08x frac=0x%08x = +%.3f s -> %s.%03dZ"
          % (name, sec, frac, frac / 2**32, dt.strftime("%Y-%m-%dT%H:%M:%S"), (frac / 2**32) * 1000))

show("reference",  16)
show("origin/T1",  24)
show("receive/T2", 32)
show("transmit/T3", 40)
PY
#   byte0 = 0x24 -> LI=0  VN=4  Mode=4 (server)
#   stratum   = 2
#   poll      = 6  -> 2^6 = 64 s
#   precision = -23  -> 2^-23 s = 1.19e-07 s
#   root delay      = 0x00010000 = 1.0000 s (16.16)
#   root dispersion = 0x00008000 = 0.5000 s (16.16)
#   reference id    = 'CFLA'
#   reference   sec=0xe93c7ec0 frac=0x00000000 = +0.000 s -> 2023-12-31T23:58:56.000Z
#   origin/T1   sec=0xe93c7f00 frac=0x00000000 = +0.000 s -> 2024-01-01T00:00:00.000Z
#   receive/T2  sec=0xe93c7f00 frac=0xa0000000 = +0.625 s -> 2024-01-01T00:00:00.625Z
#   transmit/T3 sec=0xe93c7f00 frac=0xc0000000 = +0.750 s -> 2024-01-01T00:00:00.750Z
```

```bash
# Compute the offset/delay from THIS packet. T1/T2/T3 are decoded above; T4 (local receive) the
# client measured itself. With T4 = 2024-01-01T00:00:00.375 (frac 0x60000000) you recover the
# same 0.5 s offset / 0.25 s delay as Module 3 -- now from real packet fields.
python3 - <<'PY'
base = 0          # all four are at 2024-01-01 00:00:00 + a fraction; the integer seconds match,
                  # so we work in fractional seconds relative to that second.
T1 = 0.000        # origin   frac 0x00000000
T2 = 0.625        # receive  frac 0xa0000000
T3 = 0.750        # transmit frac 0xc0000000
T4 = 0.375        # client's LOCAL receive (frac 0x60000000) -- not in the packet
offset = ((T2 - T1) + (T3 - T4)) / 2
delay  = (T4 - T1) - (T3 - T2)
print("offset = %+.4f s   delay = %.4f s   (client is %.3f s slow)" % (offset, delay, offset))
PY
#   offset = +0.5000 s   delay = 0.2500 s   (client is 0.500 s slow)
```

### The totality hazard — a short frame

```bash
# An NTP packet is EXACTLY 48 bytes. A reply that is short (truncated, or a UDP error payload)
# must be REJECTED, never read past the end. A naive parser that reads timestamp bytes at fixed
# offsets crashes; a safe one checks the length FIRST. This is ntpwire's `parse` totality.
python3 - <<'PY'
def parse(buf):
    if len(buf) < 48:
        raise ValueError("short frame: %d bytes, need 48" % len(buf))
    b0 = buf[0]
    return {"li": (b0 >> 6) & 3, "vn": (b0 >> 3) & 7, "mode": b0 & 7, "stratum": buf[1]}

for name, buf in [("full 48B", b"\x24" + b"\x00" * 47),
                  ("short 12B", b"\x24" + b"\x00" * 11),
                  ("empty", b"")]:
    try:
        print("%-9s -> Ok %r" % (name, parse(buf)))
    except ValueError as e:
        print("%-9s -> Err: %s" % (name, e))          # rejected cleanly, no out-of-bounds read
PY
#   full 48B  -> Ok {'li': 0, 'vn': 4, 'mode': 4, 'stratum': 0}
#   short 12B -> Err: short frame: 12 bytes, need 48
#   empty     -> Err: short frame: 0 bytes, need 48
# A wrong-length input is an Err, not a panic. This is the exact totality property ntpwire's
# contract enforces in Module 5 (parse returns Ok or Err for ANY input slice).
```

> **What to look for:** the first byte unpacks into **LI / VN / Mode** — `0x24` is a server (mode 4), `0x23` a client (mode 3). Then **stratum**, **poll** (log2 seconds → 64 s), and the **signed precision** (-23 → ~119 ns). **Root delay/dispersion** are 16.16 fixed point (the same accumulated-error fields `chronyc tracking` printed in Module 1). The **refid** is a four-char code for a stratum-1 source or an IPv4 address upstream. The four **64-bit timestamps** are 32.32 fixed point over the **1900 epoch**: split each into `seconds || fraction`, subtract **2 208 988 800** to get Unix time, and `fraction / 2^32` is the sub-second part. The decoded **origin/receive/transmit** are T1/T2/T3; T4 is the client's local receive time and never appears on the wire. And a packet that isn't 48 bytes must be an `Err` — the totality guard that anchors Module 5.

---

## Module 5 — Build the engine: the `ntpwire` crate

Now you assemble Modules 1–4 into a real library: pack/unpack the 48-byte packet (the LI/VN/Mode byte, stratum/poll/precision, root delay/dispersion, refid, and the four 32.32 timestamps), convert NTP↔Unix time over the 2 208 988 800-second offset, `build_client_request` a valid v4/mode-3 query, `parse` a real response **without ever panicking on a short or garbage frame**, and compute `clock_offset`/`round_trip_delay` from T1..T4. Like `netprobe`/`miniproto`/`pktmangle`/`dnswire`/`dhcpwire`, `ntpwire` is built **contract-first** — `contracts/ntpwire-v1.yaml` specifies the invariants before the code, and `pv` validates them.

### The crate's surface

```text
// 48-byte packet codec (LI/VN/Mode byte, stratum/poll/precision, root delay/disp, refid,
// reference/origin/receive/transmit timestamps):
pack(&NtpPacket)  -> [u8; 48]                          // serialize, big-endian
parse(&[u8])      -> Result<NtpPacket, NtpError>        // TOTAL: Ok/Err for ANY slice, never panics

// NTP 64-bit timestamp <-> Unix seconds (the 32.32 fixed point + the 1900->1970 offset):
const NTP_UNIX_OFFSET: u64 = 2_208_988_800;            // seconds from 1900-01-01 to 1970-01-01
ntp_to_unix(ts: NtpTimestamp) -> f64                   // (sec - OFFSET) + frac / 2^32
unix_to_ntp(secs: f64)        -> NtpTimestamp          // inverse, splitting integer/fraction

// The client request builder:
build_client_request()        -> [u8; 48]              // LI=0, VN=4, Mode=3 (client); T1 stamped

// The clock math over f64 seconds (T1..T4):
clock_offset(t1, t2, t3, t4)      -> f64               // ((T2 - T1) + (T3 - T4)) / 2
round_trip_delay(t1, t2, t3, t4)  -> f64               // (T4 - T1) - (T3 - T2)

// Decoded packet fields / accessors on NtpPacket:
leap()  version()  mode()  stratum()  poll()  precision()
root_delay()  root_dispersion()  reference_id()
reference_ts()  origin_ts()  receive_ts()  transmit_ts()

// Constants from RFC 5905 / RFC 4330:
MODE_CLIENT=3  MODE_SERVER=4  MODE_SYM_ACTIVE=1  MODE_SYM_PASSIVE=2  MODE_BROADCAST=5
VERSION_4=4    LI_NONE=0  LI_ADD_SEC=1  LI_SUB_SEC=2  LI_UNSYNC=3   STRATUM_UNSYNC=16
```

### The contract properties

```text
PACKET ROUND-TRIP   : parse(pack(p)) == p  for every valid NtpPacket (LI/VN/Mode, stratum,
                      poll, precision, root delay/disp, refid, all four 64-bit timestamps).
TIMESTAMP ROUND-TRIP: unix_to_ntp(ntp_to_unix(t)) == t  for every NTP timestamp, AND epoch
+ EPOCH CORRECTNESS   correctness: the Unix epoch (1970-01-01) is EXACTLY 2 208 988 800 NTP
                      seconds, and the fraction scales by 2^32.
CLOCK MATH          : for T1..T4 built from a KNOWN injected offset and delay, clock_offset
CORRECTNESS           recovers that offset and round_trip_delay recovers that delay; for any
                      consistent inputs (T4 >= T1, T3 >= T2) the DELAY is non-negative.
build_client_request: its bytes parse back to VERSION 4, MODE 3 (client), with a stamped
VALIDITY              transmit timestamp, and the packet is EXACTLY 48 bytes.
parse TOTALITY      : parse returns Ok or Err for ANY input slice (short, long, garbage):
                      a wrong length is an Err, a malformed field is an Err -- NEVER a panic,
                      NEVER an out-of-bounds read.
```

### Validate the contract, then run the crate's tests

```bash
# 1. The contract that governs the codec (packet/timestamp/build/clock math). Mirrors the
#    netprobe/miniproto/pktmangle/dnswire/dhcpwire workflow: pv validates Rust-fn contracts.
pv validate contracts/ntpwire-v1.yaml      # -> "Contract is valid."
pv status   contracts/ntpwire-v1.yaml      # equations, obligations, falsification tests

# 2. The implementation, with the contract's properties as cargo tests:
cargo test --manifest-path ntpwire/Cargo.toml
# Look for the falsification tests passing — names like:
#   packet_pack_parse_round_trips ... ok               (PACKET ROUND-TRIP)
#   timestamp_round_trips ... ok                         (TIMESTAMP ROUND-TRIP)
#   unix_epoch_is_2208988800_ntp_seconds ... ok          (EPOCH CORRECTNESS)
#   clock_offset_recovers_known_offset ... ok            (CLOCK MATH CORRECTNESS)
#   round_trip_delay_non_negative ... ok                  (CLOCK MATH CORRECTNESS)
#   build_client_request_parses_back_as_v4_mode3 ... ok   (build_client_request VALIDITY)
#   parse_never_panics_on_garbage ... ok                  (parse TOTALITY)
#   parse_rejects_short_frame ... ok                       (parse TOTALITY)

# 3. fmt + clippy gates (warnings are errors), same bar as the sibling crates:
cargo fmt    --manifest-path ntpwire/Cargo.toml -- --check
cargo clippy --manifest-path ntpwire/Cargo.toml --all-targets -- -D warnings
```

### `build_client_request` — build a request and parse it back

```bash
# Build the 48-byte client request and parse YOUR OWN bytes back to confirm they are a valid
# v4/mode-3 query (the build_client_request VALIDITY property) before anything touches the wire.
cargo run --manifest-path ntpwire/Cargo.toml --example build_request
# Look for:
#   built 48-byte request: byte0=0x23 -> LI=0 VN=4 Mode=3 (client)
#   transmit timestamp (T1) stamped = <now> ntp_hex=0x........
#   parse(own request) -> Ok: version=4 mode=Client stratum=0
# Most fields are ZERO (the server fills them in); only the LI/VN/Mode byte and the optional
# transmit timestamp are set. Round-tripping your own request through parse catches a packer/
# parser disagreement before any network I/O.

# Dump the exact bytes and confirm against Module 4's hand layout (0x23 = client, T1 at byte 40):
cargo run --manifest-path ntpwire/Cargo.toml --example build_request -- --emit-hex | xxd -r -p | hexdump -C
# 00000000  23 00 00 00 00 00 00 00  00 00 00 00 00 00 00 00  |#...............|
# 00000010  00 00 00 00 00 00 00 00  00 00 00 00 00 00 00 00  |................|
# 00000020  00 00 00 00 00 00 00 00  e9 3c 7f 00 00 00 00 00  |.........<......|
# First byte 0x23 = client (mode 3, version 4); the transmit timestamp sits at bytes 40..47.
```

### `parse` — decode a real reply, with field accessors

```bash
# Feed parse a REAL server reply. Easiest source: the checked-in fixture captured with tcpdump
# (Module 4), or your own capture. The example prints the decoded header + the four timestamps
# and the accessors that pull out stratum/refid and origin/receive/transmit.
cargo run --manifest-path ntpwire/Cargo.toml --example parse_reply < ntpwire/tests/fixtures/reply.bin
# Look for fields matching what you decoded by hand in Module 4:
#   header   : LI=0 VN=4 Mode=Server stratum=2 poll=6 (64s) precision=-23
#   root     : delay=1.0000s dispersion=0.5000s  refid="CFLA"
#   timestamps:
#     reference  = 2023-12-31T23:58:56.000Z
#     origin/T1  = 2024-01-01T00:00:00.000Z   <- our transmit time, echoed
#     receive/T2 = 2024-01-01T00:00:00.625Z   <- server received our request
#     transmit/T3= 2024-01-01T00:00:00.750Z   <- server sent the reply
# Every value came from bounds-checked parsing of the 48-byte buffer — never an OOB read.

# Generate your OWN fixture from a live capture (your traffic, your interface, ONE query):
#   sudo tcpdump -i any -c 2 -w /tmp/ntp.pcap 'udp port 123'   # capture one exchange
#   chronyc ntpdata time.cloudflare.com >/dev/null 2>&1 || ntpdate -q time.cloudflare.com
#   # extract the 48-byte NTP reply (after Ethernet/IP/UDP) and save it as reply.bin.
```

### Timestamp conversion and the epoch check

```bash
# Convert NTP <-> Unix and confirm the epoch is exactly right (the TIMESTAMP ROUND-TRIP +
# EPOCH CORRECTNESS property). The headline assertion: the Unix epoch is 2 208 988 800 NTP s.
cargo run --manifest-path ntpwire/Cargo.toml --example epoch_check
# Look for:
#   NTP_UNIX_OFFSET = 2208988800   (= (70*365 + 17) * 86400)
#   unix_to_ntp(0.0)          -> sec=2208988800 frac=0x00000000   (1970-01-01 -> exactly OFFSET)
#   ntp_to_unix(2208988800.0) -> 0.0                               (round-trips)
#   ntp_to_unix(0xe93c7f00.00000000) -> unix 1704067200 (2024-01-01T00:00:00Z)
#   2036 rollover hazard: 32-bit seconds wrap at 2036-02-07T06:28:16Z (era 0 documented)
#   round-trip over 10000 random timestamps: max error = 0 (lossless)
```

### Compute offset/delay from the four timestamps

```bash
# Run the clock math directly. With T1..T4 built from a KNOWN injected offset/delay, the two
# functions recover them exactly (the CLOCK MATH CORRECTNESS property from Module 3).
cargo run --manifest-path ntpwire/Cargo.toml --example offset_delay -- --offset 0.5 --delay 0.25
# Look for:
#   built T1=0.000 T2=0.625 T3=0.625 T4=0.250 from injected offset=+0.500 delay=0.250
#   clock_offset(T1..T4)     = +0.5000 s   (recovered the injected offset)
#   round_trip_delay(T1..T4) =  0.2500 s   (recovered the injected delay)

# And from the real captured reply: parse it for T2/T3 (origin echoes T1), use a local T4, and
# compute the offset of THIS host against the fixture's server (the Module 4 worked example).
cargo run --manifest-path ntpwire/Cargo.toml --example offset_from_reply < ntpwire/tests/fixtures/reply.bin
#   T1=...000  T2=...625  T3=...750 (from packet)  T4=...375 (local)
#   clock_offset     = +0.5000 s   (this client is 0.5 s slow vs. the server)
#   round_trip_delay =  0.2500 s
```

### `parse` totality — the short-frame and garbage guard

```bash
# parse TOTALITY by feeding the parser junk and truncated frames. It must Err, never panic or
# read out of bounds — the exact hazard from Module 4.
printf '\x24\x00\x00' | cargo run --manifest-path ntpwire/Cargo.toml --example parse_reply
# -> Err: short frame: 3 bytes, need 48                       — truncation rejected cleanly.

printf '' | cargo run --manifest-path ntpwire/Cargo.toml --example parse_reply
# -> Err: short frame: 0 bytes, need 48                        — empty input rejected.

head -c 200 /dev/urandom | cargo run --manifest-path ntpwire/Cargo.toml --example parse_reply
# -> Ok (it's >= 48 bytes; fields are garbage but parsing is TOTAL) OR Err on a length mismatch.

# Drive the totality property over MANY random/wrong-length inputs with the test harness:
cargo test --manifest-path ntpwire/Cargo.toml parse_never_panics_on_garbage -- --nocapture
cargo test --manifest-path ntpwire/Cargo.toml parse_rejects_short_frame    -- --nocapture
# These are the contract's falsification tests: any input slice is Ok or Err, never a crash.
```

### The live query — one polite request, then compare to chrony

```bash
# OPT-IN, the wire path: send ONE request to a public server, capture T4 on receipt, parse the
# reply for T2/T3, and compute the real offset of THIS host. The --confirm flag is required so
# a real query is never sent by accident; the example sends EXACTLY ONE packet (Politeness note).
cargo run --manifest-path ntpwire/Cargo.toml --example query_live -- --server time.cloudflare.com --confirm
#   sent 48-byte request to time.cloudflare.com:123 (T1 stamped)
#   recv 48-byte reply: Mode=Server stratum=3 refid=...
#   T1=... T2=... T3=... (from reply)   T4=... (local)
#   clock_offset     = +0.000412 s     <- our clock is ~0.4 ms off this server
#   round_trip_delay =  0.012318 s     <- the network round trip
# Compare your computed offset to what the daemon reports — they should agree to ~ms:
chronyc tracking 2>/dev/null | grep -E 'System time|Last offset' \
  || timedatectl timesync-status 2>/dev/null | grep -E 'Offset|Delay'
# Your hand-built SNTP client just measured the same offset chrony/timesyncd measures — from
# four timestamps and four subtractions, computed from bytes you packed and parsed yourself.
```

### The repo's aggregate gate

```bash
# Everything at once (same gate netprobe/miniproto/pktmangle/dnswire/dhcpwire live under):
# markdown + bashrs + pv + pmat + rust + structure. Add ntpwire to the CRATES list in the
# Makefile so `make rust` fmt/clippy/tests it alongside the sibling crates.
make lint-contracts    # pv validate over contracts/*-v*.yaml (incl. ntpwire-v1.yaml)
make rust              # fmt + clippy + test for the build-track crates
make check             # full gate
```

> **What to look for:** the 48-byte packet the codec packs round-trips field-for-field through `parse`; the LI/VN/Mode byte is `0x23` for the request you build and `0x24` on a server reply; timestamp conversion is lossless and the **Unix epoch lands on exactly 2 208 988 800 NTP seconds**; `clock_offset`/`round_trip_delay` recover a *known* injected offset and delay and the delay is non-negative; `build_client_request` emits a valid v4/mode-3 packet that parses back to itself; and `parse` is **total** — short, long, and garbage inputs all become `Err`, never a panic. The live query sends one polite request and computes the same offset `chronyc tracking`/`timedatectl timesync-status` reports — from four timestamps and four subtractions over bytes you packed and parsed yourself. That is time synchronization from the wire up.

---

## References

- **RFC 5905** — *Network Time Protocol Version 4: Protocol and Algorithms Specification* (the authoritative spec: the 48-byte header format and the LI/VN/Mode byte §7.3, the 64-bit timestamp format and the 1900 epoch §6, the on-wire protocol and the offset/delay equations §8, the stratum/subnet model and association modes §3, and the clock-discipline / step-vs-slew behavior).
- **RFC 4330** — *Simple Network Time Protocol (SNTP) Version 4 for IPv4, IPv6 and OSI* (the SNTP client subset the capstone implements: a single request/response, mode 3 → mode 4, the same 48-byte packet and the same offset/delay arithmetic, without the full NTPv4 peer state and filtering algorithms).
- **chrony / chronyc(1)** — the modern NTP daemon and its query tool: `chronyc tracking` (offset, frequency drift in ppm, root delay/dispersion), `chronyc sources -v` (per-source stratum/reach/offset with a column legend), `chronyc ntpdata <server>` (a single per-packet measurement).
- **ntpq(8)** — the classic ntpd query tool: `ntpq -p` (the peers table — stratum, refid, reach, delay, offset, jitter) and `ntpq -c rv` (system variables).
- **timedatectl(1)** (systemd) — `timedatectl` (sync state: *System clock synchronized*, *NTP service*) and `timedatectl timesync-status` (the systemd-timesyncd server, stratum, offset, and delay).
- **tcpdump(1)** and **pcap-filter(7)** — capturing NTP on the wire with the `udp port 123` BPF filter; `-v` for the decoded NTP fields (mode, stratum, the timestamps), `-c 2` to capture exactly one exchange, `-X`/`-w` for raw bytes.
- **xxd(1)**, **hexdump(1)** — byte-level inspection of captured and hand-built NTP packets.
- **pool.ntp.org** and **time.cloudflare.com** — the public NTP pool (DNS round-robin across volunteer servers) and Cloudflare's public NTP service; the polite single-query endpoints used in the live labs.
