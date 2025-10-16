#!/bin/bash

cargo build --target wasm32-unknown-unknown --release &&
wasm-bindgen target/wasm32-unknown-unknown/release/rustyrogue.wasm --out-dir web --no-modules --no-typescript

python -m http.server -d web 8000 