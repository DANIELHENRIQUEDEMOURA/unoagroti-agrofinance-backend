use crate::db::schema::produto_valores;
use diesel::{Insertable, Queryable};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Queryable, Serialize, Deserialize)]
#[diesel(table_name = produto_valores)]
pub struct ProdutoValor {
    pub id: i32,
    pub usuario_id: i32,
    pub produto_id: i32,
    pub fonte_valor_id: i32,
    pub cliente_id: Option<i32>,
    pub fornecedor_id: Option<i32>,
    pub valor: bigdecimal::BigDecimal,
    pub data: chrono::NaiveDate,
}

#[derive(Debug, Clone, Insertable, Serialize, Deserialize)]
#[diesel(table_name = produto_valores)]
pub struct NovoProdutoValor {
    pub usuario_id: i32,
    pub produto_id: i32,
    pub fonte_valor_id: i32,
    pub cliente_id: Option<i32>,
    pub fornecedor_id: Option<i32>,
    pub valor: bigdecimal::BigDecimal,
    pub data: chrono::NaiveDate,
}
