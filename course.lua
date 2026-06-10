-- NTP from Scratch — rmedia course configuration
-- Grounding for rmedia artifact generation. Derived from
-- ideas/ntp-from-scratch.md and labs/ntp-from-scratch.md.
-- General systems/Rust concepts course; capstone = the ntpwire crate.

return {
  course_name = "NTP from Scratch",
  project_name = "ntp-from-scratch",
  instructor = "Noah Gift",
  partner = "Pragmatic AI Labs",
  domain = "Computer Networking",
  subdomain = "Time Synchronization",
  target_audience = "Systems, platform, and distributed-systems engineers who depend on synchronized "
    .. "clocks and want to understand and build time synchronization from the wire up — the packet and the math.",
  repo_url = "https://github.com/paiml/ntp-from-scratch",
  brand_color = "#2563EB",
  font_family = "Inter",
  target_lufs = -16,

  videos = {
    -- ===== Module 1: Keeping Time on a Network =====
    {
      id = "1.1", module = "Module 1: Keeping Time on a Network", lesson = "1.1",
      title = "Why Clocks Drift",
      key_concepts = {
        "clock drift — every quartz oscillator runs slightly fast or slow, so clocks diverge over time",
        "why sync matters — logs, TLS certificate validity, Kerberos, and distributed-system ordering",
        "step vs slew — jumping the clock to the right time versus speeding/slowing it to converge",
        "absolute vs relative time — wall-clock time versus a monotonic clock for measuring intervals",
      },
      reflection = {
        "What breaks in a distributed system when two hosts disagree on the time?",
        "When is stepping the clock dangerous, and why prefer slewing?",
      },
    },
    {
      id = "1.2", module = "Module 1: Keeping Time on a Network", lesson = "1.2",
      title = "The Stratum Hierarchy",
      key_concepts = {
        "stratum 0 — reference clocks (GPS, atomic) that are not on the network themselves",
        "stratum 1 — primary servers directly attached to a stratum-0 source",
        "the stratum tree — each level synchronizes from the level above; higher number = further from the source",
        "client/server and symmetric peers — the association modes, and the NTP pool",
      },
      reflection = {
        "Why does NTP organize servers into strata instead of one central clock?",
        "What does a higher stratum number tell you about a time source?",
      },
    },
    {
      id = "1.3", module = "Module 1: Keeping Time on a Network", lesson = "1.3",
      title = "The Four Timestamps",
      key_concepts = {
        "T1, T2, T3, T4 — client send, server receive, server transmit, client receive",
        "clock offset — ((T2 - T1) + (T3 - T4)) / 2 estimates how far off the local clock is",
        "round-trip delay — (T4 - T1) - (T3 - T2) measures the network round trip",
        "symmetry assumption — the formula cancels path delay only if the two directions are equal",
      },
      reflection = {
        "Walk through how the four timestamps cancel the network delay from the offset.",
        "What error does an asymmetric path (one direction slower) introduce?",
      },
    },

    -- ===== Module 2: The Wire Format =====
    {
      id = "2.1", module = "Module 2: The Wire Format", lesson = "2.1",
      title = "The NTP Packet",
      key_concepts = {
        "the first byte — leap indicator (2 bits), version (3 bits), mode (3 bits) packed together",
        "stratum, poll, precision — the source quality and timing fields",
        "root delay and dispersion — total delay and error bound to the reference clock",
        "reference id — a four-character source name or an IPv4 address",
      },
      reflection = {
        "How are three fields packed into the single first byte?",
        "What does the reference id tell you about a server's upstream source?",
      },
    },
    {
      id = "2.2", module = "Module 2: The Wire Format", lesson = "2.2",
      title = "The NTP Timestamp Format",
      key_concepts = {
        "64-bit fixed point — 32 bits of seconds and 32 bits of fraction (32.32)",
        "the 1900 epoch — NTP counts seconds from 1900-01-01, not 1970",
        "the epoch offset — 2208988800 seconds separate the NTP and Unix epochs",
        "the 2036 rollover — the 32-bit seconds field wraps; eras disambiguate it",
      },
      reflection = {
        "How do you convert an NTP timestamp to Unix time and back?",
        "What does the 32-bit fraction buy you in precision?",
      },
    },
    {
      id = "2.3", module = "Module 2: The Wire Format", lesson = "2.3",
      title = "The Timestamps in the Packet",
      key_concepts = {
        "reference timestamp — when the server's own clock was last set",
        "origin timestamp — T1, the client's transmit time echoed back by the server",
        "receive and transmit timestamps — T2 and T3, the server's two timestamps",
        "T4 is local — the client records its own receive time; it is not in the packet",
      },
      reflection = {
        "Why does the server echo the client's transmit time as the origin timestamp?",
        "Which of the four timestamps does the client supply itself?",
      },
    },

    -- ===== Module 3: Build an SNTP Client =====
    {
      id = "3.1", module = "Module 3: Build an SNTP Client", lesson = "3.1",
      title = "Building a Request",
      key_concepts = {
        "mode 3, version 4 — a minimal SNTP client request",
        "an empty packet — most fields are zero; the server fills them in",
        "the transmit timestamp — optionally stamping T1 so the server echoes it",
        "the ntpwire build_client_request function — assembling the 48 bytes",
      },
      reflection = {
        "What is the minimum a valid client request must set?",
        "Why round-trip your own request through the parser before sending it?",
      },
    },
    {
      id = "3.2", module = "Module 3: Build an SNTP Client", lesson = "3.2",
      title = "Parsing the Response",
      key_concepts = {
        "reading the header — mode 4 (server), stratum, and the reference id",
        "extracting T1/T2/T3 — origin, receive, and transmit timestamps from the packet",
        "converting to seconds — turning NTP timestamps into Unix seconds",
        "totality — a short or malformed reply returns an error, never a panic",
      },
      reflection = {
        "Which timestamps come from the packet and which from your own clock?",
        "Why must response parsing be total over arbitrary bytes?",
      },
    },
    {
      id = "3.3", module = "Module 3: Build an SNTP Client", lesson = "3.3",
      title = "Computing Offset and Delay",
      key_concepts = {
        "applying the formulas — clock_offset and round_trip_delay over the four timestamps",
        "sanity checks — reject implausible offsets or negative delays",
        "applying the correction — step versus slew the local clock (concept level)",
        "polling and filtering — why real clients average many samples",
      },
      reflection = {
        "How would you decide whether to trust a single offset measurement?",
        "Why do real NTP clients combine many samples instead of one?",
      },
    },

    -- ===== Module 4: Capstone =====
    {
      id = "4.1", module = "Module 4: Capstone Project", lesson = "4.1",
      title = "Capstone: Build ntpwire",
      key_concepts = {
        "build — a client request packet",
        "query — send to a public NTP server and capture T4 on receipt",
        "compute — convert timestamps and apply the offset/delay formulas",
        "provable contracts — the invariants verified by pv and falsification tests",
      },
      reflection = {
        "How close was your computed offset to what chrony/timedatectl reports?",
        "How did you prove your offset formula recovers a known offset?",
      },
    },
  },
}
