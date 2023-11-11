use axum::extract::FromRef;
use sqlx::PgPool;

pub use archive::Archive;
pub use dungeon::Dungeon;
pub use hashing::Hashing;

mod archive;
mod dungeon;
mod hashing;

#[derive(Debug, Clone)]
pub struct State {
    archive: Archive,
    dungeon: Dungeon,
    hashing: Hashing,
}

impl State {
    pub async fn connect(database: &str) -> anyhow::Result<Self> {
        let pool: anyhow::Result<PgPool> = PgPool::connect(database).await.map_err(Into::into);
        let pool = pool.map_err(|x| x.context("failed to connect to the database"))?;

        let archive = Archive::new(pool);
        let dungeon = Dungeon::new();
        let hashing = Hashing::default();
        Ok(Self {
            archive,
            dungeon,
            hashing,
        })
    }
}

macro_rules! impl_di {
    ($($f:ident: $t:ty),+) => {$(
        impl FromRef<State> for $t {
            fn from_ref(state: &State) -> Self {
                state.$f.clone()
            }
        }
    )+};
}

impl_di!(archive: Archive);
impl_di!(dungeon: Dungeon);
impl_di!(hashing: Hashing);
