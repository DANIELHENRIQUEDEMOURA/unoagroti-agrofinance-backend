use crate::db::schema::estados;
use diesel::{Insertable, Queryable};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Queryable, Serialize, Deserialize)]
pub struct Estado {
    pub id: i32,
    pub nome: String,
    pub sigla: String,
}

#[derive(Debug, Clone, Insertable, Serialize, Deserialize)]
#[diesel(table_name = estados)]
pub struct NovoEstado {
    pub nome: String,
    pub sigla: String,
}
