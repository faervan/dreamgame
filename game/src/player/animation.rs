use dreamgame_core::player::PLAYER_MOVEMENT_ANIMATION_SPEED;

use crate::{
    player::character_asset::{
        AnimationNodes, MASK_GROUP_HEAD, MASK_GROUP_LEFT_HAND, MASK_GROUP_MAIN_BODY,
        MASK_GROUP_RIGHT_HAND, PlayerAnimationLabel, PlayerCharacterAnimations,
    },
    prelude::*,
};

pub(super) fn plugin(app: &mut App) {
    app.add_systems(
        PostUpdate,
        update_player_animations.run_if(in_state(Connected(true))),
    );
}

#[derive(Component, Reflect, Debug, Clone)]
#[reflect(Component)]
pub struct PlayerAnimationController {
    animation_player: Entity,
    main_body: AnimationController,
    legs: AnimationController,
    arms: AnimationController,
    left_hand: AnimationController,
    right_hand: AnimationController,
    running: bool,
    attacking: Option<PlayerAttack>,
    running_speed: f32,
    running_speed_changed: bool,
}

impl PlayerAnimationController {
    pub fn new(animation_player: Entity, animations: &PlayerCharacterAnimations) -> Self {
        Self {
            animation_player,
            main_body: AnimationController::new(
                (1 << MASK_GROUP_MAIN_BODY) | (1 << MASK_GROUP_HEAD),
                animations.main_body,
            )
            .with_animation(PlayerAnimationLabel::Idle),
            legs: AnimationController::new(PlayerCharacterAnimations::LEGS_MASK, animations.legs)
                .with_animation(PlayerAnimationLabel::Idle),
            arms: AnimationController::new(PlayerCharacterAnimations::ARMS_MASK, animations.arms)
                .with_animation(PlayerAnimationLabel::Idle),
            left_hand: AnimationController::new(1 << MASK_GROUP_LEFT_HAND, animations.left_hand)
                .with_animation(PlayerAnimationLabel::Idle),
            right_hand: AnimationController::new(1 << MASK_GROUP_RIGHT_HAND, animations.right_hand)
                .with_animation(PlayerAnimationLabel::HoldSword),
            running: false,
            attacking: None,
            running_speed: 1.,
            running_speed_changed: true,
        }
    }

    pub fn set_running(&mut self, running: bool) {
        self.running = running;
        self.set_next_animations();

        let mut new_speed = PLAYER_MOVEMENT_ANIMATION_SPEED;
        if let Some(attack) = self.attacking {
            new_speed *= attack.movement_factor();
        }
        if new_speed != self.running_speed {
            self.running_speed_changed = true;
            self.running_speed = new_speed;
        }
    }

    pub fn set_attacking(&mut self, attack: Option<PlayerAttack>) {
        self.attacking = attack;
        self.set_next_animations();
    }

    fn set_next_animations(&mut self) {
        let main = match self.running {
            true => PlayerAnimationLabel::Running,
            false => PlayerAnimationLabel::Idle,
        };
        self.legs.next = Some(main);

        let upper = match self.attacking {
            Some(attack) => PlayerAnimationLabel::from(attack),
            None => main,
        };
        self.main_body.restart_animation = self.attacking.is_some();
        self.main_body.next = Some(upper);

        self.arms.restart_animation = self.attacking.is_some();
        self.arms.next = Some(upper);
    }

    fn for_each(&mut self, mut f: impl FnMut(&mut AnimationController)) {
        for sub_controller in &mut [
            &mut self.main_body,
            &mut self.legs,
            &mut self.arms,
            &mut self.left_hand,
            &mut self.right_hand,
        ] {
            f(sub_controller)
        }
    }

    fn update(
        &mut self,
        animation_players: &mut Query<(&AnimationGraphHandle, &mut AnimationPlayer)>,
        graphs: &mut Assets<AnimationGraph>,
        time: &Time,
    ) {
        let animation_player_entity = self.animation_player;

        self.for_each(|sub| {
            sub.update(animation_players, animation_player_entity, graphs, time);
        });
    }
}

#[derive(Reflect, Debug, Clone)]
struct AnimationController {
    mask: u32,
    animations: AnimationNodes,
    restart_animation: bool,
    current: PlayerAnimationLabel,
    weight_fade: Timer,
    last: Option<PlayerAnimationLabel>,
    next: Option<PlayerAnimationLabel>,
}

impl AnimationController {
    fn new(mask: u32, animations: AnimationNodes) -> Self {
        Self {
            mask,
            animations,
            restart_animation: false,
            current: PlayerAnimationLabel::default(),
            weight_fade: Timer::new(Duration::from_millis(100), TimerMode::Once),
            last: None,
            next: None,
        }
    }

    fn with_animation(mut self, animation: PlayerAnimationLabel) -> Self {
        self.next = Some(animation);
        self
    }

    fn update(
        &mut self,
        animation_players: &mut Query<(&AnimationGraphHandle, &mut AnimationPlayer)>,
        animation_player_entity: Entity,
        graphs: &mut Assets<AnimationGraph>,
        time: &Time,
    ) {
        let next = self.next.take();
        if let Some(next) = next
            && next != self.current
        {
            self.last = Some(self.current);
            self.current = next;
            if let Ok((graph_handle, mut player)) =
                animation_players.get_mut(animation_player_entity)
                && let Some(mut graph) = graphs.get_mut(graph_handle)
            {
                if std::mem::take(&mut self.restart_animation) {
                    player
                        .animation_mut(self.animations[next as usize])
                        .unwrap()
                        .set_seek_time(0.);
                }
                update_masks(&self.animations, self.mask as _, &mut graph, |index| {
                    index == self.last.expect("Just set it to Some") as usize
                        || index == next as usize
                });
            }
            self.weight_fade.reset();
        }

        if !self.weight_fade.is_finished() {
            self.weight_fade.tick(time.delta());

            if let Ok((_, mut player)) = animation_players.get_mut(animation_player_entity) {
                if let Some(last) = self.last
                    && let Some(animation) = player.animation_mut(self.animations[last as usize])
                {
                    animation.set_weight(1. - self.weight_fade.fraction());
                }

                if let Some(animation) =
                    player.animation_mut(self.animations[self.current as usize])
                {
                    animation.set_weight(self.weight_fade.fraction());
                }
            }

            if self.weight_fade.just_finished() {
                self.last = None;
                if let Ok((graph_handle, _)) = animation_players.get(animation_player_entity)
                    && let Some(mut graph) = graphs.get_mut(graph_handle)
                {
                    update_masks(&self.animations, self.mask as _, &mut graph, |index| {
                        index == self.current as usize
                    });
                }
            }
        }
    }
}

fn update_player_animations(
    time: Res<Time>,
    controllers: Query<&mut PlayerAnimationController>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
    mut animation_players: Query<(&AnimationGraphHandle, &mut AnimationPlayer)>,
) {
    for mut controller in controllers {
        controller.update(&mut animation_players, &mut graphs, &time);

        if std::mem::take(&mut controller.running_speed_changed) {
            let animation_player_entity = controller.animation_player;
            let speed = controller.running_speed;
            controller.for_each(|sub| {
                if let Ok((_graph_handle, mut player)) =
                    animation_players.get_mut(animation_player_entity)
                {
                    player
                        .animation_mut(sub.animations[PlayerAnimationLabel::Running as usize])
                        .unwrap()
                        .set_speed(speed);
                }
            });
        }
    }
}

#[inline]
fn update_masks(
    animations: &[AnimationNodeIndex],
    mask: u64,
    graph: &mut AnimationGraph,
    condition: impl Fn(usize) -> bool,
) {
    for (index, animation_node_index) in animations.iter().enumerate() {
        let Some(animation_node) = graph.get_mut(*animation_node_index) else {
            continue;
        };
        if condition(index) {
            animation_node.mask &= !mask;
        } else {
            animation_node.mask |= mask;
        }
    }
}
