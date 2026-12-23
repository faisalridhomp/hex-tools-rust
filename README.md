# hex-tools-rust

Hex encode/decode and an XOR checksum in Rust with **zero dependencies** —
library plus a CLI that reads from a file or stdin.

## Usage

```sh
printf 'Hello' | cargo run -- encode
# 48656c6c6f

printf '48656c6c6f' | cargo run -- decode
# Hello

printf 'Hello' | cargo run -- checksum
# 0x42

# file input instead of stdin
cargo run -- encode /path/to/file
cargo run -- checksum /path/to/file
```

Decoding accepts an optional `0x` prefix, upper- or lowercase digits, and
ignores ASCII whitespace, so hex copied from a wrapped terminal line works:

```sh
printf '0x48 65\n6c 6c 6f' | cargo run -- decode
# Hello
```

As a library:

```rust
assert_eq!(hex_tools_rust::encode(b"Hello"), "48656c6c6f");
assert_eq!(hex_tools_rust::decode("0x48656c6c6f").unwrap(), b"Hello");
assert_eq!(hex_tools_rust::xor_checksum(b"Hello"), 0x42);
```

## Tests

```sh
cargo test
```

5 tests: known encode/decode values, `0x`/uppercase/whitespace variants,
rejection of odd-length and non-hex input, known XOR checksums
(`"Hello" -> 0x42`, empty -> `0x00`), and a round-trip over all 256 byte values.

## Limitations

- The XOR checksum is a weak sanity check only: it cannot detect byte
  reordering or paired bit flips. Use a real hash (SHA-256 etc.) for integrity;
  this tool does not provide one.
- Input is read fully into memory — no streaming mode for very large files.
- `decode` writes raw bytes to stdout; piping binary output to a terminal is
  on you.

## License

MIT — see [LICENSE](LICENSE).
