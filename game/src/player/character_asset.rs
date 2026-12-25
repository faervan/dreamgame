use bevy::{
    animation::{AnimatedBy, AnimationTargetId},
    world_serialization::WorldInstanceReady,
};
use dreamgame_core::player::PLAYER_MOVEMENT_ANIMATION_SPEED;
use strum::EnumCount;

use crate::{
    assets::gltf_loading::{GltfAssetPath, GltfLoadingHandle},
    prelude::*,
};

pub(super) fn plugin(app: &mut App) {
    app.load_assets_with(load_player_assets);
}

#[derive(Resource, TypePath)]
pub(super) struct PlayerCharacterHandle {
    _scene: Handle<WorldAsset>,
    idle_clip: Handle<AnimationClip>,
    run_clip: Handle<AnimationClip>,
    hold_sword_clip: Handle<AnimationClip>,
    sword_basic_1: Handle<AnimationClip>,
    sword_basic_2: Handle<AnimationClip>,
    sword_basic_3: Handle<AnimationClip>,
}

#[derive(Component, Default, Clone, Copy)]
pub(super) struct PlayerCharacterLeftHand;

#[derive(Component, Default, Clone, Copy)]
pub(super) struct PlayerCharacterRightHand;

#[derive(Reflect, strum::EnumCount, Default, Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum PlayerAnimationLabel {
    #[default]
    Idle = 0,
    Running = 1,
    HoldSword = 2,
    SwordBasic1 = 3,
    SwordBasic2 = 4,
    SwordBasic3 = 5,
}

impl From<PlayerAttack> for PlayerAnimationLabel {
    fn from(value: PlayerAttack) -> Self {
        match value {
            PlayerAttack::BasicSword1 => Self::SwordBasic1,
            PlayerAttack::BasicSword2 => Self::SwordBasic2,
            PlayerAttack::BasicSword3 => Self::SwordBasic3,
        }
    }
}

pub(super) type AnimationNodes = [AnimationNodeIndex; PlayerAnimationLabel::COUNT];
pub struct PlayerCharacterAnimations {
    pub main_body: AnimationNodes,
    pub arms: AnimationNodes,
    pub legs: AnimationNodes,
    pub left_hand: AnimationNodes,
    pub right_hand: AnimationNodes,
}

impl PlayerCharacterAnimations {
    pub const ARMS_MASK: u32 = (1 << MASK_GROUP_LEFT_ARM) | (1 << MASK_GROUP_RIGHT_ARM);
    pub const HANDS_MASK: u32 = (1 << MASK_GROUP_LEFT_HAND) | (1 << MASK_GROUP_RIGHT_HAND);
    pub const LEGS_MASK: u32 = (1 << MASK_GROUP_LEFT_LEG) | (1 << MASK_GROUP_RIGHT_LEG);
    pub const FULL_MASK: u32 =
        (1 << MASK_GROUP_MAIN_BODY) | (1 << MASK_GROUP_HEAD) | Self::ARMS_MASK | Self::LEGS_MASK;
}

impl GltfAssetPath for PlayerCharacterHandle {
    const PATH: &'static str = "models/Player.glb";
}

fn load_player_assets(
    handle: GltfLoadingHandle<PlayerCharacterHandle>,
    world: &mut World,
) -> PlayerCharacterHandle {
    let gltf = handle.get_gltf(world);

    #[cfg(debug_assertions)]
    info!("Player animations:\n{:#?}", gltf.named_animations.keys());

    let scene = gltf
        .default_scene
        .clone()
        .expect("No default scene in the gltf");

    PlayerCharacterHandle {
        _scene: scene,
        idle_clip: gltf.named_animations["Idle"].clone(),
        run_clip: gltf.named_animations["Run"].clone(),
        hold_sword_clip: gltf.named_animations["HoldSword"].clone(),
        sword_basic_1: gltf.named_animations["SwordBasic1"].clone(),
        sword_basic_2: gltf.named_animations["SwordBasic2"].clone(),
        sword_basic_3: gltf.named_animations["SwordBasic3"].clone(),
    }
}

//
// See <https://bevy.org/examples/animation/animation-masks/>
//
pub(super) const MASK_GROUP_HEAD: u32 = 0;
pub(super) const MASK_GROUP_LEFT_ARM: u32 = 1;
pub(super) const MASK_GROUP_RIGHT_ARM: u32 = 2;
pub(super) const MASK_GROUP_LEFT_HAND: u32 = 3;
pub(super) const MASK_GROUP_RIGHT_HAND: u32 = 4;
pub(super) const MASK_GROUP_LEFT_LEG: u32 = 5;
pub(super) const MASK_GROUP_RIGHT_LEG: u32 = 6;
pub(super) const MASK_GROUP_MAIN_BODY: u32 = MASK_GROUP_PATHS.len() as _;

/// Bones are separated with a '/'. Bone chains belonging to the same mask group are separated with
/// a ':'.
const MASK_GROUP_PATHS: [&str; 7] = [
    // Head
    "CharacterArmature/DEF-spine/DEF-spine.001/DEF-spine.002/DEF-spine.003/DEF-spine.004/DEF-spine.005",
    // Left Arm
    "CharacterArmature/DEF-spine/DEF-spine.001/DEF-spine.002/DEF-spine.003/DEF-shoulder.L:\
    CharacterArmature/DEF-spine/DEF-spine.001/DEF-spine.002/DEF-spine.003/DEF-breast.L",
    // Right Arm
    "CharacterArmature/DEF-spine/DEF-spine.001/DEF-spine.002/DEF-spine.003/DEF-shoulder.R:\
    CharacterArmature/DEF-spine/DEF-spine.001/DEF-spine.002/DEF-spine.003/DEF-breast.R",
    // Left hand
    "CharacterArmature/DEF-spine/DEF-spine.001/DEF-spine.002/DEF-spine.003/DEF-shoulder.L/\
    DEF-upper_arm.L/DEF-forearm.L/DEF-hand.L/DEF-palm.01.L:\
    CharacterArmature/DEF-spine/DEF-spine.001/DEF-spine.002/DEF-spine.003/DEF-shoulder.L/\
    DEF-upper_arm.L/DEF-forearm.L/DEF-hand.L/DEF-palm.02.L:\
    CharacterArmature/DEF-spine/DEF-spine.001/DEF-spine.002/DEF-spine.003/DEF-shoulder.L/\
    DEF-upper_arm.L/DEF-forearm.L/DEF-hand.L/DEF-palm.03.L:\
    CharacterArmature/DEF-spine/DEF-spine.001/DEF-spine.002/DEF-spine.003/DEF-shoulder.L/\
    DEF-upper_arm.L/DEF-forearm.L/DEF-hand.L/DEF-palm.04.L",
    // Right hand
    "CharacterArmature/DEF-spine/DEF-spine.001/DEF-spine.002/DEF-spine.003/DEF-shoulder.R/\
    DEF-upper_arm.R/DEF-forearm.R/DEF-hand.R/DEF-palm.01.R:\
    CharacterArmature/DEF-spine/DEF-spine.001/DEF-spine.002/DEF-spine.003/DEF-shoulder.R/\
    DEF-upper_arm.R/DEF-forearm.R/DEF-hand.R/DEF-palm.02.R:\
    CharacterArmature/DEF-spine/DEF-spine.001/DEF-spine.002/DEF-spine.003/DEF-shoulder.R/\
    DEF-upper_arm.R/DEF-forearm.R/DEF-hand.R/DEF-palm.03.R:\
    CharacterArmature/DEF-spine/DEF-spine.001/DEF-spine.002/DEF-spine.003/DEF-shoulder.R/\
    DEF-upper_arm.R/DEF-forearm.R/DEF-hand.R/DEF-palm.04.R",
    // Left Leg
    "CharacterArmature/DEF-spine/DEF-thigh.L:CharacterArmature/DEF-spine/DEF-pelvis.L",
    // Right Leg
    "CharacterArmature/DEF-spine/DEF-thigh.R:CharacterArmature/DEF-spine/DEF-pelvis.R",
];

pub(super) fn instance_ready_setup_masks(
    event: On<WorldInstanceReady>,
    mut commands: Commands,
    mut animation_graphs: ResMut<Assets<AnimationGraph>>,
    player_character: Res<PlayerCharacterHandle>,
    mut animation_player: Query<&mut AnimationPlayer>,
    query: Query<(Option<&Children>, &Name, Option<&AnimationTargetId>)>,
) {
    let this = query
        .get(event.entity)
        .expect("PlayerCharacter already despawned?");
    let Some(scene_entity) = this.0.and_then(|c| c.iter().next()) else {
        panic!("No scene child");
    };
    let Ok((scene_children, scene_name, _)) = query.get(scene_entity) else {
        panic!("Scene despawned");
    };
    assert_eq!(&**scene_name, "Scene");

    let mut bone_leaves = HashSet::new();
    let mut child_entities = HashSet::new();

    let Some(children) = scene_children else {
        panic!("No Player armature");
    };
    let animation_player_entity = children.iter().next().expect("No Player armature");

    // Build a collection of all "leaf" bones, including their ancestor path.
    traverse_bone_hierarchy(
        &mut bone_leaves,
        &mut commands,
        &query,
        vec![],
        children,
        &mut child_entities,
    );

    // for chain in &bone_leaves {
    //     println!(
    //         "{}",
    //         chain
    //             .iter()
    //             .map(|n| n.to_string())
    //             .collect::<Vec<_>>()
    //             .join("/")
    //     );
    // }

    // A mask group may be composed of multiple disjoint bone chains.
    let mask_group_prefixes: Vec<(u32, Vec<Name>)> =
        MASK_GROUP_PATHS
            .iter()
            .enumerate()
            .fold(vec![], |mut acc, (index, prefix)| {
                prefix.split(':').for_each(|prefix| {
                    let prefix: Vec<_> = prefix.split('/').map(Name::new).collect();
                    acc.push((index as u32, prefix));
                });
                acc
            });

    let mut animation_graph = AnimationGraph::new();
    // Should this be add_blend? or an additive blend node?
    let blend_node = animation_graph.add_blend(1.0, animation_graph.root);

    let mut player = animation_player.get_mut(animation_player_entity).unwrap();

    commands
        .entity(event.entity)
        .insert(PlayerAnimationController::new(
            animation_player_entity,
            &PlayerCharacterAnimations {
                main_body: add_clips(
                    &mut player,
                    &mut animation_graph,
                    blend_node,
                    &player_character,
                ),
                arms: add_clips(
                    &mut player,
                    &mut animation_graph,
                    blend_node,
                    &player_character,
                ),
                legs: add_clips(
                    &mut player,
                    &mut animation_graph,
                    blend_node,
                    &player_character,
                ),
                left_hand: add_clips(
                    &mut player,
                    &mut animation_graph,
                    blend_node,
                    &player_character,
                ),
                right_hand: add_clips(
                    &mut player,
                    &mut animation_graph,
                    blend_node,
                    &player_character,
                ),
            },
        ));

    let mut all_animation_target_ids = HashSet::new();
    // Add all bones to their mask group.
    'outer: for leave in bone_leaves {
        'inner: for (mask_group_index, prefix) in &mask_group_prefixes {
            if leave.starts_with(prefix) {
                // Every bone should belong to only one mask, e.g. a finger bone should belong to
                // the hand mask, not the arm mask.
                for (i, sub_prefix) in &mask_group_prefixes {
                    if i != mask_group_index
                        && leave.starts_with(sub_prefix)
                        && sub_prefix.len() > prefix.len()
                    {
                        continue 'inner;
                    }
                }

                for chain_length in prefix.len()..=leave.len() {
                    let animation_target_id =
                        AnimationTargetId::from_names(leave[..chain_length].iter());

                    animation_graph
                        .add_target_to_mask_group(animation_target_id, *mask_group_index);

                    all_animation_target_ids.insert(animation_target_id);
                }
                continue 'outer;
            }
        }
    }

    // Add "prefix bones", which are bones that are in none of the normal mask groups, as they are
    // the roots of the bones in the mask groups.
    for (_, prefix_chain) in mask_group_prefixes {
        for i in 0..prefix_chain.len() {
            let animation_target_id = AnimationTargetId::from_names(prefix_chain[..i].iter());

            if all_animation_target_ids.insert(animation_target_id) {
                animation_graph.add_target_to_mask_group(animation_target_id, MASK_GROUP_MAIN_BODY);

                all_animation_target_ids.insert(animation_target_id);
            }
        }
    }

    let animation_graph = animation_graphs.add(animation_graph);
    commands
        .entity(animation_player_entity)
        .insert(AnimationGraphHandle(animation_graph));

    // Remove animation targets that aren't in any of the mask groups. If we
    // don't do that, those bones will play all animations at once, which is
    // ugly.
    for entity in child_entities {
        if let Ok((_, _, Some(animation_target_id))) = query.get(entity)
            && !all_animation_target_ids.contains(animation_target_id)
        {
            commands
                .entity(entity)
                .remove::<AnimationTargetId>()
                .remove::<AnimatedBy>();
        }
    }

    // Remove this observer
    commands.entity(event.observer()).despawn();
}

fn traverse_bone_hierarchy(
    leaves: &mut HashSet<Vec<Name>>,
    commands: &mut Commands,
    query: &Query<(Option<&Children>, &Name, Option<&AnimationTargetId>)>,
    parents: Vec<Name>,
    children: &Children,
    entities: &mut HashSet<Entity>,
) {
    for child_entity in children {
        entities.insert(*child_entity);

        if let Ok((children, name, target)) = query.get(*child_entity) {
            match name.as_str() {
                "DEF-hand.L" => {
                    commands
                        .entity(*child_entity)
                        .insert(PlayerCharacterLeftHand);
                }
                "DEF-hand.R" => {
                    commands
                        .entity(*child_entity)
                        .insert(PlayerCharacterRightHand);
                    commands.spawn_scene(bsn! {
                        #Sword
                        ChildOf({*child_entity})
                        WorldAssetRoot("models/Sword.glb#Scene0")
                        Transform {
                            translation: Vec3::new(-0.06, 0.04, -0.12),
                            rotation: Quat::from_euler(EulerRot::XYZ, 95.2, 8.6, 31.5),
                            scale: Vec3::splat(0.156)
                        }
                    });
                }
                _ => {}
            }
            let mut parents = parents.clone();
            parents.push(name.clone());
            if let Some(children) = children {
                traverse_bone_hierarchy(leaves, commands, query, parents, children, entities);
            } else if target.is_some() {
                leaves.insert(parents);
            }
        }
    }
}

fn add_clips(
    player: &mut AnimationPlayer,
    animation_graph: &mut AnimationGraph,
    blend_node: AnimationNodeIndex,
    player_character: &PlayerCharacterHandle,
) -> AnimationNodes {
    std::array::from_fn(|node_id| {
        let speed: f32;
        let mask = u64::MAX;
        let weight = 1.0;
        let clip = match node_id {
            i if i == PlayerAnimationLabel::Idle as usize => {
                speed = 0.5;
                player_character.idle_clip.clone()
            }
            i if i == PlayerAnimationLabel::Running as usize => {
                speed = PLAYER_MOVEMENT_ANIMATION_SPEED;
                player_character.run_clip.clone()
            }
            i if i == PlayerAnimationLabel::HoldSword as usize => {
                speed = 1.;
                player_character.hold_sword_clip.clone()
            }
            i if i == PlayerAnimationLabel::SwordBasic1 as usize => {
                speed = PlayerAttack::BasicSword1.animation_speed();
                player_character.sword_basic_1.clone()
            }
            i if i == PlayerAnimationLabel::SwordBasic2 as usize => {
                speed = PlayerAttack::BasicSword2.animation_speed();
                player_character.sword_basic_2.clone()
            }
            i if i == PlayerAnimationLabel::SwordBasic3 as usize => {
                speed = PlayerAttack::BasicSword3.animation_speed();
                player_character.sword_basic_3.clone()
            }
            _ => panic!("Failure handling animation clips"),
        };
        let animation_graph_node =
            animation_graph.add_clip_with_mask(clip, mask, weight, blend_node);
        player.play(animation_graph_node).set_speed(speed).repeat();

        animation_graph_node
    })
}
