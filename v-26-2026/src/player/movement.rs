use avian3d::prelude::*;
use bevy::{
    camera::Camera3d,
    ecs::{
        component::Component,
        query::With,
        system::{Query, Res, Single},
    },
    input::{ButtonInput, keyboard::KeyCode},
    math::Vec3,
    transform::components::Transform,
};

#[derive(Component, Default)]
pub struct Player;

const MOVE_SPEED: f32 = 6.0;
const JUMP_SPEED: f32 = 3.0;

pub fn wasd_movement(
    keys: Res<ButtonInput<KeyCode>>,
    camera: Single<&Transform, With<Camera3d>>,
    mut player: Query<(&mut LinearVelocity, &Transform), With<Player>>,
) {
    let Ok((mut velocity, _)) = player.single_mut() else {
        return;
    };
    let camera = camera.into_inner();

    let mut forward = Vec3::new(camera.forward().x, 0., camera.forward().z);
    if forward.length_squared() < 1e-6 {
        return;
    }
    forward = forward.normalize();
    let right = Vec3::new(-forward.z, 0., forward.x);

    let mut direction = Vec3::ZERO;
    if keys.pressed(KeyCode::KeyW) {
        direction += forward;
    }
    if keys.pressed(KeyCode::KeyS) {
        direction -= forward;
    }
    if keys.pressed(KeyCode::KeyD) {
        direction += right;
    }
    if keys.pressed(KeyCode::KeyA) {
        direction -= right;
    }
    if keys.pressed(KeyCode::Space) {
        velocity.y = JUMP_SPEED;
    }
    direction = direction.normalize_or_zero();
    velocity.x = direction.x * MOVE_SPEED;
    velocity.z = direction.z * MOVE_SPEED;
}
