use bevy::{
    asset::{AssetServer, Assets}, color::Color, ecs::system::{Commands, ResMut}, gltf::GltfAssetLabel, light::{PointLight, ShadowFilteringMethod}, mesh::{Mesh, Mesh3d}, pbr::{MeshMaterial3d, StandardMaterial}, shape::{Cuboid, Cylinder, Sphere}, transform::components::Transform, world_serialization::{WorldAssetRoot},
};

use avian3d::prelude::*;

use crate::components::{Pickup, Player};


pub fn scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    asset_server: ResMut<AssetServer>
) {
    commands.spawn((
        RigidBody::Static,
        Collider::cylinder(4., 0.5),
        Mesh3d(meshes.add(Cylinder::new(4., 0.5))),
        MeshMaterial3d::<StandardMaterial>(materials.add(Color::WHITE)),
        // Transform::from_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)),
    ));
    commands.spawn((
        PointLight {
            shadow_maps_enabled: true,
            ..Default::default()
        },
        ShadowFilteringMethod::Gaussian,
        Transform::from_xyz(1.0, 8.0, 4.0),
    ));
    commands.spawn((
        RigidBody::Dynamic,
        Player,
        Collider::cuboid(0.5, 0.5, 0.5),
        Mesh3d(meshes.add(Cuboid::new(0.5, 0.5, 0.5))),
        MeshMaterial3d::<StandardMaterial>(materials.add(Color::srgb_u8(255, 0, 0))),
        Transform::from_xyz(0., 3., 0.),
    ));
    commands.spawn((
    	Pickup,
    	Mesh3d(meshes.add(Sphere::new(0.2))),
     	MeshMaterial3d::<StandardMaterial>(materials.add(Color::WHITE)),
      	Transform::from_xyz(1., 0.5, 0.),
       	RigidBody::Static,
        Collider::sphere(0.2),
        CollisionEventsEnabled
    ));
    commands.spawn((
    	Mesh3d(meshes.add(Cuboid::new(0.2,0.5,0.2))),
     	// Transform::from()
    ));
    commands.spawn((
        WorldAssetRoot(asset_server.load(
            GltfAssetLabel::Scene(0).from_asset("environment/LowPolyTrunk_v1.glb"),
        )),
        Transform::from_xyz(2.0, 0.0, 0.0),
        Collider::cylinder(0.2, 1.),
        RigidBody::Static
    ));
}
