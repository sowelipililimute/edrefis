build-client-wasm:
    cargo build -p client --profile wasm-release --target wasm32-unknown-unknown --no-default-features

wasm-bindgen: build-client-wasm
    wasm-bindgen --target web --remove-name-section --out-dir target/web target/wasm32-unknown-unknown/wasm-release/client.wasm
