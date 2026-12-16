# TikTok LIVE provider

Build the executable from this source checkout.

```sh
cargo build --release --locked --bin tiktools-provider-tiktok
```

The generated executable and the provider manifest form a TikTools LIVE provider package.
The provider pins the [common LIVE SDK](https://github.com/RemakeLive/tiktools-provider-sdk) and carries a local TLS helper.

Originally exported from [TikTools-app at d071221](https://github.com/RemakeLive/TikTools-app/tree/d07122117f4e3a9057858780e5d13d1af2b36e6a/providers/tiktok) with the Signer source moved to RemakeLive. Run `cargo test --locked` before packaging.

The embedded Signer requires its compiled SHA-256 digest for files, cached bundles and downloads. A configured URL can mirror the same bytes. An additional operator digest cannot change the compiled pin. Rotating the bundle requires updating Signer and rebuilding this provider.
