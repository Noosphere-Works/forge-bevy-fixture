// A release (no `dev` feature) opens no console window on Windows.
#![cfg_attr(not(feature = "dev"), windows_subsystem = "windows")]

use bevy::app::AppExit;

fn main() -> AppExit {
    game::app().run()
}
