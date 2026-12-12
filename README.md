# bezotcorp-binary

**English** · [Français](i18n/fr/README.md)

Binary persistence for Serde-compatible types with schema identifiers, versioned headers, and checksum verification.

## Installation

```toml
[dependencies]
bezotcorp-binary = "0.1.0"
```

## Example

```rust
use bezotcorp_binary::{BinaryDecode, BinaryEncode};

let mut bytes = Vec::new();

42_u32.encode_binary(&mut bytes).unwrap();

let value = u32::decode_binary(&bytes).unwrap();

assert_eq!(value, 42);
```

## File persistence

Use `write_binary` and `read_binary` with `BinaryOptions`
to persist values in a binary container.

The example above demonstrates payload encoding and decoding.

## Container format

The version 1 container starts with a 32-byte header.

| Field             |    Size |
| ----------------- | ------: |
| Magic identifier  | 4 bytes |
| Container version | 2 bytes |
| Reserved flags    | 2 bytes |
| Schema identifier | 8 bytes |
| Payload length    | 8 bytes |
| Checksum          | 8 bytes |

The encoded payload follows the header.

## Schema management

Change the schema identifier when introducing incompatible
changes to the persisted data structure.

The checksum detects accidental corruption. It provides
no cryptographic authentication.

## Error handling

`BinaryError` distinguishes I/O failures, corruption,
incompatible formats, encoding errors, and decoding errors.

## License

[Apache-2.0](LICENSE)
