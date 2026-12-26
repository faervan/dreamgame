use dreamgame_core::player::PlayerAttackController;

use crate::{player::health_bar::PredictedHealth, prelude::*};

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<AttackController>();

    app.add_systems(Update, attack.run_if(in_state(Connected(true))));
}

#[derive(Resource, Reflect, Debug, Default, Deref, DerefMut)]
#[reflect(Resource)]
pub(super) struct AttackController {
    #[deref]
    controller: PlayerAttackController,
    pub attack: Option<PlayerAttack>,
}

fn attack(
    mut connection: ResMut<ConnectionInfo>,
    mut controller: ResMut<AttackController>,
    mut input: ResMut<InputBuffer>,
    mut commands: Commands,
    time: Res<Time>,
    main: Single<Entity, With<MainCharacter>>,
    mut inner_main_character: Single<&mut PlayerAnimationController, With<InnerMainCharacter>>,
) {
    let animation_controller = &mut *inner_main_character;

    if let Some(attack) = controller.attack {
        controller.timer.tick(time.delta());

        match controller.tick(&mut commands, *main) {
            // Collider was spawned
            Some(true) => {
                let player_entity = *main;
                commands.entity(controller.collider.unwrap()).observe(
                move |event: On<CollisionStart>,
                      mut controller: ResMut<AttackController>,
                      mut predicted_healths: Query<&mut PredictedHealth>| {
                    if controller.hits.insert(event.collider2)
                        && let Some(attack) = controller.attack
                        && let Ok(mut predicted) = predicted_healths.get_mut(event.collider2)
                    {
                        predicted.health.deal_damage(attack.damage());
                        debug!(
                            "You ({player_entity}) hit {} with {attack:?}, health (predicted): {}",
                            event.collider2, predicted.health.current
                        );
                    }
                },
            );
            }

            // Attack finished
            Some(false) => {
                controller.attack.take();
                animation_controller.set_attacking(None);
            }

            None => {
                if let Some(next) = attack.combo(controller.timer.elapsed().as_millis() as _)
                    && input.read_key(KeyCode::KeyQ)
                {
                    controller.attack = Some(next);
                    controller.start_attack(&mut commands, next);

                    connection.add_action(PlayerAction::SwordAttack { kind: next });
                    animation_controller.set_attacking(Some(next));
                }
            }
        }
    } else if input.read_key(KeyCode::KeyQ) {
        let kind = PlayerAttack::BasicSword1;

        controller.attack = Some(kind);
        controller.start_attack(&mut commands, kind);

        connection.add_action(PlayerAction::SwordAttack { kind });
        animation_controller.set_attacking(Some(kind));
    }
}
