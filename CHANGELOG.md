# 0.10.10+gizmo-linux.1 (fork of 0.10.10; branch linux/camera-control, not merged into 0.10)
nokhwa-core 0.1.8+gizmo-linux.1, nokhwa-bindings-linux 0.1.3+gizmo-linux.1, nokhwa-bindings-windows 0.4.5+gizmo-linux.1. Build metadata marks the fork: crates.io already has 0.10.11 (and core 0.1.9, linux 0.1.4, windows 0.4.6) with other changes.

- `ControlValueDescription::Menu { value, default, items }` with `ControlMenuItem { value, name }`:
  a control that takes one of a list of named values. It reads as `ControlValueSetter::Integer`
  and is set with `Integer` (or `EnumValue`) of an item's value. A `match` on
  `ControlValueDescription` without a wildcard needs the new arm.
- `KsControlId` / `KsPropertySet`: the ids the Windows backend gives properties without a
  `KnownCameraControl` name, as `KnownCameraControl::Other`, with `KsControlId::control` and
  `KsControlId::for_control` and the table of named ones, `KS_NAMED_CONTROLS`. Available on
  every platform, for mapping tables and tests.
- `KnownCameraControl::from_v4l2_id` / `v4l2_id` and `V4L2_NAMED_CONTROLS`: the Linux backend's
  mapping between V4L2 ids and named controls, available on every platform.
- Linux: menu and integer menu controls (for example `auto_exposure`, `power_line_frequency`)
  are `Menu` with the driver's items, not an `IntegerRange` from minimum to maximum that included
  values the driver has no item for.
- Windows:
  - `camera_controls` lists every `IAMVideoProcAmp` property (0 to 13) and every
    `IAMCameraControl` property (0 to 19) the camera reports a range for, not only the 15 named
    ones: power line frequency (a `Menu`), auto exposure priority (on/off), roll, privacy, ...
    The relative and combined properties are left out.
  - Each property with an automatic mode is followed by an on/off control for that mode
    (`KsControlId::auto_mode`, labeled "<Name> (auto)"). Setting it to `true` puts the property
    in automatic mode, `false` in manual mode with the value the camera chose last. It is
    read-only unless the property supports both modes.
  - The flags of a control give its current mode (`Automatic` or `Manual`), read with `Get`;
    the supported modes from `GetRange` are no longer overwritten. A property without a manual
    mode is `ReadOnly`.
  - Setting a value still puts the property in manual mode.

# 0.10.0
- Split core types and traits into `nokhwa-core`
  - Now you can use `nokhwa`'s Camera types in your own packages, to e.g. create `nokhwa` extensions or use `nokhwa`'s decoders.  
- Removed support for JS Bindings
  - This is due to lack of support for non-C style enums in `wasm-bindgen`. 
  - You can still use `nokhwa` in the browser, you just can't use it from JS.
- New CameraControl API
  - Deprecated `raw_camera_control` API
- New RequestedFormat API
- Removed Network Camera 
  - Network Camera is now supported through OpenCV Camera instead.
- New Buffer API
- New PixelFormat API
- Callback Camera: Removed `Result` from the `index()` and `camera_info()` API.
- AVFoundation Improvements
- Split V4L2 into its own crate
- New Formats:
  - NV12
  - RAWRGB
  - GRAY
- Added warning about decoding on main thread reducing performance
- After a year in development, We hope it was worth the wait.

# 0.9.0
- Fixed Camera Controls for V4L2
- Disabled UVC Backend.
- Added polling and last frame to `ThreadedCamera`
- Updated the `CameraControl` related Camera APIs

# 0.8.0
- Media Foundation Access Violation fix (#13)

# 0.7.0
- Bumped some dependencies.

# 0.5.0
 - Fixed `msmf`
 - Relicensed to Apache-2.0

# 0.4.0
- Added AVFoundation, MSMF, WASM
- `.get_info()` returns a `&CameraInfo`
- Added Threaded Camera
- Added JSCamera
- Changed `new` to use `CaptureAPIBackend::Auto` by default. Old functionally still possible with `with_backend()`
- Added `query()`, which uses `CaptureAPIBackend::Auto` by default.
- Fixed/Added examples

# 0.3.2
- Bumped `ouroboros` to avoid potential UB
- [INTERNAL] Removed `Box<T>` from many internal struct fields of `UVCCaptureDevice`

# 0.3.1
- Added feature hacks to prevent gstreamer/opencv docs.rs build failure

# 0.3.0
- Added `query_devices()` to query available devices on system
- Added `GStreamer` and `OpenCV` backends
- Added `NetworkCamera`
- Added WGPU Texture and raw buffer write support
- Added `capture` example
- Removed `get_` from all APIs. 
- General documentation fixes
- General bugfixes/performance enhancements


# 0.2.0
First release
- UVC/V4L backends
- `Camera` struct for simplification
- `CaptureBackendTrait` to simplify writing backends
