1. Upon running the application, the code will check that the zip files are older than 24 hours. If so, it should than rename `companyfacts.zip` to `old.companyfacts.zip` and download the new one using the `handler_api_sec.rs`

*Please avoid extracting the zips to the physical drive as this will take up a lot of disk space*

2. After downloading the zips, the handler `companyfacts_handler.rs` should have a function called `process_companyfacts` that opens the `companyfacts.zip` file and `old.companyfacts.zip` and compare each file to see if they have updated or not. If they have, it should update the database with the new information.

3. It should also do the same for `submissions.zip`

## How to Run

### Regular Run

cargo run --release

### Immediate Run

`cargo run --release`
`cargo run --release -- --skip-run-immediately`

## Formatting

This repo's style (tabs, braces on their own line, two blank lines between definitions) is set in `rustfmt.toml`. Some
of those options only work on nightly rustfmt, so always format with nightly.

Install nightly rustfmt once:

```sh
rustup toolchain install nightly --profile minimal -c rustfmt
```

Check what would change without touching any files:

```sh
cargo +nightly fmt --check
```

Format the code:

```sh
cargo +nightly fmt
```

*Don't run plain `cargo fmt`. Stable rustfmt ignores the nightly options and reformats the code into a different style.*

Every file must end with a trailing newline. rustfmt handles this for `.rs` files, and `.editorconfig` tells your
editor to do the same for every other file.
