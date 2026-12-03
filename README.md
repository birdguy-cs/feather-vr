# Feather VR Engine
![Feather VR logo](assets/logo.svg)

A simple VR game engine made in the rust programming language made to be feather light.

Code is partially based on the indite example w/ some help from AI.

# Use in another project

To use my game engine in another project you first need to set up Cargo.toml you should use the example toml from the example game and then just change the game engine dep to as bellow everything else can stay the same you can just take the example game and change it to ur needs

```toml
[dependencies]
feather-vr = { git = "https://github.com/birdguy-cs/feather-vr" }
```

One little thing to note though is majority of things in the engine is owned by the engine so player and world are created and owned by the engine you have to modify them for your purpose in the game.

# Building the example

To build the example for PC you can just do
```bash
cargo build --release -p example-game
```

Before running you have to make sure that your OpenXR runtime is active, ie SteamVR, Oculus, Monado, etc.

To build the example for oculus / OpenXR you gotta have Android SDK and NDK 30 from my testing, w/ ANDROID_HOME and ANDROID_NDK_ROOT set up so the exports script will work.

You also will need to install prerequisites for Android builds which you can set up through:
```bash
curl -L -o openxr_loader.aar \
  https://repo1.maven.org/maven2/org/khronos/openxr/openxr_loader_for_android/1.1.57/openxr_loader_for_android-1.1.57.aar
mkdir -p example-game/android/libs/arm64-v8a
unzip -j openxr_loader.aar "jni/arm64-v8a/libopenxr_loader.so" -d example-game/android/libs/arm64-v8a/
rm openxr_loader.aar

rustup target add aarch64-linux-android
cargo install cargo-apk
```

The keystore in Cargo.toml pulls from ~/.android/debug.keystore you should probably use your own.

After confirming you have all requisites you can build via:
```bash
source exports
cargo apk build --release -p example-game --lib
```

After building you can install the apk however you usually will either through adb or sidequest
