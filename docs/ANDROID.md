# Running on Android

`eayui` apps run on Android 8.0 (API 26) and later from the same code as desktop and web. This guide builds `examples/minimal`.

> **Status:** tested in the emulator (Android 17) with Gboard and a physical keyboard. TalkBack finds controls by touch there, and a double-tap activates them. Not tested yet: a real phone, Vulkan (the emulator uses OpenGL ES), and keyboards that compose text such as Japanese or Chinese.

## Set up

Install Android Studio, and in its SDK Manager an Android SDK platform and the **NDK**. Then:

```bash
rustup target add aarch64-linux-android
```

Gradle needs a JDK, version 17 or later. Android Studio brings one: `export JAVA_HOME="/Applications/Android Studio.app/Contents/jbr/Contents/Home"` on a Mac.

## Build and run

```bash
examples/minimal/android/build.sh             # or: build.sh --release

# With a phone (USB debugging on) or an emulator connected:
adb install -r examples/minimal/android/build/outputs/apk/debug/eayui-minimal-debug.apk
adb shell am start -n dev.eayui.minimal/com.google.androidgamesdk.GameActivity
adb logcat -s RustStdoutStderr
```

The script finds the SDK in `~/Library/Android/sdk`. Set `ANDROID_HOME` if yours is elsewhere. It builds for 64-bit ARM, which covers current phones and the emulator on Apple silicon.

## Your own app

Copy `examples/minimal/android` next to your crate, and then:

1. Make the app a library, because Android loads it as one, and start it from `android_main`:

   ```rust,ignore
   #[cfg(target_os = "android")]
   #[unsafe(no_mangle)]
   fn android_main(android: winit::platform::android::activity::AndroidApp) {
       eayui_core::run_android_app(android, MyApp::new())
   }
   ```

2. Set the crate name in `build.sh`, the library name (`android.app.lib_name`) and label in `AndroidManifest.xml`, and `applicationId` in `build.gradle.kts`.
3. Keep `GameActivity` as the activity, or a subclass of it. The keyboard and TalkBack support need it.
4. Keep `configChanges` and `enableOnBackInvokedCallback="false"` in the manifest. Without the first, rotating the phone restarts the app. Without the second, Android stops sending Back to the app once you target API 36.

## What your app has to do

- **Safe area.** `arena.safe_area` is the space covered by the system bars, a camera cutout and the open keyboard. `AppShell` already stays out of it. Without `AppShell`, add it as padding to your root node.
- **Saving.** The system may end an app in the background without a word. With an `EayApp::state_id`, eayui saves what `save_state` returns and the parts that call `UiArena::keep_state` in time. Save anything else in `EayApp::on_phase_changed` at `AppPhase::Background`, directly and not on another thread.
- **Back.** Return `true` from `EayApp::on_back` after using it, for example to go to the previous page. Otherwise the app goes to the background. An open modal closes by itself.
- **Text fields.** Use built-in fields (`TextInput(.., field_id: ..)`, or fields that keep their own state). Focusing one opens the keyboard. Fields that the app edits itself through `on_text_input` do not open it.
- **Scrolling.** Put the page in a scroll container (`scroll_y`), so that it can move when the keyboard covers half of the screen. The focused field scrolls into view.
- **Navigation.** Below 768 px `AppShell` hides the sidebar. Use `compact_drawer` and `Navbar::on_toggle_sidebar`, as the minimal example does.

## Known limits

- Text being composed is not underlined, and the app sees it in `on_field_change` before it is final.
- TalkBack was tried on form fields, buttons and switches only, not on open menus or drawers.
- There is no edit menu, but the keyboard's own clipboard can paste.
- When Android ends the activity, the process ends too. Save what must survive when `on_field_change` or `update` runs.
- File dialogs and extra windows are not available.
