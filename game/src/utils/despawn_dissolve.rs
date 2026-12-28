use bevy::world_serialization::WorldInstanceReady;

use crate::{player::health_bar::PredictedHealth, prelude::*};

pub(super) fn plugin(app: &mut App) {
    app.add_plugins(MaterialPlugin::<
        ExtendedMaterial<StandardMaterial, DissolveMaterialExt>,
    >::default());

    app.add_systems(OnEnter(AppState::Game), load_pipeline);
    app.add_systems(
        Update,
        (use_material_dissolve_ext, update_dissolve_materials),
    );
}

#[derive(Component, Reflect, Debug, Default, Clone)]
#[reflect(Component)]
#[component(on_add)]
/// When the dissolve is completed, a [`DissolveFinished`] event will be triggered on this entity.
pub struct DespawnDissolve {
    finished: bool,
}

impl DespawnDissolve {
    fn on_add(mut world: DeferredWorld, ctx: HookContext) {
        world
            .commands()
            .entity(ctx.entity)
            .despawn_related::<PredictedHealth>();
    }
}

#[derive(EntityEvent, Debug)]
pub struct DissolveFinished {
    pub entity: Entity,
}

fn use_material_dissolve_ext(
    mut commands: Commands,
    dissolve: Query<(Entity, &Transform), Added<DespawnDissolve>>,
    query: Query<(Option<&Children>, Option<&MeshMaterial3d<StandardMaterial>>)>,
    std_materials: Res<Assets<StandardMaterial>>,
    mut materials: ResMut<Assets<ExtendedMaterial<StandardMaterial, DissolveMaterialExt>>>,
) {
    for (root_entity, transform) in dissolve {
        let mut entities = vec![root_entity];
        while let Some(entity) = entities.pop() {
            let Ok((maybe_children, maybe_material)) = query.get(entity) else {
                continue;
            };

            if let Some(std_handle) = maybe_material
                && let Some(std_material) = std_materials.get(std_handle)
            {
                let material = materials.add(ExtendedMaterial {
                    base: std_material.clone(),
                    extension: DissolveMaterialExt {
                        translation: transform.translation,
                        process: 0.,
                        timer: Timer::new(Duration::from_millis(1000), TimerMode::Once),
                        root_entity,
                    },
                });
                commands
                    .entity(entity)
                    .remove::<MeshMaterial3d<StandardMaterial>>()
                    .insert(MeshMaterial3d(material));
            }

            if let Some(children) = maybe_children {
                entities.extend_from_slice(children);
            }
        }
    }
}

#[derive(AsBindGroup, Asset, Reflect, Debug, Clone)]
#[reflect(bevy::asset::Asset)]
struct DissolveMaterialExt {
    #[uniform(100)]
    translation: Vec3,

    #[uniform(101)]
    process: f32,

    root_entity: Entity,
    timer: Timer,
}

impl MaterialExtension for DissolveMaterialExt {
    fn fragment_shader() -> bevy::shader::ShaderRef {
        "shaders/dissolve.wesl".into()
    }

    fn prepass_fragment_shader() -> bevy::shader::ShaderRef {
        "shaders/dissolve_prepass.wesl".into()
    }

    fn alpha_mode() -> Option<AlphaMode> {
        // The mask is not applied directly, but it is needed for the prepass.
        // When this is not set, the shadow stays fully opaque.
        Some(AlphaMode::Mask(1.))
    }
}

fn update_dissolve_materials(
    time: Res<Time>,
    query: Query<(
        &GlobalTransform,
        &MeshMaterial3d<ExtendedMaterial<StandardMaterial, DissolveMaterialExt>>,
    )>,
    mut roots: Query<&mut DespawnDissolve>,
    mut materials: ResMut<Assets<ExtendedMaterial<StandardMaterial, DissolveMaterialExt>>>,
    mut commands: Commands,
) {
    for (transform, material_handle) in query {
        let Some(mut material) = materials.get_mut(material_handle) else {
            continue;
        };
        material.extension.timer.tick(time.delta());
        material.extension.process = material.extension.timer.fraction();
        material.extension.translation = transform.translation();

        if material.extension.timer.is_finished() {
            let entity = material.extension.root_entity;
            if let Ok(mut dissolve) = roots.get_mut(entity)
                && !dissolve.finished
            {
                dissolve.finished = true;
                commands
                    .entity(entity)
                    .remove::<DespawnDissolve>()
                    .trigger(|_| DissolveFinished { entity });
            }
        }
    }
}

fn load_pipeline(mut commands: Commands) {
    commands.spawn_scene(bsn! {
        #DummyDissolve
        WorldAssetRoot("models/Player.glb#Scene0")
        Transform::from_xyz(0., 1., 0.)
        on(|event: On<WorldInstanceReady>, mut commands: Commands| {
            commands.entity(event.entity).insert(DespawnDissolve::default());
        })
        on(|event: On<DissolveFinished>, mut commands: Commands| {
            debug!("Dissolve finished for {}", event.entity);
            commands.entity(event.entity).despawn();
        })
    });
}
