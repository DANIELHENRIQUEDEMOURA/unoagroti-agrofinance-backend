use crate::db::schema::produto_forma_aplicacoes;
use diesel::{Insertable, Queryable};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Queryable, Serialize, Deserialize)]
#[diesel(table_name = produto_forma_aplicacoes)]
pub struct ProdutoFormaAplicacao {
    pub id: i32,
    pub produto_id: i32,
    pub quantidade: i32,
    pub unidade_medida: String,
    pub quantidade_por: i32,
    pub unidade_medida_por: String,
}

#[derive(Debug, Clone, Insertable, Serialize, Deserialize)]
#[diesel(table_name = produto_forma_aplicacoes)]
pub struct NovoProdutoFormaAplicacao {
    pub produto_id: i32,
    pub quantidade: i32,
    pub unidade_medida: String,
    pub quantidade_por: i32,
    pub unidade_medida_por: String,
}
