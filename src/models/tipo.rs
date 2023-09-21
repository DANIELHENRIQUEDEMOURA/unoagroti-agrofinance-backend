use crate::db::schema::tipos;
use diesel::{Insertable, Queryable};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Queryable, Serialize, Deserialize)]
#[diesel(table_name = tipos)]
pub struct Tipo {
    pub id: i32,
    pub tipo: String,
    pub nome: String,
    pub descricao: Option<String>,
    pub caminho_arquivo: Option<String>,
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
    pub caminho_arquivo: Option<&'a str>,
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
    pub caminho_arquivo: Option<&'a str>,
    pub chave: Option<&'a str>,
    pub ordem: Option<i32>,
    pub deletado_as: Option<chrono::NaiveDateTime>,
}
