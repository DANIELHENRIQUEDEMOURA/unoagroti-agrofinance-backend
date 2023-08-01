use crate::db::schema::agencias;
use diesel::{Insertable, Queryable};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Queryable, Serialize, Deserialize)]
#[diesel(table_name = agencias)]
pub struct Agencia {
    pub id: i32,
    pub banco_id: i32,
    pub codigo: i32,
    pub digito: i32,
}

#[derive(Debug, Clone, Insertable, Serialize, Deserialize)]
#[diesel(table_name = agencias)]
pub struct NovaAgencia {
    pub banco_id: i32,
    pub codigo: i32,
    pub digito: i32,
}
