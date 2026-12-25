# Running on iOS

`eayui` apps run on iPhone and iPad from the same code as desktop and web. This guide builds `examples/minimal`. You need a Mac with Xcode.

## Simulator

```bash
rustup target add aarch64-apple-ios-sim
cargo build -p eayui-minimal --target aarch64-apple-ios-sim

# An iOS app is a folder with the binary and an Info.plist.
APP=target/ios/eayui-minimal.app
mkdir -p $APP
cp examples/minimal/ios/Info.plist target/aarch64-apple-ios-sim/debug/eayui-minimal $APP/

# Start a simulator first: open -a Simulator
xcrun simctl install booted $APP
xcrun simctl launch --console-pty booted dev.eayui.minimal
```

On an Intel Mac, use the target `x86_64-apple-ios`.

## Device

Apple requires a signature with a provisioning profile, which Xcode creates for a free or paid account:

1. In Xcode, create an empty iOS app with your own bundle identifier, choose your team, and run it once on the phone. This creates the profile.
2. Set the same identifier as `CFBundleIdentifier` in the `Info.plist`.
3. Build and package for the device, then sign and install:

```bash
rustup target add aarch64-apple-ios
cargo build --release -p eayui-minimal --target aarch64-apple-ios
APP=target/ios-device/eayui-minimal.app
mkdir -p $APP
cp examples/minimal/ios/Info.plist target/aarch64-apple-ios/release/eayui-minimal $APP/

# Profiles are in ~/Library/Developer/Xcode/UserData/Provisioning Profiles
cp "<your profile>.mobileprovision" $APP/embedded.mobileprovision
security cms -D -i $APP/embedded.mobileprovision > /tmp/profile.plist
plutil -extract Entitlements xml1 -o /tmp/entitlements.plist /tmp/profile.plist
codesign --force --sign "Apple Development" --entitlements /tmp/entitlements.plist $APP

xcrun devicectl list devices
xcrun devicectl device install app --device <device id> $APP
```

The device steps have not been tried on a real iPhone yet (#125).

## What your app has to do

- **Safe area.** `arena.safe_area` is the space covered by the notch, the home indicator and the open keyboard. `AppShell` already stays out of it. Without `AppShell`, add it as padding to your root node.
- **Text fields.** Use built-in fields (`TextInput(.., field_id: ..)`, or fields that keep their own state). Focusing one opens the keyboard. Fields that the app edits itself through `on_text_input` do not open it.
- **Scrolling.** Put the page in a scroll container (`scroll_y`), so that it can move when the keyboard covers half of the screen. The focused field scrolls into view.
- **Saving.** The system may end an app in the background without a word. With an `EayApp::state_id`, eayui saves what `save_state` returns and the parts that call `UiArena::keep_state` in time. Save anything else in `EayApp::on_phase_changed` at `AppPhase::Background`, directly and not on another thread.
- **Navigation.** Below 768 px `AppShell` hides the sidebar. Use `compact_drawer` and `Navbar::on_toggle_sidebar`, as the minimal example does.

## Known limits

- Chinese text needs a font from the app (`EayApp::register_fonts`): the only Chinese font in iOS uses a format the text engine cannot read. Japanese, Korean and Thai work.
- There is no edit menu, so text cannot be pasted by touch. `on_copy` and copy buttons do reach the iOS clipboard.
- The keyboard has no autocorrection, and a hardware keyboard only types text: arrows and shortcuts do not reach the app.
- File dialogs and extra windows are not available.
