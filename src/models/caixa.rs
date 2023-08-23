use crate::db::schema::caixas;
use diesel::{Insertable, Queryable};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Queryable, Serialize, Deserialize)]
#[diesel(table_name = caixas)]
pub struct Caixa {
    pub id: i32,
    pub conta_id: i32,
    pub entidade_id: i32,
    pub nome: String,
    pub data: chrono::NaiveDate,
    pub criado_as: chrono::NaiveDateTime,
}

#[derive(Debug, Clone, Insertable, Serialize, Deserialize)]
#[diesel(table_name = caixas)]
pub struct NovoCaixa {
    pub conta_id: i32,
    pub entidade_id: i32,
    pub nome: String,
    pub data: chrono::NaiveDate,
}
