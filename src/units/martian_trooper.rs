use std::any::Any;
use std::sync::Arc;

use bob_engine::runtime::assets::AssetHandle;
use bob_engine::runtime::ecs::SystemBase;
use bob_engine::runtime::ecs::DynamicWorld;
use bob_engine::runtime::ecs::core_components::Transform;
use bob_engine::runtime::math::Float2;
use bob_engine::runtime::rendering::BatchHandle;
use bob_engine::runtime::rendering::PipelineKey;
use bob_engine::runtime::ecs::Template;
use bob_engine::runtime::rendering::sprite_rendering::{SpriteAnimation, SpriteSheetBinder};

use crate::constants;


pub struct MartianTrooperTemplate {   
    martian_binder: SpriteSheetBinder,
}

pub struct MartianTrooperOveride {
    pub position: Float2,
}
impl MartianTrooperOveride {
    pub fn new(position: Float2) -> Self {
        Self { position }
    }
}
impl MartianTrooperTemplate {
    pub fn new() -> Self {
        let martian_anim = SpriteAnimation::new(std::vec![[0.0, 0.0]]);
        Self { 
            martian_binder: SpriteSheetBinder::new(1, 1, Some(martian_anim)), 
        }
    }
}
impl Template for MartianTrooperTemplate {
    fn instantiate(&self, world: &Arc<DynamicWorld>, overides: &(dyn Any + Send + Sync + 'static)) {
        if let Some(ov) = overides.downcast_ref::<MartianTrooperOveride>() {
            let position = ov.position;

            let entity = world.create_entity();
            world.add_component_safe(entity, self.martian_binder.new_sprite_at_frame([0.0, 0.0]));
            world.add_component_safe(entity, BatchHandle::new(AssetHandle::new(constants::martian_sprite, None), PipelineKey::Sprite));
            world.add_component_safe(entity, Transform::new(Float2::new(0.0, 0.0), 0.0));
        }
    }
}

#[inline]
pub fn spawn_martian_soldier(world: &Arc<DynamicWorld>) { 
    let martian_anim: SpriteAnimation = SpriteAnimation::new(std::vec![[0.0, 0.0]]);
    let martian_binder: SpriteSheetBinder = SpriteSheetBinder::new(1, 1, Some(martian_anim));

    let entity = world.create_entity();
    world.add_component_safe(entity, martian_binder.new_sprite_at_frame([0.0, 0.0]));
    world.add_component_safe(entity, BatchHandle::new(AssetHandle::new(constants::martian_sprite, None), PipelineKey::Sprite));
    world.add_component_safe(entity, Transform::new(Float2::new(0.0, 0.0), 0.0));
}