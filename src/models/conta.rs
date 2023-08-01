use crate::db::schema::contas;
use diesel::{Insertable, Queryable};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Queryable, Serialize, Deserialize)]
#[diesel(table_name = contas)]
pub struct Conta {
    pub id: i32,
    pub entidade_id: i32,
    pub nome: String,
    pub deletado_as: Option<chrono::NaiveDateTime>,
}

#[derive(Debug, Clone, Insertable, Serialize, Deserialize)]
#[diesel(table_name = contas)]
pub struct NovaConta {
    pub entidade_id: i32,
    pub nome: String,
}
