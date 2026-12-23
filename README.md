# fxdsp

Digital signal processing algorithms for effects processors, written in
`no_std` Rust. Each effect lives in its own directory under `src/`.

> **Status:** early work in progress. Only the `Mute` effect is implemented so
> far.

## Usage

```toml
[dependencies]
fxdsp = "0.1"
```

```rust
use fxdsp::Mute;

let mut mute = Mute::new();
assert_eq!(mute.process(0.5), 0.5); // pass-through

mute.set_muted(true);
assert_eq!(mute.process(0.5), 0.0); // silenced
```

## `no_std`

`fxdsp` is `#![no_std]` and performs no dynamic allocation, so it runs on
bare-metal targets (e.g. microcontrollers inside effects pedals) as well as on
desktop hosts.

## License

[MIT](LICENSE)
