use diesel::{
    prelude::*,
    r2d2::{ConnectionManager, PooledConnection},
    PgConnection, QueryResult, RunQueryDsl,
};

use crate::{db::schema::moedas::dsl, models::moeda::Moeda};

pub fn pegar_pela_sigla(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    sigla: String,
) -> QueryResult<Moeda> {
    dsl::moedas
        .filter(dsl::sigla.eq(sigla))
        .get_result::<Moeda>(conn)
}
