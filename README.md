# Advent of Code 2026 🎄 (Rust)

My solutions for [Advent of Code 2026](https://adventofcode.com/2026), written in Rust.

## Project layout

```
advent-of-code-2026/
├── Cargo.toml
├── src/
│   └── bin/
│       ├── day01.rs        # one binary per day
│       └── ...
└── inputs/                 # personal puzzle inputs
    └── day01.txt
```

Each day is its own binary in `src/bin/`, so it can be run and tested independently.

## Running a day

Put your puzzle input in `inputs/` as `dayNN.txt`, then run:

```sh
cargo run --bin day01
```

## Puzzle inputs

Puzzle inputs are personal and are not included in this repository, as requested by
the Advent of Code creators. The `inputs/` folder is kept in the repo, but its contents
are ignored by `.gitignore`, so your input files stay on your machine.

## Browsing earlier states

Each finished day is tagged, so you can jump back to it:

```sh
git tag -l                # list tags
git checkout day01        # view day 1 as it was (detached HEAD)
git switch main           # return to the latest work
```

## Requirements

- [Rust](https://www.rust-lang.org/tools/install) (edition 2024, so a recent stable toolchain)

## Progress

| Day | Stars | Tag   |
|-----|-------|-------|
| 01  | ⭐⭐   | `day01` |
