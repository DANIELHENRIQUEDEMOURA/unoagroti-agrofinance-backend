use crate::db::schema::tipos;
use diesel::{Insertable, Queryable};
use serde::{Deserialize, Serialize};

type DB = diesel::pg::Pg;

#[derive(Debug, Clone, Queryable, Serialize, Deserialize)]
pub struct Tipo {
    pub id: i32,
    pub tipo: String,
    pub nome: String,
    pub descricao: Option<String>,
    pub chave: Option<String>,
    pub ordem: Option<i32>,
    pub deletado_as: Option<chrono::NaiveDateTime>,
}

#[derive(Debug, Clone, Insertable, Serialize, Deserialize)]
#[diesel(table_name = tipos)]
pub struct NovoTipo<'a> {
    pub tipo: &'a str,
    pub nome: &'a str,
    pub descricao: Option<&'a str>,
    pub chave: Option<&'a str>,
    pub ordem: Option<i32>,
}

#[derive(Debug, Clone, Insertable, Serialize, Deserialize)]
#[diesel(table_name = tipos)]
pub struct AtualizarTipo<'a> {
    pub id: i32,
    pub tipo: &'a str,
    pub nome: &'a str,
    pub descricao: Option<&'a str>,
    pub chave: Option<&'a str>,
    pub ordem: Option<i32>,
    pub deletado_as: Option<chrono::NaiveDateTime>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TipoFE {
    pub id: i32,
    pub tipo: String,
    pub nome: String,
    pub descricao: Option<String>,
    pub chave: Option<String>,
    pub ordem: Option<i32>,
    pub deletado_as: Option<chrono::NaiveDateTime>,
    pub caminho_arquivo: String,
}

impl Queryable<tipos::SqlType, DB> for TipoFE {
    type Row = (
        i32,
        String,
        String,
        Option<String>,
        Option<String>,
        Option<i32>,
        Option<chrono::NaiveDateTime>,
    );

    fn build(row: Self::Row) -> diesel::deserialize::Result<Self> {
        Ok(TipoFE {
            id: row.0,
            tipo: row.1,
            nome: row.2,
            descricao: row.3,
            chave: row.4,
            ordem: row.5,
            deletado_as: row.6,
            caminho_arquivo: crate::services::tipo::caminho_arquivo(row.0),
        })
    }
}
