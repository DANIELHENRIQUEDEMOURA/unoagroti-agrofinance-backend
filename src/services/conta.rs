use diesel::{
    prelude::*,
    r2d2::{ConnectionManager, PooledConnection},
    PgConnection, QueryResult, RunQueryDsl,
};

use crate::{
    db::schema::contas::dsl,
    models::conta::{Conta, NovaConta},
    types::{AgroError, AgroResult},
};

pub fn criar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    conta: NovaConta,
) -> QueryResult<Conta> {
    diesel::insert_into(dsl::contas)
        .values(conta)
        .get_result::<Conta>(conn)
}

pub fn pegar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<Conta> {
    dsl::contas.filter(dsl::id.eq(id)).get_result::<Conta>(conn)
}

pub fn atualizar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    conta: Conta,
) -> QueryResult<Conta> {
    diesel::update(dsl::contas)
        .filter(dsl::id.eq(conta.id))
        .set((
            dsl::entidade_id.eq(conta.entidade_id),
            dsl::nome.eq(conta.nome),
            dsl::deletado_as.eq(conta.deletado_as),
        ))
        .get_result::<Conta>(conn)
}

pub fn deletar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> AgroResult<Conta> {
    let tem_conta_bancarias = super::conta_bancaria::tem_lancamento_envolvenco_conta(conn, id);
    if tem_conta_bancarias {
        return Err(AgroError::Custom(
            "Não será possível remover a conta porque existe uma conta bancaria atrelada a ela",
        ));
    }

    let tem_duplicatas = super::duplicata::tem_lancamento_envolvenco_conta(conn, id);
    if tem_duplicatas {
        return Err(AgroError::Custom("Não será possível remover a conta porque existem movimentações financeiras atreladas a ela"));
    }

    diesel::delete(dsl::contas)
        .filter(dsl::id.eq(id))
        .get_result::<Conta>(conn)
        .map_err(|err| AgroError::Diesel(err))
}

pub fn listar_da_entidade(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    entidade_id: i32,
) -> QueryResult<Vec<Conta>> {
    dsl::contas
        .filter(dsl::entidade_id.eq(entidade_id))
        .order(dsl::nome)
        .get_results::<Conta>(conn)
}
