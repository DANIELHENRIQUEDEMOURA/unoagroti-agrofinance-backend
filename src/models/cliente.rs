use crate::db::schema::clientes;
use diesel::{Insertable, Queryable};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Queryable, Serialize, Deserialize)]
#[diesel(table_name = clientes)]
pub struct Cliente {
    pub id: i32,
    pub pessoa_id: i32,
    pub inscricao_estadual: Option<String>,
    pub inscricao_municipal: Option<String>,
}

#[derive(Debug, Clone, Insertable, Serialize, Deserialize)]
#[diesel(table_name = clientes)]
pub struct NovoCliente {
    pub pessoa_id: i32,
    pub inscricao_estadual: Option<String>,
    pub inscricao_municipal: Option<String>,
}
