use bob_engine::runtime::assets::AssetHandle;
use bob_engine::runtime::ecs::Entity;
use bob_engine::runtime::ecs::SystemBase;
use bob_engine::runtime::ecs::DynamicWorld;
use bob_engine::runtime::ecs::Template;
use bob_engine::runtime::ecs::core_components::Transform;
use bob_engine::runtime::math::Float2;
use bob_engine::runtime::rendering::BatchHandle;
use bob_engine::runtime::rendering::PipelineKey;
use bob_engine::runtime::rendering::sprite_rendering::components::Sprite;
use bob_engine::runtime::rendering::sprite_rendering::{SpriteAnimation, SpriteSheetBinder};


use crate::units::martian_trooper;
use std::sync::Arc;

pub struct Spawner {
    counter: f32,
    marshian_template: Arc<dyn Template>,
    pub martian_sprite: usize,
    pub martian_binder: SpriteSheetBinder,
}

impl SystemBase for Spawner {
    fn on_start(&mut self, world: &Arc<DynamicWorld>) {
        println!("Spawner initiated");
        let entity = world.create_entity();
        world.add_component_safe(entity, self.martian_binder.new_sprite_at_frame([0.0, 0.0]));
        world.add_component_safe(entity, BatchHandle::new(AssetHandle::new(self.martian_sprite, None), PipelineKey::Sprite));
        world.add_component_safe(entity, Transform::new(Float2::new(0.0, 0.0), 0.0));
    }
    fn on_update(&mut self, world: &Arc<DynamicWorld>) {
        let entity = world.create_entity();
        world.add_component_safe(entity, self.martian_binder.new_sprite_at_frame([0.0, 0.0]));
        world.add_component_safe(entity, BatchHandle::new(AssetHandle::new(self.martian_sprite, None), PipelineKey::Sprite));
        world.add_component_safe(entity, Transform::new(Float2::new(0.0, 0.0), 0.0));

        let mut e: Entity = Entity(0);
        world.for_each::<Sprite>(|entity, _| {
            e = entity;
        });
        world.destroy_entity(e);
    }
    fn on_destroy(&mut self, _world: &Arc<DynamicWorld>) {

    }
}
impl Spawner {
    pub fn new() -> Self {
        let martian_anim = SpriteAnimation::new(std::vec![[0.0, 0.0]]);
        Self {
            marshian_template: Arc::new(martian_trooper::MartianTrooperTemplate::new()),
            counter: 0.0,
            martian_sprite: crate::constants::martian_sprite,
            martian_binder: SpriteSheetBinder::new(1, 1, Some(martian_anim))
        }
    }
}
