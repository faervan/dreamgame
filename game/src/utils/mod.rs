use crate::prelude::*;

mod billboard;
pub use billboard::Billboarded;

mod copy_transform;
pub use copy_transform::CopyTransform;

mod despawn_dissolve;
pub use despawn_dissolve::{DespawnDissolve, DissolveFinished};

pub(super) fn plugin(app: &mut App) {
    app.add_plugins((
        billboard::plugin,
        copy_transform::plugin,
        despawn_dissolve::plugin,
    ));
}
