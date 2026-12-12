# ROADMAP — 60 Days

Start date: 2026-12-12 (Day 1). Weekdays 3 h, weekends 5 h.

## Week 1 — Advanced Rust Fundamentals (`week01-rust/`)
- Day 1: Ownership, borrowing and memory layout
- Day 2: References, slices and lifetimes
- Day 3: Generics and trait bounds
- Day 4: Static and dynamic dispatch
- Day 5: Box, Rc, Arc and Cow
- Day 6: Interior mutability and error handling
- Day 7: Assessment + zero-copy protocol parser

Cover: stack/heap, move semantics, Copy vs Clone, String vs &str, Vec<u8> vs &[u8],
lifetime annotations, elision, trait objects, associated types, Result/Option, custom
errors, memory alignment, zero-copy parsing.

## Week 2 — Concurrency and Async (`week02-concurrency/`)
- Day 8: Threads and ownership
- Day 9: Send and Sync
- Day 10: Mutex and RwLock
- Day 11: Atomics and memory ordering
- Day 12: Channels and backpressure
- Day 13: Tokio runtime and async/await
- Day 14: Assessment + concurrent server

Cover: thread safety, deadlocks, races, lock contention, futures, Pin/Unpin, wakers,
work stealing, async cancellation, graceful shutdown, bounded queues.

## Week 3 — High-Performance Networking (`week03-networking/`) — needs Linux/WSL2
- Day 15: TCP/IP internals
- Day 16: Linux socket programming
- Day 17: Non-blocking I/O and epoll
- Day 18: Tokio TCP networking
- Day 19: Message framing and buffering
- Day 20: Connection pooling and timeouts
- Day 21: Assessment + TCP server benchmark

Cover: TCP state machine, socket buffers, partial reads/writes, flow control, congestion
control, Nagle, TCP_NODELAY, SO_REUSEPORT, fd management, connection lifecycle,
zero-copy, io_uring and DPDK fundamentals.

## Week 4 — Performance Engineering (`week04-performance/`, `benchmarks/`)
- Day 22: CPU architecture and cache
- Day 23: Cache locality and false sharing
- Day 24: Memory allocation and optimization
- Day 25: Ring buffers and queue design
- Day 26: Batching and pipelining
- Day 27: Profiling and benchmarking
- Day 28: Performance assessment

Cover: cache hierarchy, cache lines, NUMA, branch prediction, alignment, lock-free basics,
perf, flamegraphs, Criterion, throughput, P50/P95/P99, tail latency, memory, methodology.

## Week 5 — Distributed Systems (`week05-distributed-systems/`)
- Day 29: CAP and consistency
- Day 30: Replication
- Day 31: Sharding
- Day 32: Consistent hashing
- Day 33: Quorum
- Day 34: Leader election and Raft
- Day 35: Distributed KV store assessment

Cover: strong/eventual consistency, linearizability, sync/async replication, partitions,
split brain, consensus, distributed clocks, WAL.

## Week 6 — Reliability and Scalability (`week06-reliability/`)
- Day 36: Heartbeats and failure detection
- Day 37: Active-standby failover
- Day 38: Load balancing
- Day 39: Retry and idempotency
- Day 40: Circuit breakers
- Day 41: Rate limiting and overload protection
- Day 42: Failure simulation and assessment

Cover: exponential backoff, jitter, retry storms, backpressure, health checks, graceful
degradation, dedup, recovery, fencing, observability.

## Week 7 — Flagship: Diameter Routing Agent (`week07-diameter-router/`)
- Day 43: Architecture and module design
- Day 44: Diameter codec
- Day 45: Peer connection management
- Day 46: Routing engine
- Day 47: Load balancing and overload protection
- Day 48: Replication and failover prototype
- Day 49: Benchmarking and documentation

Stretch targets (measure honestly): 100k msg/s, 40k concurrent sessions, P99 < 1 ms,
failover < 2 s, stable memory. Synthetic traffic and independently written code only.

## Week 8 — Interview Preparation (`week08-interviews/`)
- Day 50: Advanced Rust interview
- Day 51: Concurrency interview
- Day 52: Linux systems interview
- Day 53: Networking interview
- Day 54: Distributed systems interview
- Day 55: System design interview
- Day 56: Full technical mock

## Final Four Days
- Day 57: Repair weak areas
- Day 58: Coding and debugging assessment
- Day 59: Staff-level architecture interview
- Day 60: Final assessment and readiness report
