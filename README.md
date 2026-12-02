# Advent of Code 2026

My solutions to [Advent of Code 2026](https://adventofcode.com/2026) in Rust.

## Layout

```
aoc-2026/
├── inputs/              # puzzle inputs (gitignored)
│   └── day01.txt
└── src/
    ├── lib.rs           # shared helpers
    └── bin/
        └── day01.rs     # part1, part2, main, example test
```

Each day is its own program in `src/bin/`. Code that a second day needs goes
in `src/lib.rs` and is used with `use aoc_2026::*;`.

## Run

```sh
cargo run --release --bin day01   # solve
cargo test --bin day01            # check against the puzzle's example
cargo clippy                      # lint
```

## Start a new day

1. Copy the template: `cp src/bin/day01.rs src/bin/day02.rs`
2. In the new file, change `day01.txt` to `day02.txt`.
3. Download the input (below) into `inputs/day02.txt`.
4. Paste the puzzle's example and answer into the test.
5. `cargo test --bin day02`, then `cargo run --release --bin day02`.

## Download inputs

Inputs differ per account, so downloading needs your AoC `session` cookie.

### Save the cookie (once, and again when it expires after ~a month)

1. Log in at https://adventofcode.com and open DevTools (cmd+option+i).
2. **Application** (Chrome) or **Storage** (Safari/Firefox) → **Cookies** →
   `https://adventofcode.com`.
3. Copy the **Value** of the `session` cookie (the long hex string, without
   `session=`).
4. Save it outside this repo:

   ```sh
   mkdir -p ~/.config/aoc
   pbpaste | tr -d '[:space:]' > ~/.config/aoc/session
   chmod 600 ~/.config/aoc/session
   wc -c ~/.config/aoc/session   # should be 128 or more, not 0
   ```

The cookie is a login for your AoC account: never commit it.

### Download a day

From the project root:

```sh
curl -sSf -b "session=$(cat ~/.config/aoc/session)" \
  https://adventofcode.com/2026/day/1/input -o inputs/day01.txt
head -3 inputs/day01.txt   # should be puzzle data
```

- Download each input once: it never changes.
- `inputs/` is gitignored. The AoC creator asks that inputs aren't published.

### Troubleshooting

| Problem | Cause | Fix |
| --- | --- | --- |
| `cat: ~/.config/aoc/session: No such file or directory` | Cookie not saved yet | Do "Save the cookie" above |
| `curl: (56) ... error: 400` | Empty, wrong or expired cookie | Copy a fresh `session` value and save it again |
| File says "Please log in to get your puzzle input" | Downloaded without a cookie | Download again with `-b` as above |
| `cargo: command not found` | Shell opened before Rust was installed | Open a new tab or `source ~/.zshrc` |
