use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

use rand::random;
use tokio::sync::broadcast::Receiver;

use crate::entity::Event;
use crate::layout::{MapBuffer, Room, SquareGenerator};
use crate::utility::Generator;

#[derive(Debug, Clone, Hash, Eq, PartialEq)]
pub struct Username(Arc<String>);

impl<T> From<T> for Username
    where
        T: AsRef<str>,
{
    fn from(value: T) -> Self {
        Username(Arc::new(value.as_ref().to_owned()))
    }
}

#[derive(Debug, Clone, Default)]
pub struct Settings {
    pub seed: Option<u64>,
}

pub type RoomId = usize;

#[derive(Debug)]
struct InstanceInner {
    // TODO: Cache serialized.
    pub users: HashSet<Username>,
    pub rooms: HashMap<RoomId, Room>,
}

#[derive(Debug, Clone)]
pub struct Instance {
    inner: Arc<Mutex<InstanceInner>>,
}

impl Instance {
    pub fn new<T>(mut generator: T, settings: Settings) -> Self
        where
            T: Generator<MapBuffer>,
    {
        let seed = settings.seed.unwrap_or_else(random::<u64>);
        let buffer = generator.generate(seed);

        let inner = Arc::new(Mutex::new(InstanceInner {
            users: HashSet::default(),
            rooms: buffer.rooms().into_iter().enumerate().collect(),
        }));

        Self { inner }
    }

    pub fn connect(&self, username: Username) -> Receiver<Event> {
        let mut lock = self.inner.lock().expect("should not be held");
        lock.users.insert(username.clone());

        // TODO: Get room id.
        let room = lock.rooms.get_mut(&0).unwrap();
        room.spawn(username)
    }

    pub fn disconnect(&self, username: Username) {
        let mut lock = self.inner.lock().expect("should not be held");

        // TODO: Get room id.
        let room = lock.rooms.get_mut(&0).unwrap();
        room.despawn(username.clone());
        lock.users.remove(&username);
    }

    pub fn send_tiles(&self, username: Username)
    {
        let mut lock = self.inner.lock().expect("should not be held");
        // TODO: Get room id.
        let room = lock.rooms.get_mut(&0).unwrap();
        room.update(username)
    }

}

impl Default for Instance {
    fn default() -> Self {
        let gen = SquareGenerator::new((100, 100).into(), 10);
        Instance::new(gen, Settings::default())
    }
}
