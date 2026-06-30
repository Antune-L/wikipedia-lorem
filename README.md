# wikipedia-lorem

Realistic placeholder text from a random Wikipedia article, straight to your terminal.

Written in Rust.

## Setup

```bash
cargo build --release        # binary at target/release/lorem
cargo install --path .       # or install `lorem` onto your PATH
```

## Usage

```bash
lorem                        # random English article to stdout
lorem --lang fr              # random French article
lorem > out.txt              # pipe to a file (stdout stays clean)
lorem --copy                 # also copy to clipboard (-c works too)
lorem --animals              # random article from a random animal category
```

During development you can run without installing:

```bash
cargo run --release -- --animals --copy
```

- Text goes to **stdout**; status/errors go to **stderr**, so pipes stay clean.
- `--copy` uses `pbcopy` (macOS) / `xclip` (Linux) / `clip` (Windows). If none is
  available, the text still prints and a warning is written to stderr.
- `--animals` picks one category at random from a fixed list (mammals, birds,
  reptiles, amphibians, fish, insects, arachnids, crustaceans) and returns a
  random article from it.
- On a network error: `Error: could not fetch article` on stderr, exit code 1.
