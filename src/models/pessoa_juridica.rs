use crate::db::schema::pessoa_juridicas;
use diesel::{Insertable, Queryable};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Queryable, Serialize, Deserialize)]
#[diesel(table_name = pessoa_juridicas)]
pub struct PessoaJuridica {
    pub id: i32,
    pub pessoa_id: i32,
    pub razao_social: String,
    pub cnpj: String,
}

#[derive(Debug, Clone, Insertable, Serialize, Deserialize)]
#[diesel(table_name = pessoa_juridicas)]
pub struct NovaPessoaJuridica {
    pub pessoa_id: i32,
    pub razao_social: String,
    pub cnpj: String,
}
