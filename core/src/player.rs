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

#[derive(ByteRepr, Reflect, Default, Debug, PartialEq, Clone, Copy)]
pub struct PlayerState {
    pub translation: [f32; 3],
    pub attack_state: Option<PlayerAttack>,
    pub health: Health,
}

#[derive(ByteRepr, Reflect, Debug, Clone, Copy)]
pub enum PlayerAction {
    Movement { offset: [f32; 3] },
    SwordAttack { kind: PlayerAttack },
}

impl PlayerState {
    pub fn apply(&mut self, action: PlayerAction) {
        match action {
            PlayerAction::Movement { offset } => {
                self.translation = Vec3::from_array(self.translation)
                    .add(Vec3::from_array(offset))
                    .to_array()
            }
            PlayerAction::SwordAttack { .. } => {
                // Not needed currently
            }
        }
    }

    pub fn set_translation(&mut self, translation: Vec3) {
        self.translation = translation.to_array();
    }
}

#[derive(ByteRepr, Reflect, Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayerAttack {
    BasicSword1,
    BasicSword2,
    BasicSword3,
}

impl PlayerAttack {
    pub const fn duration(&self) -> Duration {
        Duration::from_millis(match self {
            Self::BasicSword1 | Self::BasicSword2 => 700,
            Self::BasicSword3 => 900,
        })
    }

    pub const fn animation_speed(&self) -> f32 {
        match self {
            Self::BasicSword1 | Self::BasicSword2 => 1.3,
            Self::BasicSword3 => 1.15,
        }
    }

    pub const fn damage(&self) -> u32 {
        match self {
            Self::BasicSword1 | Self::BasicSword2 => 25,
            Self::BasicSword3 => 40,
        }
    }

    pub const fn movement_factor(&self) -> f32 {
        match self {
            Self::BasicSword1 | Self::BasicSword2 => 0.5,
            Self::BasicSword3 => 0.35,
        }
    }

    pub const fn combo(&self, elapsed_ms: usize) -> Option<Self> {
        match self {
            PlayerAttack::BasicSword1 if elapsed_ms > 500 => Some(PlayerAttack::BasicSword2),
            PlayerAttack::BasicSword2 if elapsed_ms > 500 => Some(PlayerAttack::BasicSword3),
            _ => None,
        }
    }
}
