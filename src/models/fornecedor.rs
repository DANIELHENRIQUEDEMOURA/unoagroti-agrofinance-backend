use crate::db::schema::fornecedores;
use diesel::{Insertable, Queryable};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Queryable, Serialize, Deserialize)]
#[diesel(table_name = fornecedores)]
pub struct Fornecedor {
    pub id: i32,
    pub pessoa_id: i32,
    pub inscricao_estadual: Option<String>,
    pub inscricao_municipal: Option<String>,
}

#[derive(Debug, Clone, Insertable, Serialize, Deserialize)]
#[diesel(table_name = fornecedores)]
pub struct NovoFornecedor {
    pub pessoa_id: i32,
    pub inscricao_estadual: Option<String>,
    pub inscricao_municipal: Option<String>,
}

#[derive(Debug, Clone, Queryable, Serialize, Deserialize)]
#[diesel(table_name = fornecedores)]
pub struct FornecedorFE {
    pub id: i32,
    pub nome: String,
}
