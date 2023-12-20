use crate::db::schema::entidades;
use diesel::{Insertable, Queryable};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Queryable, Serialize, Deserialize)]
pub struct Entidade {
    pub id: i32,
    pub pessoa_id: i32,
}

#[derive(Debug, Clone, Insertable, Serialize, Deserialize)]
#[diesel(table_name = entidades)]
pub struct NovaEntidade {
    pub pessoa_id: i32,
}

#[derive(Debug, Clone, Queryable, Serialize, Deserialize)]
pub struct EntidadeFE {
    pub id: i32,
    pub pessoa_id: i32,
    pub nome: String,
}
