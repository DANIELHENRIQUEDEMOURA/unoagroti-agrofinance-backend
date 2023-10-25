use diesel::result::Error as DieselError;

use diesel::{
    prelude::*,
    r2d2::{ConnectionManager, PooledConnection},
    PgConnection, QueryResult, RunQueryDsl,
};

use crate::models::tipo::AtualizarTipo;
use crate::{
    db::schema::tipos::dsl,
    models::tipo::{NovoTipo, Tipo, TipoFE},
};

use super::current_timestamp;

const TIPOS_VALIDOS: [&str; 7] = [
    "FORMA_PAGAMENTO",
    "PRODUTO_TIPO",
    "PERIODO_AGRICOLA",
    "SISTEMA_MANEJO",
    "PRATICAS_AGRICOLAS",
    "OPERACAO_FORMA_GERAR_NUMERACAO",
    "UNIDADE_MEDIDA",
];

pub enum ErroSalvar {
    ChaveParaEsseTipoEmUso,
    TipoInvalido,
    OutroErro(DieselError),
}

impl std::fmt::Display for ErroSalvar {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ErroSalvar::ChaveParaEsseTipoEmUso => write!(f, "Essa chave já está em uso"),
            ErroSalvar::TipoInvalido => write!(f, "O tipo informado não é válido"),
            ErroSalvar::OutroErro(error) => match error {
                diesel::result::Error::NotFound => write!(f, "Tipo não localizado"),
                _ => write!(f, "{}", error),
            },
        }
    }
}

impl From<DieselError> for ErroSalvar {
    fn from(err: DieselError) -> Self {
        ErroSalvar::OutroErro(err)
    }
}

pub fn criar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    tipo: NovoTipo,
) -> Result<Tipo, ErroSalvar> {
    if !TIPOS_VALIDOS.contains(&tipo.tipo) {
        return Err(ErroSalvar::TipoInvalido);
    }

    if let Some(chave) = tipo.chave.clone() {
        let tipo_ja_existe = pegar_pelo_tipo_chave(conn, tipo.tipo.to_string(), chave.to_string());

        return match tipo_ja_existe {
            Ok(_) => Err(ErroSalvar::ChaveParaEsseTipoEmUso),
            Err(DieselError::NotFound) => diesel::insert_into(dsl::tipos)
                .values(tipo)
                .get_result::<Tipo>(conn)
                .map_err(|err| ErroSalvar::OutroErro(err)),
            Err(err) => Err(ErroSalvar::OutroErro(err)),
        };
    }

    diesel::insert_into(dsl::tipos)
        .values(tipo)
        .get_result::<Tipo>(conn)
        .map_err(|err| ErroSalvar::OutroErro(err))
}

pub fn pegar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<TipoFE> {
    dsl::tipos.filter(dsl::id.eq(id)).get_result::<TipoFE>(conn)
}

pub fn pegar_pelo_tipo_chave(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    tipo: String,
    chave: String,
) -> QueryResult<Tipo> {
    dsl::tipos
        .filter(dsl::tipo.eq(tipo))
        .filter(dsl::chave.eq(chave))
        .get_result::<Tipo>(conn)
}

pub fn atualizar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    tipo: AtualizarTipo,
) -> Result<Tipo, ErroSalvar> {
    if !TIPOS_VALIDOS.contains(&tipo.tipo) {
        return Err(ErroSalvar::TipoInvalido);
    }

    diesel::update(dsl::tipos)
        .filter(dsl::id.eq(tipo.id))
        .set((
            dsl::tipo.eq(tipo.tipo),
            dsl::nome.eq(tipo.nome),
            dsl::descricao.eq(tipo.descricao),
            dsl::chave.eq(tipo.chave),
            dsl::ordem.eq(tipo.ordem),
            dsl::deletado_as.eq(tipo.deletado_as),
        ))
        .get_result::<Tipo>(conn)
        .map_err(|err| ErroSalvar::OutroErro(err))
}

pub fn inativar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    id: i32,
) -> QueryResult<Tipo> {
    diesel::update(dsl::tipos)
        .filter(dsl::id.eq(id))
        .set(dsl::deletado_as.eq(current_timestamp()))
        .get_result::<Tipo>(conn)
}

pub fn listar_todos(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
) -> QueryResult<Vec<TipoFE>> {
    dsl::tipos
        .order((dsl::ordem, dsl::nome))
        .get_results::<TipoFE>(conn)
}

pub fn listar(
    conn: &mut PooledConnection<ConnectionManager<PgConnection>>,
    tipo: String,
) -> QueryResult<Vec<TipoFE>> {
    dsl::tipos
        .filter(dsl::tipo.eq(tipo))
        .order((dsl::ordem, dsl::nome))
        .get_results::<TipoFE>(conn)
}

pub fn caminho_arquivo(id: i32) -> String {
    format!("{}/tipos{}/imagem.jpeg", super::files::static_path(), super::files::make_path(id))
}
