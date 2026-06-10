# NTP from Scratch

**Duration**: 4 weeks

## About this course and your instructors

A comprehensive course covering Keeping Time on a Network, The Wire Format, Build an SNTP Client, and Capstone Project.

### Course materials

This course is part of the Computer Networking: Time Synchronization specialization on Coursera.
All code and materials: https://github.com/paiml/ntp-from-scratch

### Your instructors

**Noah Gift**

### Time estimate

This course is designed for approximately 20-28 hours of study.

## Course Structure

### Week 1: Keeping Time on a Network

Covers clock drift, why sync matters, step vs slew, absolute vs relative time, and stratum 0.

**Learning Objectives:**

- Remember core terminology and foundational concepts
- Understand the relationships between key system components
- Apply basic techniques to introductory problems

**Lessons:**

- Lesson 1.1: Why Clocks Drift
- Lesson 1.2: The Stratum Hierarchy
- Lesson 1.3: The Four Timestamps

---

### Week 2: The Wire Format

Covers the first byte, stratum, poll, precision, root delay and dispersion, reference id, and 64-bit fixed point.

**Learning Objectives:**

- Analyze system architectures and identify design patterns
- Apply intermediate techniques to solve practical problems
- Evaluate trade-offs between competing approaches

**Lessons:**

- Lesson 2.1: The NTP Packet
- Lesson 2.2: The NTP Timestamp Format
- Lesson 2.3: The Timestamps in the Packet

---

### Week 3: Build an SNTP Client

Covers mode 3, version 4, an empty packet, the transmit timestamp, the ntpwire build_client_request function, and reading the header.

**Learning Objectives:**

- Evaluate complex systems against quality criteria
- Create solutions that integrate multiple concepts
- Analyze performance characteristics and optimization strategies

**Lessons:**

- Lesson 3.1: Building a Request
- Lesson 3.2: Parsing the Response
- Lesson 3.3: Computing Offset and Delay

---

### Week 4: Capstone Project

Covers build, query, compute, and provable contracts.

**Learning Objectives:**

- Analyze advanced topics and their real-world applications
- Evaluate emerging techniques and their trade-offs
- Create novel solutions for complex domain problems

**Lessons:**

- Lesson 4.1: Capstone: Build ntpwire

---
