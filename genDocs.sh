#! /usr/bin/bash
cargo doc --no-deps
rm -rf ./doc
mv ./target/doc .
