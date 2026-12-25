use crate::prelude::*;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(
        PostUpdate,
        copy_transforms.before(TransformSystems::Propagate),
    );
}

#[derive(Component, Reflect, Clone)]
#[reflect(Component)]
#[relationship(relationship_target = CopyTransformTarget)]
/// Only works on root entities (the entity with this component may not have a [`ChildOf`]
/// component).
pub struct CopyTransform {
    properties: TransformProp,
    /// If [`TransformProp::TRANSLATION`] is set, apply this offset.
    pub offset: Option<Vec3>,
    #[relationship]
    pub target: Entity,
}

#[derive(Component, Reflect, Clone)]
#[reflect(Component)]
#[relationship_target(relationship = CopyTransform)]
pub struct CopyTransformTarget(Vec<Entity>);

#[derive(Reflect, Default, Clone, Copy)]
struct TransformProp(u8);

bitflags::bitflags! {
    impl TransformProp: u8 {
        const TRANSLATION = 0b0000_0001;
        const ROTATION = 0b0000_0010;
        const SCALE = 0b0000_0100;
    }
}

impl Default for CopyTransform {
    fn default() -> Self {
        Self {
            properties: TransformProp::default(),
            offset: None,
            target: Entity::PLACEHOLDER,
        }
    }
}

#[allow(unused)]
impl CopyTransform {
    pub fn new(copy_from: Entity) -> Self {
        Self {
            target: copy_from,
            ..Default::default()
        }
    }

    pub fn copy_translation(mut self) -> Self {
        self.properties |= TransformProp::TRANSLATION;
        self
    }

    pub fn copy_rotation(mut self) -> Self {
        self.properties |= TransformProp::ROTATION;
        self
    }

    pub fn copy_scale(mut self) -> Self {
        self.properties |= TransformProp::SCALE;
        self
    }

    /// Enables copy translation, else the offset would not make sense.
    pub fn with_offset(mut self, offset: Vec3) -> Self {
        self.offset = Some(offset);
        self.properties |= TransformProp::TRANSLATION;
        self
    }

    pub fn copy_all(mut self) -> Self {
        self.properties = TransformProp::all();
        self
    }
}

fn copy_transforms(
    query: Query<(&mut Transform, &CopyTransform), Without<ChildOf>>,
    targets: Query<(&Transform, Option<&ChildOf>), Without<CopyTransform>>,
) {
    for (mut transform, copy) in query {
        // Deepest child first, going up the hierarchy.
        let mut hierarchy = vec![];
        build_hierarchy(copy.target, &targets, &mut hierarchy);

        let mut target = Transform::default();
        for transform in hierarchy.into_iter().rev() {
            target.translation += target.rotation * transform.translation;
            target.rotation *= transform.rotation;
            target.scale *= transform.scale;
        }

        if copy.properties.contains(TransformProp::TRANSLATION) {
            transform.translation = target.translation;
            if let Some(offset) = copy.offset {
                transform.translation += offset;
            }
        }

        if copy.properties.contains(TransformProp::ROTATION) {
            transform.rotation = target.rotation;
        }

        if copy.properties.contains(TransformProp::SCALE) {
            transform.scale = target.scale;
        }
    }
}

fn build_hierarchy(
    target: Entity,
    query: &Query<(&Transform, Option<&ChildOf>), Without<CopyTransform>>,
    hierarchy: &mut Vec<Transform>,
) {
    let Ok((transform, maybe_childof)) = query.get(target) else {
        warn!("Failed to find target entity {target} while building hierarchy for CopyTransform");
        return;
    };

    hierarchy.push(*transform);
    if let Some(parent) = maybe_childof {
        build_hierarchy(parent.0, query, hierarchy);
    }
}
