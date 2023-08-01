use crate::db::schema::estoque_produtos;
use diesel::{Insertable, Queryable};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Queryable, Serialize, Deserialize)]
#[diesel(table_name = estoque_produtos)]
pub struct EstoqueProduto {
    pub id: i32,
    pub entidade_id: i32,
    pub duplicata_detalhe_id: i32,
    pub estoque_id: i32,
    pub produto_id: i32,
    pub quantidade: i32,
    pub data: chrono::NaiveDate,
    pub sinal: i16,
}

#[derive(Debug, Clone, Insertable, Serialize, Deserialize)]
#[diesel(table_name = estoque_produtos)]
pub struct NovoEstoqueProduto {
    pub entidade_id: i32,
    pub duplicata_detalhe_id: i32,
    pub estoque_id: i32,
    pub produto_id: i32,
    pub quantidade: i32,
    pub data: chrono::NaiveDate,
    pub sinal: i16,
}
