# GitHub Actions: native Android alpha

The workflow at .github/workflows/sts-android.yml mirrors the tested development pattern
of There Is No Tomorrow, but builds native Rust instead of a WebView.

1. Push game changes to dev/roguelite-core (the corrected gameplay branch). The workflow checks and builds desktop Rust
   and runs simulation unit tests.
2. The Android job installs SDK 35, NDK 28.2.13676358, JDK 17, Rust 1.95.0 and a pinned
   source revision of hoklims/cargo-quad-apk (a third-party compatibility fork of the
   Macroquad packager), then builds ARM64 and ARMv7 from the same generated Cargo.lock.
3. The APK is aligned, signed and verified; package ID, minimum SDK, launcher and both ELF
   payloads are checked. Successful development builds are downloadable under the Actions
   run's STS-Android-Alpha-APK artifact (ZIP containing the APK and verification data).
4. Only a successful push to main publishes a GitHub prerelease with a direct APK file and
   SHA-256 checksum. Never merge just to obtain a release if tests fail.

Run 49069531158 passed gameplay tests and desktop compilation but failed before native
compilation because the legacy Docker image lacked android-29/android.jar. The new
workflow explicitly installs its SDK and NDK; the packager source revision is pinned
at bdb61325ce1aecf09ed8969690f53c86c846c118. This replacement is experimental until the
retry passes. After a green build retain Cargo.lock. Compile SDK 35 and target API 29
are for sideload testing, not Play Store publication.
API 23 minimum; actual OS/device compatibility has not been verified. Modern Android
distribution requirements (including 16 KiB runtime compatibility) require separate device validation. APK ZIP alignment is checked at 16 KiB.

## Signing
A default ephemeral testing key is generated inside the runner. Uninstalling may
be necessary when moving to another build. To support in-place testing updates, the
owner may supply a dedicated persistent STS signing key via repository Actions secrets:
STS_KEYSTORE_B64, STS_STORE_PASSWORD, STS_KEY_ALIAS, STS_KEY_PASSWORD.
No secrets are committed. Do not reuse the key of another app.

## Physical QA (not automated)
Install the APK on a physical phone, enter landscape, try character selection, simultaneous movement and dash/ultimate, automatic attacks, XP collection,
paused upgrade choice, boss telegraph, death/restart, background/resume and orientation.
Measure frame timing with a sustained play session. Debug shapes are not production art.
Official build reference: https://macroquad.rs/articles/android/
