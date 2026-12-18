use crate::environment_tooling::camera_controls::camera_global_setup;
#[cfg(debug_assertions)]
use crate::utils::support_utils::dev_pointer_grip;
use avian3d::prelude::*;
use bevy::{
    DefaultPlugins,
    app::{App, Startup, Update},
};
use custom_plugins_bevy::hello_plugin::HelloPlugin;
mod environment_tooling;
mod player_system;
mod scene;
mod utils;
mod components;
mod pickup_system;

/// Initiation of the entry point for v-26-2026
fn main() {
    let mut main_app = App::new();
    main_app.add_plugins(DefaultPlugins);
    main_app.add_plugins(PhysicsPlugins::default());
    #[cfg(debug_assertions)]
    // dev toolings
    main_app.add_systems(Update, dev_pointer_grip);
    // global-camera is degined here.
    main_app.add_systems(Startup, camera_global_setup);
    // systems
    main_app.add_systems(Update, player_system::movement::wasd_movement);
    main_app.add_systems(Update, pickup_system::pickup_collision::pickup_on_contact);
    main_app
        .add_systems(Startup, scene::opening_scene::scene)
        //this is a custom plugin created as a seperate rust library.
        .add_plugins(HelloPlugin)
        .run();
}
