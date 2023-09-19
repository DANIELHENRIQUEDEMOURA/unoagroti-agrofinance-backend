use crate::db::schema::safras;
use diesel::{Insertable, Queryable};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Queryable, Serialize, Deserialize)]
#[diesel(table_name = safras)]
pub struct Safra {
    pub id: i32,
    pub entidade_id: i32,
    pub periodo_agricola_id: i32,
    pub sistema_manejo_id: i32,
    pub fazenda_id: i32,
    pub centro_custo_id: i32,
    pub produto_plantado_id: i32,
    pub talhao: String,
    pub area_ha: bigdecimal::BigDecimal,
    pub data_plantio: Option<chrono::NaiveDate>,
    pub data_colheita: Option<chrono::NaiveDate>,
    pub peso_colhido: Option<i32>,
}

#[derive(Debug, Clone, Insertable, Serialize, Deserialize)]
#[diesel(table_name = safras)]
pub struct NovaSafra {
    pub entidade_id: i32,
    pub periodo_agricola_id: i32,
    pub sistema_manejo_id: i32,
    pub fazenda_id: i32,
    pub centro_custo_id: i32,
    pub produto_plantado_id: i32,
    pub talhao: String,
    pub area_ha: bigdecimal::BigDecimal,
    pub data_plantio: Option<chrono::NaiveDate>,
    pub data_colheita: Option<chrono::NaiveDate>,
}
