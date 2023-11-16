use std::any::Any;

pub use component::*;
pub use controller::*;

mod component;
mod controller;

#[derive(Default)]
pub struct EntityBuilder {
    components: Vec<Box<dyn Any>>,
    controller: Option<Box<dyn Controller>>,
}

impl EntityBuilder {
    pub fn with<T: Component>(mut self, component: T) -> Self {
        self.components.push(Box::new(component));
        self
    }

    pub fn build<T: Controller>(self, controller: T) -> Entity {
        Entity::new(self.components, Box::new(controller))
    }
}

pub struct Entity {
    components: Vec<Box<dyn Any>>,
    controller: Box<dyn Controller>,
}

impl Entity {
    fn new(components: Vec<Box<dyn Any>>, controller: Box<dyn Controller>) -> Self {
        Self { components, controller }
    }

    pub fn get<T: Component>(&self) -> Option<&T> {
        self.components.iter().find_map(|x| x.downcast_ref::<T>())
    }

    pub fn builder() -> EntityBuilder {
        EntityBuilder::default()
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    pub fn usage() {
        let entity = Entity::builder()
            .with(DebugComponent {})
            .with(DebugComponent {})
            .build(EnvController {});

        let t1 = entity.get::<DebugComponent>();
        assert!(t1.is_some())
    }
}
