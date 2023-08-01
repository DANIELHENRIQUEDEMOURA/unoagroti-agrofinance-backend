use crate::db::schema::operacao_variacoes;
use diesel::{Insertable, Queryable};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Queryable, Serialize, Deserialize)]
#[diesel(table_name = operacao_variacoes)]
pub struct OperacaoVariacao {
    pub entidade_id: i32,
    pub operacao_passiva_id: i32,
    pub operacao_ativa_id: i32,
}

#[derive(Debug, Clone, Insertable, Serialize, Deserialize)]
#[diesel(table_name = operacao_variacoes)]
pub struct NovaOperacaoVariacao {
    pub entidade_id: i32,
    pub operacao_passiva_id: i32,
    pub operacao_ativa_id: i32,
}
