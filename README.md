# Rust Hello

A tiny **pure-Rust** Android app that says **Hello, World!**

- UI: [Slint](https://slint.dev) (declared inline in `src/lib.rs`)
- Android host: `android.app.NativeActivity`
- Packaging: [`cargo-apk2`](https://github.com/slint-ui/cargo-apk2)
- Build: GitHub Actions (`.github/workflows/android.yml`)
- No Java or Kotlin code

## Download / install

Every push to `main` builds an arm64 APK in GitHub Actions. Download the
`rust-hello-arm64-apk` artifact from the latest workflow run, then install it:

```sh
adb install -r rust-hello.apk
```

Or install it directly from a connected device download.

## Build it yourself

Requirements: Rust, Android SDK, Android NDK r30+, JDK 17.

```sh
rustup target add aarch64-linux-android
cargo install cargo-apk2 --version 1.6.0
export ANDROID_HOME="$HOME/Android/Sdk"
export ANDROID_NDK_ROOT="$ANDROID_HOME/ndk/30.0.16248370"
cargo apk2 build --release --target aarch64-linux-android --lib
```

The APK is written under `target/release/apk/`.

## Why arm64 only?

It covers essentially every current physical Android phone and keeps CI
builds quick. Add `x86_64-linux-android` or `armv7-linux-androideabi` to
`build_targets` in `Cargo.toml` for emulators or older 32-bit devices.

## Signing

`release.keystore` is a public **demo** key (password `android`) so that CI can
produce a signed release APK. Do not use it for a real app — generate your own
key and keep it secret.

## License

The app source in this repository is available under the MIT license. Slint
itself is dual-licensed (GPLv3 / royalty-free / commercial); see
<https://slint.dev/licensing>.
