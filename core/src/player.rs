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
    pub dead: bool,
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

    pub fn is_combo_of(&self, other: Self) -> bool {
        match (self, other) {
            (PlayerAttack::BasicSword3, PlayerAttack::BasicSword1 | PlayerAttack::BasicSword2) => {
                true
            }
            (PlayerAttack::BasicSword2, PlayerAttack::BasicSword1) => true,
            (a, b) if *a == b => true,
            _ => false,
        }
    }
}

#[derive(Reflect, Debug, Default, Clone)]
pub struct PlayerAttackController {
    current: Option<CurrentAttack>,
    pub hits: HashSet<Entity>,
}

#[derive(Reflect, Debug, Clone)]
struct CurrentAttack {
    collider: Option<Entity>,
    attack: PlayerAttack,
    timer: Timer,
}

impl PlayerAttackController {
    pub fn start_attack(&mut self, commands: &mut Commands, attack: PlayerAttack) {
        self.reset(commands);
        self.current = Some(CurrentAttack {
            collider: None,
            attack,
            timer: Timer::new(attack.duration(), TimerMode::Once),
        });
    }

    /// Returns `Some(bool)` if an attack just finished or a collider was spawned.
    /// `true` means a collider was spawned, `false` means it finished.
    pub fn tick(
        &mut self,
        delta: Duration,
        commands: &mut Commands,
        player_entity: Entity,
    ) -> Option<bool> {
        if let Some(CurrentAttack {
            collider,
            attack: _,
            timer,
        }) = &mut self.current
        {
            timer.tick(delta);
            if !timer.is_finished() && timer.elapsed_secs() > 0.25 && collider.is_none() {
                let collider_entity = commands
                    .spawn_scene(PlayerAttackController::collider(player_entity))
                    .id();
                *collider = Some(collider_entity);
                return Some(true);
            } else if timer.is_finished() {
                self.reset(commands);
                return Some(false);
            }
        }

        None
    }

    pub fn next_attack(&self) -> Option<PlayerAttack> {
        match &self.current {
            Some(CurrentAttack { attack, timer, .. }) => {
                attack.combo(timer.elapsed().as_millis() as _)
            }
            None => Some(PlayerAttack::BasicSword1),
        }
    }

    fn reset(&mut self, commands: &mut Commands) {
        self.hits.clear();
        if let Some(CurrentAttack {
            collider: Some(collider),
            ..
        }) = self.current.take()
        {
            commands.entity(collider).despawn();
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

    pub fn get_collider_entity(&self) -> Option<Entity> {
        self.current.as_ref().and_then(|c| c.collider)
    }
}
