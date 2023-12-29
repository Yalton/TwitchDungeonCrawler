use dungeon_core::server::Instance;

#[derive(Debug, Clone)]
pub struct Dungeon {
    instance: Instance,
}

impl Dungeon {
    pub fn new() -> Self {
        let instance = Instance::default();
        Self { instance }
    }

    pub fn instance(&self) -> Instance {
        self.instance.clone()
    }
}
