use crate::db::schema::pessoas;
use diesel::{
    sql_types::{Integer, Nullable, Text},
    Insertable, Queryable, QueryableByName, Selectable,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Selectable, Queryable, Serialize, Deserialize)]
#[diesel(table_name = pessoas)]
pub struct Pessoa {
    pub id: i32,
    pub nome: String,
    pub data_nascimento: Option<chrono::NaiveDate>,
    pub criado_as: chrono::NaiveDateTime,
}

#[derive(Debug, Clone, Insertable, Serialize, Deserialize)]
#[diesel(table_name = pessoas)]
pub struct NovaPessoa {
    pub nome: String,
    pub data_nascimento: Option<chrono::NaiveDate>,
}

#[derive(Debug, Clone, Queryable, QueryableByName, Serialize, Deserialize)]
pub struct PessoaFE {
    #[diesel(sql_type = Integer)]
    pub id: i32,

    #[diesel(sql_type = Text)]
    pub nome: String,

    #[diesel(sql_type = Nullable<Text>)]
    pub cpf: Option<String>,

    #[diesel(sql_type = Nullable<Text>)]
    pub cnpj: Option<String>,
}
