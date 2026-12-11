//! A small Bevy app: one window showing one image and playing one sound, both
//! loaded at start from the asset folder.
//!
//! The asset folder is found from the executable's folder ([`asset_root`]), so
//! the same binary finds its assets under `cargo run`, in a macOS bundle, in an
//! install prefix and in the browser.

use {
    bevy::{
        asset::AssetMetaCheck,
        prelude::{
            App, AssetPlugin, AssetServer, AudioPlayer, Camera2d, Commands, DefaultPlugins,
            PluginGroup, Res, Sprite, Startup, Window, WindowPlugin, default,
        },
    },
    std::{
        env::current_exe,
        path::{Path, PathBuf},
    },
};

/// The crate's name: the window's `name`, which is its X11 class and Wayland
/// app id, and the folder under `share/` an install prefix keeps the assets in.
pub const NAME: &str = env!("CARGO_PKG_NAME");

/// The image shown at start, under the asset folder.
pub const IMAGE: &str = "image.png";

/// The sound played at start, under the asset folder.
pub const SOUND: &str = "sound.ogg";

/// The asset folder for an executable in `exe_dir`, relative to that folder:
///
/// - in a macOS bundle (`<Title>.app/Contents/MacOS`), `../Resources/assets`;
/// - in an install prefix's `bin`, `../share/<name>/assets`;
/// - anywhere else, `assets`, Bevy's default, which `cargo run` and
///   `cargo test` resolve under the crate's folder and the browser under the
///   page.
#[must_use]
pub fn asset_root(exe_dir: &Path) -> PathBuf {
    if exe_dir.ends_with("Contents/MacOS") {
        PathBuf::from("../Resources/assets")
    }
    else if exe_dir.file_name().is_some_and(|name| name == "bin") {
        Path::new("../share").join(NAME).join("assets")
    }
    else {
        PathBuf::from("assets")
    }
}

/// The asset settings: the folder [`asset_root`] gives for this executable,
/// and no `.meta` files looked up.
#[must_use]
pub fn asset_plugin() -> AssetPlugin {
    let exe_dir = current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(Path::to_path_buf))
        .unwrap_or_default();

    AssetPlugin {
        file_path: asset_root(&exe_dir).to_string_lossy().into_owned(),
        meta_check: AssetMetaCheck::Never,
        ..default()
    }
}

/// The primary window, named [`NAME`]; in the browser it draws into the
/// page's `#bevy` canvas.
#[must_use]
pub fn window() -> Window {
    Window {
        title: "Fixture Game".to_owned(),
        name: Some(NAME.to_owned()),
        canvas: Some("#bevy".to_owned()),
        fit_canvas_to_parent: true,
        prevent_default_event_handling: true,
        ..default()
    }
}

/// The windowed app, ready to run.
pub fn app() -> App {
    let mut app = App::new();

    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(window()),
                ..default()
            })
            .set(asset_plugin()),
    )
    .add_systems(Startup, start);

    app
}

/// Show the image and play the sound. A missing asset is logged at Bevy's
/// `ERROR` level.
fn start(mut commands: Commands, assets: Res<AssetServer>) {
    commands.spawn(Camera2d);
    commands.spawn(Sprite::from_image(assets.load(IMAGE)));
    commands.spawn(AudioPlayer::new(assets.load(SOUND)));
}

#[cfg(test)]
mod tests {
    use {
        super::{NAME, asset_root},
        std::path::{Path, PathBuf},
    };

    #[test]
    fn find_assets_from_the_executables_folder() {
        assert_eq!(
            asset_root(Path::new("/Applications/Fixture Game.app/Contents/MacOS")),
            PathBuf::from("../Resources/assets"),
            "a macOS bundle keeps its assets in Contents/Resources"
        );
        assert_eq!(
            asset_root(Path::new("/home/player/.local/bin")),
            Path::new("../share").join(NAME).join("assets"),
            "an install prefix keeps its assets in share/<name>"
        );
        assert_eq!(
            asset_root(Path::new("/work/target/bevy-dev")),
            PathBuf::from("assets"),
            "anywhere else the assets are Bevy's default folder"
        );
        assert_eq!(
            asset_root(Path::new("/work/MacOS")),
            PathBuf::from("assets"),
            "a folder named MacOS outside a bundle is not a bundle"
        );
    }
}
