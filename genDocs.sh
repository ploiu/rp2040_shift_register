#! /usr/bin/bash
cargo doc --no-deps
rm -rf ./docs
mv ./target/doc ./docs
echo '<!DOCTYPE html><html><head><meta http-equiv="Refresh" content="0; url=./rp2040_shift_register/index.html"></head></html>' > ./docs/index.html
