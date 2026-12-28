use crate::{player::STATE_TRANSITION_DURATION, prelude::*};

pub(super) fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        apply_scripted_state.run_if(in_state(Connected(true))),
    );
}

fn apply_scripted_state(
    time: Res<Time>,
    mut commands: Commands,
    players: Query<(
        Entity,
        &mut ScriptedPlayer,
        &mut Health,
        &mut PlayerAnimationController,
        &mut Transform,
    )>,
) {
    for (entity, mut player, mut health, mut animation_controller, mut transform) in players {
        let next_state = if let Some(next) = player.next_state {
            next
        } else {
            player.cache_timer.tick(time.delta());
            if player.cache_timer.is_finished()
                && let Some((next, tick_count)) = player.state_cache.pop_front()
            {
                let cache_len = player.state_cache.len() as u32;
                player
                    .transition_timer
                    .set_duration(STATE_TRANSITION_DURATION * tick_count / cache_len.max(1));
                player.cache_timer.reset();
                player.next_state = Some(next);
                next
            } else {
                animation_controller.set_running(false);
                continue;
            }
        };
        player.transition_timer.tick(time.delta());

        let prev = Vec3::from_array(player.last_state.translation);
        let next = Vec3::from_array(next_state.translation);

        let diff = next - prev;
        let translation = prev + diff * player.transition_timer.fraction();
        transform.translation = translation;
        if let Some(dir) = diff.with_y(0.).try_normalize() {
            let target_rotation = Quat::from_rotation_arc(Vec3::Z, dir);
            let angle = transform.rotation.angle_between(target_rotation);
            if angle > 0.05 {
                transform.rotation = transform
                    .rotation
                    .rotate_towards(target_rotation, angle * time.delta_secs() * 20.)
            } else {
                transform.rotation = target_rotation;
            }
        }

        const MIN_DISTANCE_SQUARED: f32 = 0.05 * 0.05;
        animation_controller.set_running(diff.length_squared() > MIN_DISTANCE_SQUARED);

        if player.transition_timer.just_finished() {
            player.transition_timer.reset();

            if player.last_state.dead != next_state.dead {
                match next_state.dead {
                    true => {
                        commands
                            .entity(entity)
                            .insert(utils::DespawnDissolve::default())
                            .observe(
                                |event: On<utils::DissolveFinished>, mut commands: Commands| {
                                    commands
                                        .entity(event.entity)
                                        .retain::<(Name, ScriptedPlayer)>();
                                },
                            );
                    }
                    false => todo!(),
                }
            }

            player.last_state = next_state;
            match player.state_cache.pop_front() {
                Some((next, tick_count)) => {
                    let cache_len = player.state_cache.len() as u32;
                    player
                        .transition_timer
                        .set_duration(STATE_TRANSITION_DURATION * tick_count / cache_len.max(1));
                    player.next_state = Some(next);
                }
                None => {
                    animation_controller.set_running(false);
                    player.next_state = None;
                }
            }
        }

        *health = next_state.health;
        animation_controller.set_attacking(next_state.attack_state);
    }
}
