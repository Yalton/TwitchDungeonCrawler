use std::collections::HashMap;
use std::sync::Arc;

use rand::random;

use crate::layout::{MapBuffer, Room, SquareGenerator};
use crate::utility::Generator;

#[derive(Debug, Clone)]
pub struct Username(Arc<String>);

#[derive(Debug, Clone, Default)]
pub struct Settings {
    pub seed: Option<u64>,
}

pub type RoomId = usize;

#[derive(Debug)]
struct InstanceInner {
    // TODO: Cache serialized.
    pub rooms: HashMap<RoomId, Room>,
}

#[derive(Debug, Clone)]
pub struct Instance {
    inner: Arc<InstanceInner>,
}

impl Instance {
    pub fn new<T>(mut generator: T, settings: Settings) -> Self
        where
            T: Generator<MapBuffer>,
    {
        let seed = settings.seed.unwrap_or_else(random::<u64>);
        let buffer = generator.generate(seed);

        let inner = Arc::new(InstanceInner {
            rooms: buffer.rooms().into_iter().enumerate().collect()
        });

        Self {
            inner,
        }
    }

    pub fn room(&self, id: RoomId) -> Option<&Room> {
        self.inner.rooms.get(&id)
    }
}

impl Default for Instance {
    fn default() -> Self {
        let settings = Settings::default();
        let generator = SquareGenerator::new((100, 100).into(), 10);
        Instance::new(generator, settings)
    }
}
