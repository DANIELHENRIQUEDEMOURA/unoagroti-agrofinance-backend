use crate::db::schema::safras;

use diesel::sql_types::Integer;
use diesel::sql_types::Nullable;
use diesel::sql_types::Numeric;
use diesel::sql_types::Text;
use diesel::QueryableByName;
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
    pub area_he: bigdecimal::BigDecimal,
    pub data_plantio: Option<chrono::NaiveDate>,
    pub data_colheita: Option<chrono::NaiveDate>,
    pub peso_colhido: Option<bigdecimal::BigDecimal>,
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
    pub area_he: bigdecimal::BigDecimal,
    pub data_plantio: Option<chrono::NaiveDate>,
    pub data_colheita: Option<chrono::NaiveDate>,
}

#[derive(Debug, Clone, Queryable, QueryableByName, Serialize, Deserialize)]
pub struct SafraFE {
    #[diesel(sql_type = Integer)]
    pub id: i32,

    #[diesel(sql_type = Integer)]
    pub periodo_agricola_id: i32,

    #[diesel(sql_type = Text)]
    pub periodo_agricola: String,

    #[diesel(sql_type = Integer)]
    pub sistema_manejo_id: i32,

    #[diesel(sql_type = Text)]
    pub sistema_manejo: String,

    #[diesel(sql_type = Integer)]
    pub fazenda_id: i32,

    #[diesel(sql_type = Text)]
    pub fazenda: String,

    #[diesel(sql_type = Integer)]
    pub produto_plantado_id: i32,

    #[diesel(sql_type = Text)]
    pub produto_plantado: String,

    #[diesel(sql_type = Text)]
    pub talhao: String,

    #[diesel(sql_type = Numeric)]
    pub area_he: bigdecimal::BigDecimal,

    #[diesel(sql_type = Nullable<chrono::NaiveDate>)]
    pub data_plantio: Option<chrono::NaiveDate>,

    #[diesel(sql_type = Nullable<chrono::NaiveDate>)]
    pub data_colheita: Option<chrono::NaiveDate>,

    #[diesel(sql_type = Nullable<Integer>)]
    pub peso_colhido: Option<bigdecimal::BigDecimal>,
}
