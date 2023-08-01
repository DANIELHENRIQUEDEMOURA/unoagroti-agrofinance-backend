use crate::db::schema::estoques;
use diesel::{Insertable, Queryable};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Queryable, Serialize, Deserialize)]
#[diesel(table_name = estoques)]
pub struct Estoque {
    pub id: i32,
    pub entidade_id: i32,
    pub nome: String,
}

#[derive(Debug, Clone, Insertable, Serialize, Deserialize)]
#[diesel(table_name = estoques)]
pub struct NovoEstoque {
    pub entidade_id: i32,
    pub nome: String,
}
