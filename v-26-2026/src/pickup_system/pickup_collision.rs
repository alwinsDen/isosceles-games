use avian3d::collision::collision_events::CollisionStart;
use bevy::ecs::{entity::Entity, message::MessageReader, query::With, system::{Commands, Query}};

use crate::components::{Pickup, Player};

pub fn pickup_on_contact(
	player: Query<(), With<Player>>,
	pickups: Query<Entity, With<Pickup>>,
	mut commands: Commands,
	mut collisions: MessageReader<CollisionStart>
){
	for event in collisions.read() {
		let (a,b) = (event.collider1, event.collider2);
		let pickup_ent = if player.contains(a) {b}
			else if player.contains(b) {a}
			else {continue};
		if pickups.contains(pickup_ent){
			commands.entity(pickup_ent).despawn();
		}
	}
}
