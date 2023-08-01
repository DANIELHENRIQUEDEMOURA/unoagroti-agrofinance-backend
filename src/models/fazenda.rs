use crate::db::schema::fazendas;
use diesel::{Insertable, Queryable};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Queryable, Serialize, Deserialize)]
#[diesel(table_name = fazendas)]
pub struct Fazenda {
    pub id: i32,
    pub responsavel_id: i32,
    pub nome: String,
}

#[derive(Debug, Clone, Insertable, Serialize, Deserialize)]
#[diesel(table_name = fazendas)]
pub struct NovaFazenda {
    pub responsavel_id: i32,
    pub nome: String,
}
