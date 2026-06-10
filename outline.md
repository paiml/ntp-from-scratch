# NTP from Scratch

**Duration**: 4 weeks

## Overview

A comprehensive course covering Keeping Time on a Network, The Wire Format, Build an SNTP Client, and Capstone Project.

## Learning Outcomes

1. Apply foundational concepts to real-world scenarios
2. Analyze complex systems and identify optimization opportunities
3. Evaluate trade-offs in design decisions
4. Create end-to-end solutions using industry best practices

---

## Week 1: Keeping Time on a Network

Covers clock drift, why sync matters, step vs slew, absolute vs relative time, and stratum 0.

**Learning Objectives**:

- Remember core terminology and foundational concepts
- Understand the relationships between key system components
- Apply basic techniques to introductory problems

### Lesson 1.1: Why Clocks Drift

| File | Title | Type |
|------|-------|------|
| 1.1.1-key-terms.md | Key Terms: Why Clocks Drift | Reading |
| 1.1.1-1.1.mp4 | 1.1 | Video |
| 1.1-reflection.md | Reflection: Why Clocks Drift | Reading |

### Lesson 1.2: The Stratum Hierarchy

| File | Title | Type |
|------|-------|------|
| 1.2.1-key-terms.md | Key Terms: The Stratum Hierarchy | Reading |
| 1.2.1-1.2.mp4 | 1.2 | Video |
| 1.2-reflection.md | Reflection: The Stratum Hierarchy | Reading |

### Lesson 1.3: The Four Timestamps

| File | Title | Type |
|------|-------|------|
| 1.3.1-key-terms.md | Key Terms: The Four Timestamps | Reading |
| 1.3.1-1.3.mp4 | 1.3 | Video |
| 1.3-reflection.md | Reflection: The Four Timestamps | Reading |
| 1-roleplay.md | Role Play: Keeping Time on a Network | Practice Assignment |

## Week 2: The Wire Format

Covers the first byte, stratum, poll, precision, root delay and dispersion, reference id, and 64-bit fixed point.

**Learning Objectives**:

- Analyze system architectures and identify design patterns
- Apply intermediate techniques to solve practical problems
- Evaluate trade-offs between competing approaches

### Lesson 2.1: The NTP Packet

| File | Title | Type |
|------|-------|------|
| 2.1.1-key-terms.md | Key Terms: The NTP Packet | Reading |
| 2.1.1-2.1.mp4 | 2.1 | Video |
| 2.1-reflection.md | Reflection: The NTP Packet | Reading |

### Lesson 2.2: The NTP Timestamp Format

| File | Title | Type |
|------|-------|------|
| 2.2.1-key-terms.md | Key Terms: The NTP Timestamp Format | Reading |
| 2.2.1-2.2.mp4 | 2.2 | Video |
| 2.2-reflection.md | Reflection: The NTP Timestamp Format | Reading |

### Lesson 2.3: The Timestamps in the Packet

| File | Title | Type |
|------|-------|------|
| 2.3.1-key-terms.md | Key Terms: The Timestamps in the Packet | Reading |
| 2.3.1-2.3.mp4 | 2.3 | Video |
| 2.3-reflection.md | Reflection: The Timestamps in the Packet | Reading |
| 2-roleplay.md | Role Play: The Wire Format | Practice Assignment |

## Week 3: Build an SNTP Client

Covers mode 3, version 4, an empty packet, the transmit timestamp, the ntpwire build_client_request function, and reading the header.

**Learning Objectives**:

- Evaluate complex systems against quality criteria
- Create solutions that integrate multiple concepts
- Analyze performance characteristics and optimization strategies

### Lesson 3.1: Building a Request

| File | Title | Type |
|------|-------|------|
| 3.1.1-key-terms.md | Key Terms: Building a Request | Reading |
| 3.1.1-3.1.mp4 | 3.1 | Video |
| 3.1-reflection.md | Reflection: Building a Request | Reading |

### Lesson 3.2: Parsing the Response

| File | Title | Type |
|------|-------|------|
| 3.2.1-key-terms.md | Key Terms: Parsing the Response | Reading |
| 3.2.1-3.2.mp4 | 3.2 | Video |
| 3.2-reflection.md | Reflection: Parsing the Response | Reading |

### Lesson 3.3: Computing Offset and Delay

| File | Title | Type |
|------|-------|------|
| 3.3.1-key-terms.md | Key Terms: Computing Offset and Delay | Reading |
| 3.3.1-3.3.mp4 | 3.3 | Video |
| 3.3-reflection.md | Reflection: Computing Offset and Delay | Reading |
| 3-roleplay.md | Role Play: Build an SNTP Client | Practice Assignment |

## Week 4: Capstone Project

Covers build, query, compute, and provable contracts.

**Learning Objectives**:

- Analyze advanced topics and their real-world applications
- Evaluate emerging techniques and their trade-offs
- Create novel solutions for complex domain problems

### Lesson 4.1: Capstone: Build ntpwire

| File | Title | Type |
|------|-------|------|
| 4.1.1-key-terms.md | Key Terms: Capstone: Build ntpwire | Reading |
| 4.1.1-4.1.mp4 | 4.1 | Video |
| 4.1-reflection.md | Reflection: Capstone: Build ntpwire | Reading |
| 4-roleplay.md | Role Play: Capstone Project | Practice Assignment |
