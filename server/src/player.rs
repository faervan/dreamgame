use std::sync::LazyLock;

use bevy::time::Stopwatch;
use dreamgame_core::player::{
    PLAYER_BASIC_SWORD_ATTACK_DAMAGE, PLAYER_BASIC_SWORD_ATTACK_DURATION,
    PLAYER_BASIC_SWORD_ATTACK_MOVEMENT_FACTOR, PLAYER_MOVEMENT_SEND_INTERVAL, player_collider,
};

use crate::prelude::*;

pub fn plugin(app: &mut App) {
    app.add_systems(FixedUpdate, pull_back_action_stopwatch);
    app.add_systems(ServerBroadcast, sync_health);
}

fn pull_back_action_stopwatch(
    mut commands: Commands,
    time: Res<Time>,
    clients: Query<(Entity, &mut Client)>,
) {
    for (entity, mut client) in clients {
        let elapsed = client.movement_stopwatch.elapsed();
        let new = elapsed - time.delta().min(elapsed);
        client.movement_stopwatch.set_elapsed(new);

        client.attack.timer.tick(time.delta());
        if !client.attack.timer.is_finished()
            && client.attack.timer.elapsed_secs() > 0.25
            && client.attack.collider.is_none()
        {
            let collider_entity = commands
                .spawn_scene(PlayerAttackController::collider(entity))
                .id();
            client.attack.collider = Some(collider_entity);
        } else if client.attack.timer.just_finished() {
            client.state.acting = false;
            client.broadcast_state = true;
            client.attack.reset(&mut commands);
        }
    }
}

#[derive(Component, Debug, Clone)]
#[component(on_add, on_despawn)]
pub struct Client {
    pub id: ClientId,
    pub addr: SocketAddr,
    //
    pub state: PlayerState,
    movement_stopwatch: Stopwatch,
    attack: PlayerAttackController,
    last_processed_action: u16,
    unprocessed_actions: RingBuffer<PlayerAction, 64>,
    distance_traveled: RingBuffer<f32, 8>,
    send_state_to_client: bool,
    broadcast_state: bool,
}

impl Default for Client {
    fn default() -> Self {
        Self {
            id: ClientId(0),
            addr: SocketAddr::from(([0; 4], 0)),
            state: PlayerState {
                translation: [0.; 3],
                acting: false,
                health: Health::new(500),
            },
            movement_stopwatch: Stopwatch::new(),
            attack: PlayerAttackController::default(),
            last_processed_action: u16::MAX,
            unprocessed_actions: RingBuffer::new(),
            distance_traveled: {
                let mut ring = RingBuffer::new();
                for _ in 0..ring.max_len() {
                    ring.push(0.45);
                }
                ring
            },
            send_state_to_client: false,
            broadcast_state: false,
        }
    }
}

impl Client {
    pub fn new(id: ClientId, addr: SocketAddr, state: PlayerState) -> Self {
        Self {
            id,
            addr,
            state,
            ..Default::default()
        }
    }

    pub fn into_scene(self) -> impl Scene {
        let health = self.state.health;
        bsn! {
            #Player
            Name::new(format!("Player #{}", self.id.0))
            Player
            health
            Transform::from_translation(Vec3::from_array(self.state.translation))
            self
        }
    }

    pub fn read_action(&mut self, action_id: u16, action: PlayerAction) {
        self.send_state_to_client = true;
        if wrapping_gt(
            self.last_processed_action.wrapping_add(1),
            action_id,
            u16::MAX / 2,
        ) {
            // Action has been processed already
            return;
        }
        if let Some(i) = self.unprocessed_actions.keys().next()
            && wrapping_gt(action_id, i.wrapping_add(63), u16::MAX / 2)
        {
            error!(
                "Received action_id {action_id} from client #{}, \
                but action {i} is not processed yet!",
                self.id.0
            );
            return;
        }
        self.unprocessed_actions.insert(action_id, action);
    }

    pub fn process_actions(
        &mut self,
        transform: &mut Transform,
        commands: &mut Commands,
        spatial_query: &SpatialQuery,
    ) {
        while let Some(action) = self
            .unprocessed_actions
            .take(self.last_processed_action.wrapping_add(1))
        {
            self.last_processed_action = self.last_processed_action.wrapping_add(1);
            // Maybe skip broadcast for invalid actions
            self.broadcast_state = true;
            self.send_state_to_client = true;
            match action {
                PlayerAction::Movement { offset } => {
                    self.movement_stopwatch.tick(PLAYER_MOVEMENT_SEND_INTERVAL);
                    if self.movement_stopwatch.elapsed() > Duration::from_millis(150) {
                        warn!(
                            "Client {} moved too often, action_stopwatch: {:.2}s",
                            self.id,
                            self.movement_stopwatch.elapsed().as_secs_f32()
                        );
                        continue;
                    }
                    let received_offset = Vec3::from_array(offset);
                    let mut offset = received_offset;

                    debug_assert_eq!(
                        self.distance_traveled.len(),
                        self.distance_traveled.max_len()
                    );
                    // 0.58 is a magic number.
                    let max_distance_sum = 0.58 * self.distance_traveled.max_len() as f32;

                    let prev_distance_sum = self.distance_traveled.values().sum::<f32>();
                    let oldest_distance = self.distance_traveled.values().next().unwrap();

                    let max_offset_len = max_distance_sum - (prev_distance_sum - oldest_distance);
                    let mut max_offset_len = max_offset_len.min(0.6);
                    if self.state.acting {
                        // 1.15 is a magic number.
                        max_offset_len *= PLAYER_BASIC_SWORD_ATTACK_MOVEMENT_FACTOR * 1.15;
                    }
                    offset = offset.clamp_length_max(max_offset_len);

                    check_movement_path(transform.translation, &mut offset, spatial_query);

                    self.distance_traveled.push(offset.length());
                    transform.translation += offset;
                    if let Some(dir) = offset.with_y(0.).try_normalize() {
                        transform.rotation = Quat::from_rotation_arc(Vec3::Z, dir);
                    }
                    const MAX_INACCURACY_SQUARED: f32 = 0.05 * 0.05;
                    if offset.distance_squared(received_offset) > MAX_INACCURACY_SQUARED {
                        debug!(
                            "Client {} moved (id #{}) by {:.2} to {:.2?} - average: {:.2}, \
                            corrected by {:.2}",
                            self.id,
                            self.last_processed_action,
                            received_offset.length(),
                            transform.translation,
                            self.distance_traveled.values().sum::<f32>()
                                / self.distance_traveled.max_len() as f32,
                            offset.distance(received_offset)
                        );
                    }
                    // We don't just apply the action here to prevent floating point error creep.
                    self.state.set_translation(transform.translation);
                }
                PlayerAction::SwordAttack => {
                    if !self.attack.timer.is_finished() {
                        debug!(
                            "Client {} did {action:?}, but timer is still {}ms",
                            self.id,
                            self.attack.timer.remaining().as_millis()
                        );
                        self.unprocessed_actions
                            .insert(self.last_processed_action, action);
                        self.last_processed_action = self.last_processed_action.wrapping_sub(1);
                        return;
                    }

                    self.attack.reset(commands);
                    self.attack.timer.reset();
                    self.attack
                        .timer
                        .set_duration(PLAYER_BASIC_SWORD_ATTACK_DURATION);
                    self.state.acting = true;
                }
            }
        }
    }

    pub fn broadcast(&mut self, udp: &mut Udp) {
        if std::mem::take(&mut self.send_state_to_client) {
            udp.write_unreliable(
                MsgToClient::StateUpdate {
                    last_processed_action: self.last_processed_action,
                    state: self.state,
                },
                &self.addr,
            );
        }

        // TODO! Add broadcast acks later
        if std::mem::take(&mut self.broadcast_state) || true {
            udp.broadcast_unreliable_except(
                MsgToClient::PlayerStateUpdate {
                    id: self.id,
                    state: self.state,
                },
                self.id,
            );
        }
    }

    fn on_add(mut world: DeferredWorld, hook: HookContext) {
        let client = world.get::<Self>(hook.entity).unwrap();
        let id = client.id;
        let state = client.state;
        info!("Added client {id:?}");

        let mut udp = world.resource_mut::<Udp>();
        udp.broadcast_ordered_except(MsgToClient::PlayerConnected { id, state }, id);
    }

    fn on_despawn(mut world: DeferredWorld, hook: HookContext) {
        let id = world.get::<Self>(hook.entity).unwrap().id;
        info!("Removed client {id:?}");

        let mut udp = world.resource_mut::<Udp>();
        udp.broadcast_ordered(MsgToClient::PlayerDisconnected { id });
    }
}

static PLAYER_SHAPE: LazyLock<Collider> = LazyLock::new(|| {
    let mut c = player_collider();
    c.set_scale(Vec3::new(0.5, 0.8, 0.5), 1);
    c
});
fn check_movement_path(translation: Vec3, offset: &mut Vec3, spatial_query: &SpatialQuery) {
    let Ok(direction) = Dir3::new(*offset) else {
        return;
    };
    if let Some(hit) = spatial_query.cast_shape(
        &PLAYER_SHAPE,
        translation,
        Quat::from_rotation_y(0.),
        direction,
        &ShapeCastConfig {
            max_distance: offset.length(),
            target_distance: 0.,
            compute_contact_on_penetration: false,
            ignore_origin_penetration: true,
        },
        &SpatialQueryFilter::from_mask(GameLayer::ENVIRONMENT),
    ) {
        debug!("hit: {hit:?}");
        *offset = offset.clamp_length_max(hit.distance);
    }
}

#[derive(Debug, Default, Clone)]
struct PlayerAttackController {
    timer: Timer,
    collider: Option<Entity>,
    hits: HashSet<Entity>,
}

impl PlayerAttackController {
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
            CollisionEventsEnabled
            Sensor
            Transform::from_xyz(0., 0., 0.75)
            ChildOf(player_entity)
            on(move |event: On<CollisionStart>, mut clients: Query<&mut Client>, mut healths: Query<&mut Health>| {
                if let Ok(mut client) = clients.get_mut(player_entity)
                    && client.attack.hits.insert(event.collider2)
                    && let Ok(mut health) = healths.get_mut(event.collider2) {
                        health.deal_damage(PLAYER_BASIC_SWORD_ATTACK_DAMAGE);
                        debug!(
                            "Player {player_entity} hit {}, health: {}",
                            event.collider2,
                            health.current
                        );
                }
            })
        }
    }
}

fn sync_health(query: Query<(&mut Client, &Health)>) {
    for (mut client, health) in query {
        if *health != client.state.health {
            client.state.health = *health;
            client.broadcast_state = true;
            client.send_state_to_client = true;
        }
    }
}
