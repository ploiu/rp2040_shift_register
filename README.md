# About

Adds basic support for using shift registers with the 2040 chip by raspberry pi.

Currently, only the 74HC165 is supported, but this library should be able to
easily add support for other shift registers

## Usage

```toml
rp2040-shift-register = {git = "https://github.com/ploiu/rp2040_shift_register", tag = "0.1.0"}
```

features are the name of the chips (e.g. `SR74HC165` - SR is used since rust
types can't start with a number and this _should_ be manufacturer-agnostic) you
want to use
