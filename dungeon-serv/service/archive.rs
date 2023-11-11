use sqlx::PgPool;

#[derive(Debug, Clone)]
pub struct Archive {
    pool: PgPool,
}

#[derive(Debug)]
pub struct CreateUser<'a> {
    username: &'a str,
    email: &'a str,
    password: &'a str,
}

impl Archive {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create_user(&self, user: CreateUser<'_>) -> anyhow::Result<()> {
        todo!()
    }

    pub async fn find_user(&self) -> anyhow::Result<()> {
        todo!()
    }
    pub async fn delete_user(&self) -> anyhow::Result<()> {
        todo!()
    }
}
