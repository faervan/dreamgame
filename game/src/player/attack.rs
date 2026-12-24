use dreamgame_core::player::PLAYER_BASIC_SWORD_ATTACK_DURATION;

use crate::prelude::*;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Update, attack.run_if(in_state(Connected(true))));
}

#[derive(Component, Debug)]
pub(super) struct PlayerAttack {
    timer: Timer,
}

fn attack(
    mut connection: ResMut<ConnectionInfo>,
    mut commands: Commands,
    mut inner_main_character: Single<
        (
            Entity,
            &mut PlayerAnimationController,
            Option<&mut PlayerAttack>,
        ),
        With<InnerMainCharacter>,
    >,
    input: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
) {
    let (player_entity, controller, attack) = &mut *inner_main_character;
    if let Some(attack) = attack {
        attack.timer.tick(time.delta());
        controller.set_attacking(true);
        if attack.timer.just_finished() {
            commands.entity(*player_entity).remove::<PlayerAttack>();
            controller.set_attacking(false);
        }
    } else if input.just_pressed(KeyCode::KeyQ) {
        commands.entity(*player_entity).insert(PlayerAttack {
            timer: Timer::new(PLAYER_BASIC_SWORD_ATTACK_DURATION, TimerMode::Once),
        });
        controller.set_attacking(true);
        connection.add_action(PlayerAction::SwordAttack);
    }
}
