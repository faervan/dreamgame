use std::ops::Add;

use crate::prelude::*;

pub fn player_collider() -> Collider {
    Collider::cuboid(0.5, 1.94, 0.2)
}

#[derive(Component, Reflect, Default, Clone, Copy)]
#[reflect(Component)]
#[require(
    RigidBody::Dynamic,
    Collider = player_collider(),
    CollisionLayers::new(
        GameLayer::CREATURE,
        GameLayer::DEFAULT | GameLayer::ENVIRONMENT | GameLayer::DAMAGE_SOURCE,
    ),
    GravityScale(10.),
    LockedAxes::ROTATION_LOCKED
)]
pub struct Player;

pub const PLAYER_MOVEMENT_SPEED: f32 = 10.;
pub const PLAYER_MOVEMENT_SEND_INTERVAL: Duration = Duration::from_millis(50);
pub const PLAYER_MOVEMENT_ANIMATION_SPEED: f32 = PLAYER_MOVEMENT_SPEED * 0.1;

pub const PLAYER_BASIC_SWORD_ATTACK_DURATION: Duration = Duration::from_millis(700);
pub const PLAYER_BASIC_SWORD_ATTACK_DAMAGE: u32 = 50;
pub const PLAYER_BASIC_SWORD_ATTACK_MOVEMENT_FACTOR: f32 = 0.6;

#[derive(ByteRepr, Reflect, Default, Debug, PartialEq, Clone, Copy)]
pub struct PlayerState {
    pub translation: [f32; 3],
    /// Moving is not considered acting
    pub acting: bool,
    pub health: Health,
}

#[derive(ByteRepr, Reflect, Debug, Clone, Copy)]
pub enum PlayerAction {
    Movement { offset: [f32; 3] },
    SwordAttack,
}

impl PlayerState {
    pub fn apply(&mut self, action: PlayerAction) {
        match action {
            PlayerAction::Movement { offset } => {
                self.translation = Vec3::from_array(self.translation)
                    .add(Vec3::from_array(offset))
                    .to_array()
            }
            PlayerAction::SwordAttack => {
                // Not needed currently
            }
        }
    }

    pub fn set_translation(&mut self, translation: Vec3) {
        self.translation = translation.to_array();
    }
}
