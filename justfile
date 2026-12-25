build-client-wasm:
    cargo build -p client --profile wasm-release --target wasm32-unknown-unknown --no-default-features

wasm-bindgen: build-client-wasm
    wasm-bindgen --target web --remove-name-section --out-dir target/web target/wasm32-unknown-unknown/wasm-release/client.wasm

wasm-opt: wasm-bindgen
    wasm-opt -Oz --enable-bulk-memory --enable-sign-ext --enable-nontrapping-float-to-int \
        --enable-reference-types --enable-multivalue --strip-producers \
        target/web/client_bg.wasm -o target/web/client_bg.wasm.tmp
    mv target/web/client_bg.wasm.tmp target/web/client_bg.wasm
