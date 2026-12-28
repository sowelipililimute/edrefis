build-client-wasm:
    cargo build --locked -p client --profile wasm-release --target wasm32-unknown-unknown --no-default-features

wasm-bindgen: build-client-wasm
    rm -f target/web/client.js.br target/web/client_bg.wasm.br
    wasm-bindgen --target web --remove-name-section --out-dir target/web target/wasm32-unknown-unknown/wasm-release/client.wasm

wasm-opt: wasm-bindgen
    wasm-opt -Oz --enable-bulk-memory --enable-sign-ext --enable-nontrapping-float-to-int \
        --enable-reference-types --enable-multivalue --strip-producers \
        target/web/client_bg.wasm -o target/web/client_bg.wasm.tmp
    mv target/web/client_bg.wasm.tmp target/web/client_bg.wasm

web-index: wasm-opt
    #!/usr/bin/env sh
    set -eu
    version=$(shasum -a 256 target/web/client.js target/web/client_bg.wasm | shasum -a 256 | cut -c1-16)
    sed "s/__BUILD_ID__/$version/g" client/index.html > target/web/index.html.tmp
    mv target/web/index.html.tmp target/web/index.html

web-brotli: web-index
    brotli -q 11 target/web/client.js target/web/client_bg.wasm

web-assets:
    bash .github/package-client-assets.sh target/web

web-deploy destination="ilo-weka:/srv/edrefis/": web-brotli web-assets
    rsync -aP --exclude='*.d.ts' target/web/ {{quote(destination)}}
