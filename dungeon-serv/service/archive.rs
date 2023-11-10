use sqlx::PgPool;

#[derive(Debug, Clone)]
pub struct Archive {
    pool: PgPool,
}

impl Archive {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create_user() -> anyhow::Result<()> {
        todo!()
    }

    pub async fn find_user() -> anyhow::Result<()> {
        todo!()
    }
    pub async fn delete_user() -> anyhow::Result<()> {
        todo!()
    }
}
