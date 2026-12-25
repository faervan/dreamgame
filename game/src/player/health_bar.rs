use crate::prelude::*;

pub(super) fn plugin(app: &mut App) {
    app.add_plugins(MaterialPlugin::<HealthBarMaterial>::default());

    app.add_systems(Update, (spawn_health_bars, sync_health));
}

#[derive(Component, Reflect, Debug)]
#[reflect(Component)]
#[relationship_target(relationship = HealthBarOf, linked_spawn)]
struct HasHealthBar {
    #[relationship]
    target: Entity,
    handle: Handle<HealthBarMaterial>,
}

#[derive(Component, Reflect, Debug)]
#[reflect(Component)]
#[relationship(relationship_target = HasHealthBar)]
struct HealthBarOf(Entity);

fn spawn_health_bars(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<HealthBarMaterial>>,
    query: Query<
        (Entity, &Health),
        (
            Or<(With<MainCharacter>, With<ScriptedPlayer>)>,
            Without<HasHealthBar>,
        ),
    >,
    inner: Option<Single<(Entity, &ChildOf), With<InnerMainCharacter>>>,
) {
    for (entity, health) in query {
        let mesh = meshes.add(Plane3d::new(Vec3::Z, Vec2::new(0.5, 0.04)));
        let material = materials.add(HealthBarMaterial {
            health_fraction: health.fraction(),
        });
        let parent_entity = if let Some(inner) = &inner
            && inner.1.0 == entity
        {
            inner.0
        } else {
            entity
        };
        let bar_entity = commands
            .spawn_scene(bsn! {
                #HealthBar
                Mesh3d(mesh)
                MeshMaterial3d::<HealthBarMaterial>({material.clone()})
                NotShadowCaster
                NotShadowReceiver
                utils::Billboarded
                utils::CopyTransform::new(parent_entity).with_offset(Vec3::new(0., 1.1, 0.))
            })
            .id();
        commands.entity(entity).insert(HasHealthBar {
            target: bar_entity,
            handle: material,
        });
    }
}

fn sync_health(
    query: Query<(&Health, &HasHealthBar), Changed<Health>>,
    mut materials: ResMut<Assets<HealthBarMaterial>>,
) {
    for (health, bar) in query {
        if let Some(mut material) = materials.get_mut(&bar.handle) {
            material.health_fraction = health.fraction();
        }
    }
}

#[derive(AsBindGroup, Debug, Clone, Asset, TypePath)]
struct HealthBarMaterial {
    #[uniform(0)]
    health_fraction: f32,
}

impl Material for HealthBarMaterial {
    fn fragment_shader() -> bevy::shader::ShaderRef {
        "shaders/health_bar.wesl".into()
    }
}
