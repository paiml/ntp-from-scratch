# Role Play: Module 2 — The Wire Format

## Scenario

A payments platform keeps logging "certificate not yet valid" errors from one
edge node, and a junior engineer's home-grown health check that reads the time
daemon's upstream replies has started returning timestamps decades in the
future. The on-call lead suspects the node's Simple Network Time Protocol
(SNTP) reply parser is misreading the 48-byte packet — possibly mishandling the
packed first byte, the 32.32 fixed-point timestamps, or the Network Time
Protocol (NTP) 1900 epoch — and asks you to decode a captured server reply
byte by byte and prove which field the parser is reading wrong before anyone
touches production.

## Tasks

### Task 1: Decode a 48-byte Server Reply Field by Field

Given a captured 48-byte server reply, decode it field by field: unpack the
first byte into its Leap Indicator (2 bits), Version (3 bits), and Mode (3
bits), then read the stratum, poll, precision, the 16.16 root delay and root
dispersion, and the four-byte reference id. Produce an annotated layout that
labels each byte offset (0 through 47) and names the field that occupies it.

### Task 2: Convert the Packet's Timestamps and Map Them to the Four Timestamps

Convert each 64-bit 32.32 timestamp by splitting it into 32 bits of seconds and
32 bits of fraction, subtracting the 2208988800-second 1900-to-1970 epoch
offset to get Unix seconds, and scaling the fraction by 2^32. Then map the
reference, origin, receive, and transmit timestamps onto their roles — origin as
T1 echoed back, receive as T2, transmit as T3 — and state explicitly why T4 is
absent from the packet, flagging any value that lands near the 2036 rollover.

## AI Persona

**Title**: Staff Systems Engineer, Network Time Infrastructure

**Overview**: A staff-level engineer with over a decade of experience operating
fleet-wide time synchronization and debugging binary network protocols at the
byte level. They have hand-decoded more malformed NTP frames than they can
count and expect precise, offset-by-offset reasoning rather than hand-waving.
Their feedback is direct and evidence-driven: they will point to the exact byte
where your decode diverges from RFC 5905, ask you to defend why a timestamp
converts the way you claim, and reward work that treats the packet as a fixed
layout with no room for guesswork.

## Evaluation Criteria

### Advanced

- Unpacks the first byte into Leap Indicator, Version, and Mode with correct bit
  boundaries, then synthesizes the full layout so that stratum, poll, precision,
  the 16.16 root delay and dispersion, the reference id, and all four 32.32
  timestamps land on their exact byte offsets across the 48 bytes.
- Evaluates each timestamp conversion end to end — seconds-and-fraction split,
  the 2208988800-second epoch subtraction, and the 2^32 fraction scaling — and
  defends the trade-off the 2036 rollover forces, explaining how era
  disambiguation keeps the 32-bit seconds field readable past the wrap.
- Maps origin, receive, and transmit timestamps onto T1, T2, and T3 and proves
  why T4 is recorded locally rather than carried on the wire, pinpointing the
  exact field a misread parser corrupts.

### Intermediate

- Correctly unpacks the first byte and places stratum, poll, precision, root
  delay, root dispersion, and the reference id on their byte offsets, with at
  most minor slips in the fixed-point fields.
- Applies the 32.32 split and the 1900 epoch offset to convert at least one
  timestamp to Unix time, recognizing that the fraction scales by 2^32.
- Identifies origin, receive, and transmit as T1, T2, and T3 and notes that T4
  is the client's local receive time.

### Beginner

- Recognizes that the first byte packs Leap Indicator, Version, and Mode and
  that the packet is a fixed 48 bytes, with guidance needed to place every
  field on its offset.
- Attempts a timestamp conversion but mishandles either the 32.32 fraction or
  the 2208988800-second epoch offset.
- Shows that the reference, origin, receive, and transmit timestamps exist in
  the packet but cannot yet connect them cleanly to the four-timestamp model.
