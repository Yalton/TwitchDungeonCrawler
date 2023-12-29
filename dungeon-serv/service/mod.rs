use axum::extract::FromRef;
use sqlx::PgPool;

pub use account::Account;
pub use dungeon::Dungeon;
pub use hashing::Hashing;

mod account;
mod dungeon;
mod hashing;

#[derive(Debug, Clone)]
pub struct State {
    account: Account,
    dungeon: Dungeon,
    hashing: Hashing,
}

impl State {
    pub async fn connect(database: &str) -> anyhow::Result<Self> {
        let pool: anyhow::Result<PgPool> = PgPool::connect(database).await.map_err(Into::into);
        let pool = pool.map_err(|x| x.context("failed to connect to the database"))?;

        Ok(Self {
            account: Account::new(pool),
            dungeon: Dungeon::new(),
            hashing: Hashing::default(),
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

impl_di!(account: Account);
impl_di!(dungeon: Dungeon);
impl_di!(hashing: Hashing);
