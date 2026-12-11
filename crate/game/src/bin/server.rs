//! The game without a window, serving the Bevy Remote Protocol over HTTP on
//! `127.0.0.1:15702`, Bevy's default port. Ctrl-C stops it.

use bevy::{
    app::AppExit,
    prelude::{App, MinimalPlugins},
    remote::{RemotePlugin, http::RemoteHttpPlugin},
};

fn main() -> AppExit {
    App::new()
        .add_plugins((
            MinimalPlugins,
            RemotePlugin::default(),
            RemoteHttpPlugin::default(),
        ))
        .run()
}
