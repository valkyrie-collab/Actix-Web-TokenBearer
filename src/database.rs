use sqlx::postgres::PgPool;

pub struct Database {
    pub database_pool: PgPool,
}

impl Database {
    pub fn new(dp: PgPool) -> Database {
        Database {database_pool: dp}
    }
}