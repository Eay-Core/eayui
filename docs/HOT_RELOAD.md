# Hot reload for `view` code

Research for #228, December 2026. No engine code came out of it.

## Recommendation

Go ahead, in this order:

1. **Restart and restore state.** Let an app save its state as text and get it back at startup, and add a small watcher that rebuilds and restarts. It handles every kind of change, works the same on all platforms, and needs no `unsafe`. Follow-up: #262.
2. **Look at `subsecond` again when it leaves its experimental stage** and can patch more than the crate with `main`. It is the only option that keeps a running app alive on the web.

Do not ship the library reload prototype below. It is the fastest option tested, but it asks too much of an app's project layout for about half a second.

## Measurements

`examples/counter`, count at 3, one label and one width changed in `view`. Time from writing the file to the first frame with the change.

| | Build | Change visible | Count kept |
| --- | --- | --- | --- |
| Normal rebuild and restart | 0.9 s | 1.7–1.8 s | no |
| Reload `view` as a library | 0.6–0.9 s | 0.9–1.2 s | yes |

Apple M-series Mac with 8 cores and 8 GB, debug build, warm cache. The machine was busy with other work, so read these as a comparison, not as best cases. The first build after a change of target took 2–12 s and is left out. Larger apps were not measured.

## Options

### Reload the view as a library (prototype)

The app crate was split in two: a library with the state, `Msg` and `view`, and a small program that owns the state and looks `view` up again when the library file changes.

```rust
#[unsafe(no_mangle)]
pub fn hot_view(app: &CounterApp, arena: &mut UiArena, theme: &EayTheme) -> NodeId { .. }
```

What worked: three reloads in a row kept the count, and messages created by the new code were readable by the old program. When the size of the app struct changed, a check caught it and asked for a restart instead of reading the wrong memory.

What it needs:

- **One shared copy of eayui.** `message.rs` keeps staged messages in a thread-local. If the program and the library each linked their own copy, clicks would be lost (from reading the code). The prototype builds eayui as a `dylib` with `-C prefer-dynamic`.
- **A split crate** for every app, and a new file name for each version, because the loader caches by path.
- **`unsafe`**, and a layout check that only compares sizes. Swapping two fields of the same type passes the check and gives wrong values.
- **Libraries are never unloaded**, because messages and text from them may still be in use.

### Patch the running program (`subsecond`)

Not tested; this is from its documentation (0.7). It redirects calls to newly built functions, without unloading anything. It fits eayui well: the runner would call `view` through it and redraw after a patch.

- It needs the `dx` command line tool to build and send patches, and hot patching is still marked experimental.
- Only the crate with `main` is patched. Changes in a component crate of the same app are ignored.
- Thread-locals of the patched crate reset, and changes to struct layout are not supported.
- It is only active in debug builds.

### Reload literals and theme values

Not built. `ui!` could read colours, sizes and texts from the changed source file. It would be close to instant, but only for literals: a new widget or condition still needs a build. Theme values can be reloaded today without new engine code: load the theme with `EayTheme::from_toml_str` (feature `theme-file`) and dispatch a message when the file changes.

### Restart and restore state

The time is that of the normal rebuild. Saving and restoring adds almost nothing for state of normal size. Text typed into uncontrolled fields, scroll positions and focus live in the arena and would be lost at first.

## Platforms

| | Windows | macOS | Linux | Web |
| --- | --- | --- | --- | --- |
| Library reload | Expected to work; the library must be copied before loading, because a loaded file is locked | Tested | Expected to work | Cannot work: `wasm32-unknown-unknown` has no dynamic loading |
| `subsecond` | Listed as supported | Listed as supported | Listed as supported | Listed as supported |
| Literals | Yes | Yes | Yes | Yes, with a server that sends the new values |
| Restart and restore | Yes | Yes | Yes | Yes, as a page reload with the state in `sessionStorage` |

Only macOS was tested.

## When the app struct or `Msg` changes

- **Library reload:** the old state cannot be used. A size change is caught; a change that keeps the size is not.
- **`subsecond`:** not supported; frameworks that use it throw the old state away.
- **Restart and restore:** nothing special. State is read from text, so new fields take their default and removed ones are ignored.

## Release builds

None of this is in the repository, so release builds are unchanged. The follow-up must stay behind a feature that is off by default, like `devtools`.
