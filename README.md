# ctrlc

simple tool that sends its input to clipboard

## Build

Make sure you have Rust and Cargo installed. If not, install them via [rustup](https://rustup.rs/):

```bash
curl https://sh.rustup.rs -sSf | sh
```

Build the tool
```bash
cargo build --release
```
the compiled binary will be located in `./target/release/ctrlc`

## Run
```bash
cargo run -- [arguments]
```
or run the compiled binary
```bash
./target/release/ctrlc --help
```

## Install 
```bash
cargo install --path . 
```
Make sure you have cargo local path in your PATH
```bash
export PATH="$HOME/.cargo/bin:$PATH"
```

## Usage

![Example](assets/demo.gif)


