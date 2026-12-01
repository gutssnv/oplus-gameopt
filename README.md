# gameopt HAL (open reconstruction)

An independent Rust implementation of the OPlus gameopt AIDL HAL
`vendor.oplus.hardware.gameopt.IGameOptHalService/default` (AIDL v1).

Status: **working service skeleton**. Notifications are accepted and the
client callback is managed. The internal scene/boost decision layer and
sysfs frequency control are not implemented.

## Verified now

- Registers `vendor.oplus.hardware.gameopt.IGameOptHalService/default` with
  binder NDK.
- `notifyGameInfo` reads `type` and the JSON payload and logs them; it does not
  parse a frequency or write sysfs nodes.
- `notifySfBufferProduced` and `notifyTgpaFps` are accepted; `notifyTgpaFps`
  replies 0.
- `setCallback`/`unsetCallback` register or clear the client callback;
  `setKeyThread` is accepted.

## Layout

- `aidl/` - AIDL v1 interfaces
- `src/main.rs` - Rust binder service (binder NDK C API)
- `res/` - init rc and VINTF manifest for `vendor/odm`
- `dist/` - prebuilt service binary

## Build

Build for AArch64 with an Android NDK/clang toolchain, linking
`libbinder_ndk`, `liblog`, `libdl` and `libc`:

```sh
rustc --crate-type bin --crate-name gameopt_bin \
  -C linker=aarch64-linux-android-clang \
  -C link-arg=-lbinder_ndk -C link-arg=-llog -C link-arg=-ldl \
  -o vendor.oplus.hardware.gameopt-service src/main.rs
```

## Install paths

- `vendor/odm/bin/hw/vendor.oplus.hardware.gameopt-service`
- `vendor/odm/etc/init/vendor.oplus.hardware.gameopt-service.rc`
- `vendor/odm/etc/vintf/manifest/manifest_oplus_gameopt.xml`
