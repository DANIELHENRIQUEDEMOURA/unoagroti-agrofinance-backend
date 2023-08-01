use crate::db::schema::moedas;
use diesel::{Insertable, Queryable};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Queryable, Serialize, Deserialize)]
#[diesel(table_name = moedas)]
pub struct Moeda {
    pub id: i32,
    pub nome: String,
    pub nome_plural: String,
    pub sigla: String,
}

#[derive(Debug, Clone, Insertable, Serialize, Deserialize)]
#[diesel(table_name = moedas)]
pub struct NovaMoeda {
    pub nome: String,
    pub nome_plural: String,
    pub sigla: String,
}
