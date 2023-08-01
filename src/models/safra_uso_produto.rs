use crate::db::schema::safra_uso_produtos;
use diesel::{Insertable, Queryable};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Queryable, Serialize, Deserialize)]
#[diesel(table_name = safra_uso_produtos)]
pub struct SafraUsoProduto {
    pub id: i32,
    pub safra_id: i32,
    pub produto_forma_aplicacao_id: i32,
    pub lancamento_baixa_estoque_id: i32,
    pub descricao: Option<String>,
    pub quantidade: i32,
    pub data: chrono::NaiveDate,
    pub criado_as: chrono::NaiveDateTime,
}

#[derive(Debug, Clone, Insertable, Serialize, Deserialize)]
#[diesel(table_name = safra_uso_produtos)]
pub struct NovoSafraUsoProduto {
    pub safra_id: i32,
    pub produto_forma_aplicacao_id: i32,
    pub lancamento_baixa_estoque_id: i32,
    pub descricao: Option<String>,
    pub quantidade: i32,
    pub data: chrono::NaiveDate,
}
