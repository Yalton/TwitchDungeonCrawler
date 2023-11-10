use axum::extract::FromRef;
use sqlx::PgPool;

pub use archive::Archive;
pub use dungeon::Dungeon;

mod archive;
mod dungeon;

#[derive(Debug, Clone)]
pub struct State {
    archive: Archive,
    dungeon: Dungeon,
}

impl State {
    pub async fn connect(database: &str) -> anyhow::Result<Self> {
        let pool: anyhow::Result<PgPool> = PgPool::connect(database).await.map_err(Into::into);
        let pool = pool.map_err(|x| x.context("failed to connect to the database"))?;

        let archive = Archive::new(pool);
        let dungeon = Dungeon::new();
        Ok(Self { archive, dungeon })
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
