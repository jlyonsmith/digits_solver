# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Overview

A Rust CLI (crate `solve_digits`, edition 2024) that finds every solution to an [NYT Digits](https://nytdigits.org) puzzle: reach a target number by combining six given numbers with `+ - * /`.

## Commands

```bash
cargo build                                            # library only
cargo run --features cli -- <target> <n1> <n2> <n3> <n4> <n5> <n6>   # e.g. cargo run --features cli -- 431 2 7 8 12 13 21
cargo clippy --features cli
cargo fmt
cargo test                                             # integration tests in tests/search.rs
```

The binary and its `clap`/`anyhow` dependencies sit behind the `cli` feature, which is off by default. A plain `cargo build` builds only the library, with `itertools` as its sole dependency.

Exactly six numbers are required (`clap` enforces `num_args = 6`), and zero is rejected.

## Architecture

The crate is a library plus a binary. `src/lib.rs` exposes the public `Op` enum and `search()`. `src/main.rs` parses arguments with `clap`, rejects zeros, calls `solve_digits::search`, and prints the solutions. `search()` is a recursive depth-first search over the current list of numbers:

- At each level it picks a pair of numbers, applies an operation, replaces the pair with the result, and recurses on the shorter list. Recursion stops when fewer than 2 numbers remain.
- `+` and `*` iterate over **combinations** of index pairs (commutative); `-` and `/` iterate over **permutations** (order matters).
- Digits rules are enforced as pruning: subtraction skips non-positive results, and division skips anything that isn't exact (`a % b != 0`).
- A branch ends as soon as an intermediate result equals the target, so a solution may use fewer than all six numbers.
- `stack` holds the `(a, Op, b)` steps of the current path and is cloned into `solutions` when a branch hits the target. Each step's result is recomputed from the `Op` when printing.

Solutions are not deduplicated: the same set of operations done in a different order (e.g. two independent steps swapped) counts as a separate solution. That is why the README's example shows near-identical solutions 137 and 138.
