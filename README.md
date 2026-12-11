# forge-bevy-fixture

A scratch repository for proving [forge](https://github.com/noosphere-works/forge)'s
recipes and release jobs for Bevy apps. It holds only what forge reads, kept
small:

- `crate/game`: a Bevy app. It opens a window showing one image and playing
  one sound, and finds its `assets/` from its executable's folder, so the same
  binary works under `cargo run`, in a macOS bundle, in an install prefix and
  in the browser (`web/index.html`). Its features are `dev` (on by default),
  `dynamic_linking` and `remote`; `game_server` is the game without a window,
  serving the Bevy Remote Protocol. One test needs no GPU; one draws.
- `crate/tool`: a command-line tool.
- `crate/panel`: a minimal gpui app.
- `flake.nix`: the workspace through forge's `rust.workspace`, the three
  pieces through `rust.bevy`, `rust.cli` and `rust.desktop`, and a dev shell
  with the window libraries, the locked `wasm-bindgen` and
  `static-web-server`.
- `.github/workflows/release.yml`: calls forge's release workflow at its
  `main` branch.
- `.github/workflows/linux-dev.yml`: on every push, the Bevy app's
  development path on Linux in the dev shell: the window build, clippy for
  the web and release configurations, the tests (drawing on Mesa's
  lavapipe), the server, the window under Xvfb, and the web build served.

Nothing here is meant to be used; it exists to be built and released.
