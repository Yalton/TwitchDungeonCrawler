use sqlx::PgPool;

#[derive(Debug, Clone)]
pub struct Account {
    pool: PgPool,
}

#[derive(Debug)]
pub struct CreateSession<'a> {
    token: &'a str,
    ip_addr: &'a str,
    user_agent: &'a str,
}

#[derive(Debug)]
pub struct CreateUser<'a> {
    session: CreateSession<'a>,
    username: &'a str,
    email: &'a str,
    password: &'a str,
}

impl Account {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create_user(&self, user: CreateUser<'_>) -> anyhow::Result<()> {
        // sqlx::query("")
        todo!()
    }

    pub async fn find_user(&self) -> anyhow::Result<()> {
        todo!()
    }

    pub async fn delete_user(&self) -> anyhow::Result<()> {
        todo!()
    }
}
