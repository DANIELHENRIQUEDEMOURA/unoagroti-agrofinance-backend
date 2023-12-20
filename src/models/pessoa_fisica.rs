use crate::db::schema::pessoa_fisicas;
use diesel::{Insertable, Queryable};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Queryable, Serialize, Deserialize)]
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

#[derive(Debug, Clone, Queryable, Serialize, Deserialize)]
pub struct PessoaFisicaFE {
    pub id: i32,
    pub pessoa_id: i32,
    pub nome: String,
    pub sobrenome: String,
    #[diesel(deserialize_as = crate::db::mascara_cpf::MascaraCpf)]
    pub cpf: String,
}
