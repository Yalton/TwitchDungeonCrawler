use serde::Serialize;

pub type EntityId = u32;

#[derive(Debug, Clone, Serialize)]
pub enum Event {
    Create(EntityId),
    Destroy(EntityId),
}
