use crate::db::schema::pessoas;
use diesel::{Insertable, Queryable, Selectable};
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
