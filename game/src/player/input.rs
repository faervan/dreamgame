use crate::prelude::*;

pub(super) fn plugin(app: &mut App) {
    app.insert_resource(InputBuffer {
        timer: Timer::new(Duration::from_millis(500), TimerMode::Once),
        key: None,
    });

    app.add_systems(Update, buffer_input);
}

#[derive(Resource, Reflect, Debug)]
#[reflect(Resource)]
pub struct InputBuffer {
    timer: Timer,
    key: Option<KeyCode>,
}

impl InputBuffer {
    pub fn read_key(&mut self, key: KeyCode) -> bool {
        self.key.take_if(|k| *k == key).is_some()
    }
}

fn buffer_input(
    mut buffer: ResMut<InputBuffer>,
    time: Res<Time>,
    input: Res<ButtonInput<KeyCode>>,
) {
    for key in input.get_just_pressed() {
        if matches!(*key, KeyCode::KeyQ) {
            buffer.timer.reset();
            buffer.key = Some(*key);
            return;
        }
    }

    buffer.timer.tick(time.delta());
    if buffer.timer.just_finished() {
        buffer.key.take();
    }
}
