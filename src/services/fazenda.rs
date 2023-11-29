use diesel::{
    prelude::*,
    r2d2::{ConnectionManager, PooledConnection},
    PgConnection, QueryResult, RunQueryDsl,
};

use crate::{
    db::schema::fazendas::dsl,
    models::fazenda::{Fazenda, NovaFazenda},
    types::{AgroError, AgroResult},
};

pub fn criar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    fazenda: NovaFazenda,
) -> QueryResult<Fazenda> {
    diesel::insert_into(dsl::fazendas)
        .values(fazenda)
        .get_result::<Fazenda>(conn)
}

pub fn pegar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<Fazenda> {
    dsl::fazendas
        .filter(dsl::id.eq(id))
        .get_result::<Fazenda>(conn)
}

pub fn atualizar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    fazenda: Fazenda,
) -> QueryResult<Fazenda> {
    diesel::update(dsl::fazendas)
        .filter(dsl::id.eq(fazenda.id))
        .set((
            dsl::responsavel_id.eq(fazenda.responsavel_id),
            dsl::nome.eq(fazenda.nome),
        ))
        .get_result::<Fazenda>(conn)
}

pub fn deletar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> AgroResult<Fazenda> {
    let tem_safra = super::safra::tem_registro_para_fazenda(conn, id);
    if tem_safra {
        return Err(AgroError::Custom(
            "Não será possível remover a fazenda porque existem safras atreladas a ela",
        ));
    }

    diesel::delete(dsl::fazendas)
        .filter(dsl::id.eq(id))
        .get_result::<Fazenda>(conn)
        .map_err(|err| AgroError::Diesel(err))
}

pub fn listar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
) -> QueryResult<Vec<Fazenda>> {
    dsl::fazendas.get_results::<Fazenda>(conn)
}
