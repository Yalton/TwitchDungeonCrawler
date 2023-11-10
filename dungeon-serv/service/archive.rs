use sqlx::PgPool;

#[derive(Debug, Clone)]
pub struct Archive {
    pool: PgPool,
}

impl Archive {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}
