use crate::db::schema::centro_custos;
use diesel::{Insertable, Queryable};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Queryable, Serialize, Deserialize)]
#[diesel(table_name = centro_custos)]
pub struct CentroCusto {
    pub id: i32,
    pub entidade_id: i32,
    pub centro_custo_id: Option<i32>,
    pub nome: String,
    pub descricao: Option<String>,
}

#[derive(Debug, Clone, Insertable, Serialize, Deserialize)]
#[diesel(table_name = centro_custos)]
pub struct NovoCentroCusto {
    pub entidade_id: i32,
    pub centro_custo_id: Option<i32>,
    pub nome: String,
    pub descricao: Option<String>,
}
