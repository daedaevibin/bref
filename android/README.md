# Android

Owned by Xtrios09. This directory is a skeleton: structure and rules, not a
buildable app yet.

## What lives here, and what does not

Compose widgets, navigation, and the activity lifecycle. **No cryptography.**
Every key, session and database handle lives in `../core` and is reached through
`../ffi`. If something needs the Keystore, Kotlin asks the FFI for a sealed
blob; it never sees the seed.

## Layout

```
android/
└── app/src/main/
    ├── AndroidManifest.xml
    ├── kotlin/group/verz/bref/
    │   ├── MainActivity.kt      # one activity, holds the Compose tree
    │   ├── BrevCore.kt          # thin wrapper over the UniFFI object
    │   └── ui/                  # six screens, DESIGN.md §4
    ├── jniLibs/                 # .so files, produced by cargo ndk, NOT committed
    └── res/
```

`jniLibs/` and keystores are already in `.gitignore`. Nothing generated belongs
in git.

## Build prerequisites (to pin together with the toolchain)

1. `rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android`
2. `cargo install cargo-ndk`, NDK r28 or newer — r28 is the first that links
   against 16 KB page size, which Play requires.
3. `cargo ndk -t arm64-v8a -t armeabi-v7a -t x86_64 -o app/src/main/jniLibs build --release -p bref-ffi`
4. Generate the UniFFI Kotlin bindings into `app/src/main/kotlin/`, not by hand.
5. Gradle wrapper is committed; build files are pinned by whoever owns this
   platform, so versions here are not guesses from the desktop side.

## Two manifest settings that are security, not polish

- `android:allowBackup="false"` — auto-backup would copy the encrypted database
  off the device and into a cloud account we do not control.
- `FLAG_SECURE` on the activity — otherwise the recents thumbnail caches a
  screenshot of decrypted messages. Already set in `MainActivity`.

On API 31+ the same intent needs `dataExtractionRules`; add it with the backup
rule resource when the Gradle project is generated.

## Notification of new messages

v1 has no push (DESIGN.md §8.2). The device learns about a message when a
connection exists, so an always-on connection needs a foreground service and a
visible notification. That is a product decision, tracked in §7.
