use crate::db::schema::produtos;
use diesel::{Insertable, Queryable};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Queryable, Serialize, Deserialize)]
#[diesel(table_name = produtos)]
pub struct Produto {
    pub id: i32,
    pub tipo_id: i32,
    pub nome: String,
    pub descricao: Option<String>,
    pub quantidade: i32,
    pub unidade_medida: String,
}

#[derive(Debug, Clone, Insertable, Serialize, Deserialize)]
#[diesel(table_name = produtos)]
pub struct NovoProduto {
    pub tipo_id: i32,
    pub nome: String,
    pub descricao: Option<String>,
    pub quantidade: i32,
    pub unidade_medida: String,
}
