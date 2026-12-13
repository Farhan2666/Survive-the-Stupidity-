# GitHub Actions: native Android alpha

The workflow at .github/workflows/sts-android.yml mirrors the tested development pattern
of There Is No Tomorrow, but builds native Rust instead of a WebView.

1. Push game changes to dev/rust-foundation. The workflow checks and builds desktop Rust
   and runs simulation unit tests.
2. The Android job uses the Macroquad project's documented notfl3/cargo-apk image to build
   an optimized native APK for ARM64 and ARMv7 using the same generated Cargo.lock.
3. The APK is aligned, signed and verified; package ID, minimum SDK, launcher and both ELF
   payloads are checked. Successful development builds are downloadable under the Actions
   run's STS-Android-Alpha-APK artifact (ZIP containing the APK and verification data).
4. Only a successful push to main publishes a GitHub prerelease with a direct APK file and
   SHA-256 checksum. Never merge just to obtain a release if tests fail.

The first build is experimental. The upstream Docker image is not yet pinned and its
embedded Cargo/SDK/NDK version may need to be updated if the lockfile or dependencies
are incompatible. After a green build, retain the lockfile and pin the tested image
digest. The current API 29 target is for sideload testing, not Play Store publication.
API 23 minimum; actual OS/device compatibility has not been verified. Modern Android
distribution requirements (including 16 KiB alignment) require separate validation.

## Signing
A default ephemeral testing key is generated inside the runner. Uninstalling may
be necessary when moving to another build. To support in-place testing updates, the
owner may supply a dedicated persistent STS signing key via repository Actions secrets:
STS_KEYSTORE_B64, STS_STORE_PASSWORD, STS_KEY_ALIAS, STS_KEY_PASSWORD.
No secrets are committed. Do not reuse the key of another app.

## Physical QA (not automated)
Install the APK on a physical phone, enter landscape, try multi-touch while running,
attack, skill, heal, boss wave, death/restart, background/resume and orientation.
Measure frame timing with a sustained play session. Debug shapes are not production art.
Official build reference: https://macroquad.rs/articles/android/
