use crate::prelude::*;

pub(super) fn plugin(app: &mut App) {
    app.add_plugins(MaterialPlugin::<HealthBarMaterial>::default());

    app.add_systems(
        Update,
        (spawn_health_bars, sync_health, update_health_materials),
    );
}

#[derive(Component, Reflect, Debug)]
#[reflect(Component)]
#[relationship_target(relationship = HealthBarOf, linked_spawn)]
pub struct PredictedHealth {
    #[relationship]
    health_bar: Entity,
    pub health: Health,
    handle: Handle<HealthBarMaterial>,
}

#[derive(Component, Reflect, Debug)]
#[reflect(Component)]
#[relationship(relationship_target = PredictedHealth)]
pub struct HealthBarOf(Entity);

fn spawn_health_bars(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<HealthBarMaterial>>,
    query: Query<
        (Entity, &Health),
        (
            Or<(With<MainCharacter>, With<ScriptedPlayer>)>,
            Without<PredictedHealth>,
        ),
    >,
    inner: Option<Single<(Entity, &ChildOf), With<InnerMainCharacter>>>,
) {
    for (entity, health) in query {
        let mesh = meshes.add(Plane3d::new(Vec3::Z, Vec2::new(0.5, 0.04)));
        let material = materials.add(HealthBarMaterial {
            current: health.fraction(),
            authoritative: health.fraction(),
            predicted: health.fraction(),
            timer: Timer::new(Duration::from_millis(400), TimerMode::Once),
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
        commands.entity(entity).insert(PredictedHealth {
            health_bar: bar_entity,
            health: *health,
            handle: material,
        });
    }
}

fn sync_health(
    query: Query<(&Health, &PredictedHealth), Or<(Changed<Health>, Changed<PredictedHealth>)>>,
    mut materials: ResMut<Assets<HealthBarMaterial>>,
) {
    for (health, predicted) in query {
        if let Some(mut material) = materials.get_mut(&predicted.handle) {
            material.authoritative = health.fraction();
            if material.predicted != predicted.health.fraction() {
                material.predicted = predicted.health.fraction();
                material.timer.reset();
            }
        }
    }
}

#[derive(AsBindGroup, Debug, Clone, Asset, TypePath)]
struct HealthBarMaterial {
    #[uniform(0)]
    current: f32,
    #[uniform(1)]
    predicted: f32,
    timer: Timer,
    authoritative: f32,
}

impl Material for HealthBarMaterial {
    fn fragment_shader() -> bevy::shader::ShaderRef {
        "shaders/health_bar.wesl".into()
    }
}

fn update_health_materials(time: Res<Time>, mut materials: ResMut<Assets<HealthBarMaterial>>) {
    for (_, material) in materials.iter_mut() {
        material.timer.tick(time.delta());
        if !material.timer.is_finished() || material.timer.just_finished() {
            material.current = material.authoritative
                - (material.authoritative - material.predicted) * material.timer.fraction();
        }
    }
}
