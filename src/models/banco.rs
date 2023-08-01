use crate::db::schema::bancos;
use diesel::{Insertable, Queryable};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Queryable, Serialize, Deserialize)]
#[diesel(table_name = bancos)]
pub struct Banco {
    pub id: i32,
    pub codigo: i32,
    pub nome: String,
    pub deletado_as: Option<chrono::NaiveDateTime>,
}

#[derive(Debug, Clone, Insertable, Serialize, Deserialize)]
#[diesel(table_name = bancos)]
pub struct NovoBanco {
    pub codigo: i32,
    pub nome: String,
}
