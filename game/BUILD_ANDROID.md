# GitHub Actions: native Android alpha

The workflow at .github/workflows/sts-android.yml mirrors the tested development pattern
of There Is No Tomorrow, but builds native Rust instead of a WebView.

1. Push game changes to dev/roguelite-core (the corrected gameplay branch). The workflow checks and builds desktop Rust
   and runs simulation unit tests.
2. The Android job installs SDK 35, NDK 28.2.13676358, JDK 17, Rust 1.95.0 and a pinned
   source revision of hoklims/cargo-quad-apk (a third-party compatibility fork of the
   Macroquad packager), then builds ARM64 and ARMv7 from the same generated Cargo.lock.
3. The APK is aligned, signed and verified; package ID, minimum SDK, launcher and both ELF
   payloads are checked. Successful development builds are downloadable under the Actions run's
   STS-Android-Alpha-APK artifact when using persistent signing, or
   STS-Android-INTERNAL-TEST-APK when using an ephemeral development key.
4. Only a successful, persistently signed push to main publishes a GitHub prerelease with a direct APK file and
   SHA-256 checksum. Never merge just to obtain a release if tests fail.

Run 49069531158 passed gameplay tests and desktop compilation but failed before native
compilation because the legacy Docker image lacked android-29/android.jar. The new
workflow explicitly installs its SDK and NDK; the packager source revision is pinned
at bdb61325ce1aecf09ed8969690f53c86c846c118. This replacement is experimental until the
retry passes. After a green build retain Cargo.lock. Compile SDK 35 and target API 34 are for sideload testing, not Play Store publication. Target 34 matches the existing TINT wrapper; upgrading further requires native fullscreen and touch compatibility tests. API 29 is not by itself proof of a Play Protect block.
API 23 minimum; actual OS/device compatibility has not been verified. Modern Android
distribution requirements (including 16 KiB runtime compatibility) require separate device validation. APK ZIP alignment is checked at 16 KiB.

## Signing
Development branches may build a clearly labeled INTERNAL-TEST APK with an ephemeral runner-only key if all signing secrets are absent. Never publish or distribute this as a release; main requires persistent signing. A partially configured key fails closed. For stable builds and upgrades the owner must supply a dedicated persistent STS signing key via Settings > Secrets and variables > Actions > New repository secret:

- `STS_KEYSTORE_B64`: base64 of the owner's private keystore file (not the public certificate).
- `STS_STORE_PASSWORD`, `STS_KEY_ALIAS`, `STS_KEY_PASSWORD`: matching keystore credentials.

Generate the key once on a trusted owner-controlled machine, or reuse the existing dedicated STS key if one exists. Example (interactive password prompts; never commit or paste passwords/private keys into chat):

```sh
keytool -genkeypair -v -keystore sts-release.p12 -storetype PKCS12 -alias sts-release -keyalg RSA -keysize 2048 -validity 10000
```

Keep encrypted offline backups and upload the encoded keystore/credentials only via GitHub's secrets UI. Do not reuse the key of another app or store private keys in Git, build artifacts, caches or logs. Existing installations signed by a lost ephemeral key cannot be upgraded in place; back up saves where possible before switching to the owner's permanent key. Never rotate keys merely to avoid detection.

CI records the certificate fingerprint, signing mode, commit, checksum, manifest and requested permissions. The offline game currently requires zero Android permissions; future additions require an explicit policy review. CI requires v2/v3 signing and checks the final manifest (non-debuggable, cleartext denied, no extra components). A valid signature does not establish that an APK is free of malware or accepted by Play Protect. If Play Protect blocks an audited APK, capture the exact warning, APK SHA-256, certificate digest and source commit, review the dependency/packager code, and use the official appeal process at https://support.google.com/android/answer/2812853. Keep Play Protect enabled.

## Physical QA (not automated)
Install the APK on a physical phone, enter landscape, try character selection, simultaneous movement and dash/ultimate, automatic attacks, XP collection,
paused upgrade choice, boss telegraph, death/restart, background/resume and orientation.
Measure frame timing with a sustained play session. Debug shapes are not production art.
Official build reference: https://macroquad.rs/articles/android/

## Versioning
Update `[package].version` and `[package.metadata.android].version_code` / `version_name` in Cargo.toml together. CI validates the alpha version relationship and derives the APK filename, expected aapt version identity, build provenance and (stable main only) prerelease tag/title from that metadata. Do not hardcode the old version in CI or weaken the identity check.
