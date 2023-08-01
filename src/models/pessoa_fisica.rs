use crate::db::schema::pessoa_fisicas;
use diesel::{Insertable, Queryable};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Queryable, Serialize, Deserialize)]
#[diesel(table_name = pessoa_fisicas)]
pub struct PessoaFisica {
    pub id: i32,
    pub pessoa_id: i32,
    pub sobrenome: String,
    pub cpf: String,
}

#[derive(Debug, Clone, Insertable, Serialize, Deserialize)]
#[diesel(table_name = pessoa_fisicas)]
pub struct NovaPessoaFisica {
    pub pessoa_id: i32,
    pub sobrenome: String,
    pub cpf: String,
}
