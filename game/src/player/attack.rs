use crate::prelude::*;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Update, attack.run_if(in_state(Connected(true))));
}

#[derive(Component, Debug)]
pub(super) struct IsAttacking {
    timer: Timer,
    pub kind: PlayerAttack,
}

fn attack(
    mut connection: ResMut<ConnectionInfo>,
    mut commands: Commands,
    mut inner_main_character: Single<
        (
            Entity,
            &mut PlayerAnimationController,
            Option<&mut IsAttacking>,
        ),
        With<InnerMainCharacter>,
    >,
    input: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
) {
    let (player_entity, controller, attack) = &mut *inner_main_character;
    if let Some(attack) = attack {
        attack.timer.tick(time.delta());

        if input.just_pressed(KeyCode::KeyQ)
            && let Some(next) = attack.kind.combo(attack.timer.elapsed().as_millis() as _)
        {
            attack.kind = next;
            let duration = attack.kind.duration();
            attack.timer.set_duration(duration);
            attack.timer.reset();

            connection.add_action(PlayerAction::SwordAttack { kind: next });
        }

        controller.set_attacking(Some(attack.kind));
        if attack.timer.just_finished() {
            commands.entity(*player_entity).remove::<IsAttacking>();
            controller.set_attacking(None);
        }
    } else if input.just_pressed(KeyCode::KeyQ) {
        let kind = PlayerAttack::BasicSword1;
        commands.entity(*player_entity).insert(IsAttacking {
            timer: Timer::new(kind.duration(), TimerMode::Once),
            kind,
        });
        controller.set_attacking(Some(kind));

        connection.add_action(PlayerAction::SwordAttack { kind });
    }
}
