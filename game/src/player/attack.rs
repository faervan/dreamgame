use crate::{player::animation::PlayerAnimationController, prelude::*};

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Update, attack);
}

#[derive(Component, Debug)]
pub(super) struct PlayerAttack {
    timer: Timer,
}

fn attack(
    mut commands: Commands,
    mut inner_main_character: Single<(
        Entity,
        &mut PlayerAnimationController,
        Option<&mut PlayerAttack>,
    )>,
    input: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
) {
    let (player_entity, controller, attack) = &mut *inner_main_character;
    if let Some(attack) = attack {
        attack.timer.tick(time.delta());
        controller.set_to_attacking();
        if attack.timer.just_finished() {
            commands.entity(*player_entity).remove::<PlayerAttack>();
            controller.set_to_idle();
        }
    } else if input.just_pressed(KeyCode::KeyQ) {
        commands.entity(*player_entity).insert(PlayerAttack {
            timer: Timer::new(Duration::from_millis(700), TimerMode::Once),
        });
        controller.set_to_attacking();
    }
}
