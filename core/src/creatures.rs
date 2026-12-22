use crate::prelude::*;

#[derive(ByteRepr, Component, Reflect, Default, Debug, PartialEq, Clone, Copy)]
pub struct Health {
    pub current: u32,
    pub max: u32,
}

impl Health {
    pub fn new(max: u32) -> Self {
        Self { current: max, max }
    }

    pub fn fraction(&self) -> f32 {
        self.current as f32 / self.max as f32
    }

    pub fn deal_damage(&mut self, damage: u32) {
        self.current = self.current.saturating_sub(damage);
    }
}
