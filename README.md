# TikTok LIVE provider

Build the executable from this source checkout.

```sh
cargo build --release --locked --bin tiktools-provider-tiktok
```

The generated executable and the provider manifest form a TikTools LIVE provider package.
This source export carries the provider SDK and TLS helper as local Cargo dependencies.

Originally exported from [TikTools-app at d071221](https://github.com/RemakeLive/TikTools-app/tree/d07122117f4e3a9057858780e5d13d1af2b36e6a/providers/tiktok) with the Signer source moved to RemakeLive. Run `cargo test --locked` before packaging.
