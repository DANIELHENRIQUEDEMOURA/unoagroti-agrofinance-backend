use crate::db::schema::operacoes;
use diesel::{Insertable, Queryable};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Queryable, Serialize, Deserialize)]
#[diesel(table_name = operacoes)]
pub struct Operacao {
    pub id: i32,
    pub operacao_origem_id: Option<i32>,
    pub entidade_id: i32,
    pub forma_gerar_numeracao_id: i32,
    pub nome: String,
    pub integrar_financeiro: bool,
    pub invisivel: bool,
    pub gerar_historico: bool,
    pub criado_as: chrono::NaiveDateTime,
    pub modificado_as: chrono::NaiveDateTime,
    pub deletado_as: Option<chrono::NaiveDateTime>,
}

#[derive(Debug, Clone, Insertable, Serialize, Deserialize)]
#[diesel(table_name = operacoes)]
pub struct NovaOperacao {
    pub operacao_origem_id: Option<i32>,
    pub entidade_id: i32,
    pub forma_gerar_numeracao_id: i32,
    pub nome: String,
    pub integrar_financeiro: Option<bool>,
    pub invisivel: Option<bool>,
    pub gerar_historico: Option<bool>,
}
