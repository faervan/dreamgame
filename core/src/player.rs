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
        GameLayer::PLAYER,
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

#[derive(Reflect, Debug, Default, Clone)]
pub struct PlayerAttackController {
    pub timer: Timer,
    pub collider: Option<Entity>,
    pub hits: HashSet<Entity>,
}

impl PlayerAttackController {
    pub fn start_attack(&mut self, commands: &mut Commands, attack: PlayerAttack) {
        self.reset(commands);
        self.timer.reset();
        self.timer.set_duration(attack.duration());
    }

    /// Returns `Some(bool)` if an attack just finished or a collider was spawned.
    /// `true` means a collider was spawned, `false` means it finished.
    pub fn tick(&mut self, commands: &mut Commands, player_entity: Entity) -> Option<bool> {
        if !self.timer.is_finished() && self.timer.elapsed_secs() > 0.25 && self.collider.is_none()
        {
            let collider_entity = commands
                .spawn_scene(PlayerAttackController::collider(player_entity))
                .id();
            self.collider = Some(collider_entity);
            return Some(true);
        } else if self.timer.just_finished() {
            self.reset(commands);
            return Some(false);
        }

        None
    }

    fn reset(&mut self, commands: &mut Commands) {
        self.hits.clear();
        if let Some(entity) = self.collider.take() {
            commands.entity(entity).despawn();
        }
    }

    fn collider(player_entity: Entity) -> impl Scene {
        bsn! {
            #PlayerAttackCollider
            Collider::cuboid(1.5, 1.5, 1.5)
            CollisionLayers::new(GameLayer::WEAPON_MELEE, GameLayer::CREATURE)
            CollisionEventsEnabled
            Sensor
            Transform::from_xyz(0., 0., 0.75)
            ChildOf(player_entity)
        }
    }
}
