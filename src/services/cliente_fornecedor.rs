use diesel::{
    prelude::*,
    r2d2::{ConnectionManager, PooledConnection},
    PgConnection, QueryResult, RunQueryDsl,
};

use crate::{
    db::schema::cliente_fornecedores::dsl,
    db::schema::pessoa_fisicas::dsl as dsl_pf,
    db::schema::pessoa_juridicas::dsl as dsl_pj,
    db::schema::pessoas::dsl as dsl_pessoas,
    models::cliente_fornecedor::{ClienteFornecedor, ClienteFornecedorFE, NovoClienteFornecedor},
    types::{PaginateData, PaginateResult},
};

pub fn criar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    cliente_fornecedor: NovoClienteFornecedor,
) -> QueryResult<ClienteFornecedor> {
    diesel::insert_into(dsl::cliente_fornecedores)
        .values(cliente_fornecedor)
        .get_result::<ClienteFornecedor>(conn)
}

pub fn pegar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<ClienteFornecedor> {
    dsl::cliente_fornecedores
        .filter(dsl::id.eq(id))
        .get_result::<ClienteFornecedor>(conn)
}

pub fn atualizar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    cliente_fornecedor: ClienteFornecedor,
) -> QueryResult<ClienteFornecedor> {
    diesel::update(dsl::cliente_fornecedores)
        .filter(dsl::id.eq(cliente_fornecedor.id))
        .set((
            dsl::pessoa_id.eq(cliente_fornecedor.pessoa_id),
            dsl::inscricao_estadual.eq(cliente_fornecedor.inscricao_estadual),
            dsl::inscricao_municipal.eq(cliente_fornecedor.inscricao_municipal),
        ))
        .get_result::<ClienteFornecedor>(conn)
}

pub fn deletar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<ClienteFornecedor> {
    diesel::delete(dsl::cliente_fornecedores)
        .filter(dsl::id.eq(id))
        .get_result::<ClienteFornecedor>(conn)
}

pub fn listar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
) -> QueryResult<Vec<ClienteFornecedor>> {
    dsl::cliente_fornecedores.get_results::<ClienteFornecedor>(conn)
}

pub fn pegar_pela_pessoa_id(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    pessoa_id: i32,
) -> QueryResult<ClienteFornecedor> {
    dsl::cliente_fornecedores
        .filter(dsl::pessoa_id.eq(pessoa_id))
        .get_result::<ClienteFornecedor>(conn)
}

pub fn pegar_fe(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<ClienteFornecedorFE> {
    dsl::cliente_fornecedores
        .inner_join(dsl_pessoas::pessoas.on(dsl_pessoas::id.eq(dsl::pessoa_id)))
        .left_join(dsl_pf::pessoa_fisicas.on(dsl_pf::pessoa_id.eq(dsl_pessoas::id)))
        .left_join(dsl_pj::pessoa_juridicas.on(dsl_pj::pessoa_id.eq(dsl_pessoas::id)))
        .select((
            dsl::id,
            dsl_pessoas::nome,
            dsl_pf::cpf.nullable(),
            dsl_pj::cnpj.nullable(),
            dsl::inscricao_estadual,
            dsl::inscricao_municipal,
        ))
        .filter(dsl::id.eq(id))
        .get_result::<ClienteFornecedorFE>(conn)
}

pub fn listar_fe(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
) -> QueryResult<Vec<ClienteFornecedorFE>> {
    dsl::cliente_fornecedores
        .inner_join(dsl_pessoas::pessoas.on(dsl_pessoas::id.eq(dsl::pessoa_id)))
        .left_join(dsl_pf::pessoa_fisicas.on(dsl_pf::pessoa_id.eq(dsl_pessoas::id)))
        .left_join(dsl_pj::pessoa_juridicas.on(dsl_pj::pessoa_id.eq(dsl_pessoas::id)))
        .select((
            dsl::id,
            dsl_pessoas::nome,
            dsl_pf::cpf.nullable(),
            dsl_pj::cnpj.nullable(),
            dsl::inscricao_estadual,
            dsl::inscricao_municipal,
        ))
        .get_results::<ClienteFornecedorFE>(conn)
}

pub fn listar_fe_com_filtros(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: Option<i32>,
    nome: Option<String>,
) -> QueryResult<Vec<ClienteFornecedorFE>> {
    let mut query = dsl::cliente_fornecedores
        .inner_join(dsl_pessoas::pessoas.on(dsl_pessoas::id.eq(dsl::pessoa_id)))
        .left_join(dsl_pf::pessoa_fisicas.on(dsl_pf::pessoa_id.eq(dsl_pessoas::id)))
        .left_join(dsl_pj::pessoa_juridicas.on(dsl_pj::pessoa_id.eq(dsl_pessoas::id)))
        .select((
            dsl::id,
            dsl_pessoas::nome,
            dsl_pf::cpf.nullable(),
            dsl_pj::cnpj.nullable(),
            dsl::inscricao_estadual,
            dsl::inscricao_municipal,
        ))
        .into_boxed();

    if let Some(ref filtro) = id {
        query = query.filter(dsl::id.eq(filtro));
    }

    if let Some(ref filtro) = nome {
        query = query.filter(dsl_pessoas::nome.ilike(format!("%{}%", filtro)));
    }

    query
        .order(dsl_pessoas::nome)
        .limit(20)
        .get_results::<ClienteFornecedorFE>(conn)
}

pub fn paginate_fe(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    pagination: actix_web_pagination::Pagination,
    filtro_nome: Option<String>,
    filtro_inscricao_municipal: Option<String>,
    filtro_inscricao_estadual: Option<String>,
) -> PaginateResult<Vec<ClienteFornecedorFE>> {
    macro_rules! monta_query {
        ($filtro_nome:expr, $filtro_inscricao_municipal:expr, $filtro_inscricao_estadual:expr) => {{
            let mut query = dsl::cliente_fornecedores
                .inner_join(dsl_pessoas::pessoas.on(dsl_pessoas::id.eq(dsl::pessoa_id)))
                .left_join(dsl_pf::pessoa_fisicas.on(dsl_pf::pessoa_id.eq(dsl_pessoas::id)))
                .left_join(dsl_pj::pessoa_juridicas.on(dsl_pj::pessoa_id.eq(dsl_pessoas::id)))
                .select((
                    dsl::id,
                    dsl_pessoas::nome,
                    dsl_pf::cpf.nullable(),
                    dsl_pj::cnpj.nullable(),
                    dsl::inscricao_estadual,
                    dsl::inscricao_municipal,
                ))
                .into_boxed();

            if let Some(ref filtro) = filtro_nome {
                query = query.filter(dsl_pessoas::nome.ilike(format!("%{}%", filtro)));
            }

            if let Some(ref filtro) = filtro_inscricao_municipal {
                query = query.filter(dsl::inscricao_municipal.ilike(format!("%{}%", filtro)));
            }

            if let Some(ref filtro) = filtro_inscricao_estadual {
                query = query.filter(dsl::inscricao_estadual.ilike(format!("%{}%", filtro)));
            }

            query
        }};
    }

    let query = monta_query!(
        filtro_nome,
        filtro_inscricao_municipal,
        filtro_inscricao_estadual
    );
    let dados = crate::include_query_pagination!(query.order(dsl_pessoas::nome), pagination)
        .get_results::<ClienteFornecedorFE>(conn);

    let dados = crate::match_ok_return_err!(dados);

    let query = monta_query!(
        filtro_nome,
        filtro_inscricao_municipal,
        filtro_inscricao_estadual
    );
    let total_registros = query.count().get_result::<i64>(conn);
    let total_registros = crate::match_ok_return_err!(total_registros);

    Ok(PaginateData {
        dados,
        total_registros,
    })
}
