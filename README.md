# dih - The Hardest Compression Library Out There `(self claimed)`

> **"Big files? Don't worry. `dih` handles massive loads."**

`dih` (pronounced exactly how you and your immature friends are saying it right
now) is a high-performance, parallel compression library written in pure Rust.

Most compression libraries work quietly in the background.

`dih` shows up, grabs your massive payload, and **pounds it down into something
manageable**.

Fast. Efficient. Unapologetically hard.

---

# Got a Huge Payload?

Relax.

`dih` is designed to handle **large, heavy data loads** without getting tired.
While traditional compression algorithms slowly squeeze your data, `dih` attacks
the problem with **aggressive parallel chunking** and **high-speed dictionary
matching**.

We put `dih` up against the classic `.zip` format.

Test case: a **thick 1.6 MB block of repetitive logs.**

| Format   | Output Size       | Shrinkage % | Speed                                  |
| -------- | ----------------- | ----------- | -------------------------------------- |
| Raw file | `1,612,216 bytes` | 100%        | painfully large                        |
| `.zip`   | `204,883 bytes`   | 12.71%      | old-school compression                 |
| **dih**  | `308,290 bytes`   | 19.12%      | **~11 ms compress / <1 ms decompress** |

### The Verdict

`.zip` might squeeze slightly tighter…

…but **`dih` goes harder on speed**.

Instead of slowly working a single core, `dih` splits the job into **1MB chunks
and slams them across every CPU thread available.**

The result:

- blazing fast compression
- nearly instant decompression
- maximum throughput

---

# Why Use `dih`

Because sometimes you just need something **stronger than `.zip`.**

### Features

- **Custom `.dih` format**

  The `DIH1` magic header stands tall and proud. Parsing is simple and reliable.

- **LZ-style dictionary matching**

  A sliding window remembers repeated data and reuses it aggressively.

- **Canonical Huffman entropy**

  Tokens are packed tightly so no bits leak out.

- **Full parallelism**

  `dih` doesn't rely on a single thread. It **throws your entire CPU at the
  problem.**

---

# The Anatomy of `dih`

`dih` is built from several powerful modules:

- **chunking** Splits data into chunks so compression can go harder across
  multiple cores.

- **dictionary** LZ-style matching that detects repeated sequences.

- **entropy** Generates canonical Huffman codes and compresses the bitstream.

- **encoder / decoder** Handles compression and decompression of `.dih` files.

---

# CLI Usage

You can handle `dih` directly from your terminal.

For **maximum performance**, build in release mode.

```bash
# Compress a massive load
cargo run --release -- compress huge_log.txt output.dih

# Expand it back to full size
cargo run --release -- decompress output.dih restored.txt
```

---

# Benchmarks

You can run benchmarks locally:

```bash
cargo bench
```

`dih` avoids unnecessary dependencies and keeps its hot loops tight and
efficient.

No bloated abstractions.

Just **raw compression power**.

---

# Contributing

Pull requests are welcome.

Just remember:

**Don't break `dih`.**

If your `dih` stops working properly, open an issue immediately.
