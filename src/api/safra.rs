use actix_session::Session;
use actix_web::{delete, get, post, put, web, web::Data, HttpResponse, Responder};
use serde::Deserialize;

use crate::actors::AppState;

use crate::actors::safra::Atualizar as SafraAtualizar;
use crate::actors::safra::AtualizarPesoColhido as SafraAtualizarPesoColhido;
use crate::actors::safra::Criar as SafraCriar;
use crate::actors::safra::Paginacao as SafrasPaginacao;
use crate::actors::safra::PaginacaoFiltros as SafrasPaginacaoFiltros;
use crate::actors::safra::Pegar as SafraPegar;
use crate::actors::safra_uso_produto::Atualizar as SafraUsoProdutoAtualizar;
use crate::actors::safra_uso_produto::ContagemPorPeriodoAgricola as SafraUsoProdutoContagemPorPeriodoAgricola;
use crate::actors::safra_uso_produto::Criar as SafraUsoProdutoCriar;
use crate::actors::safra_uso_produto::Deletar as SafraUsoProdutoDeletar;
use crate::actors::safra_uso_produto::Listar as SafraUsoProdutoListar;
use crate::actors::safra_uso_produto::Pegar as SafraUsoProdutoPegar;
use crate::actors::tipo::Listar as TipoListar;

#[derive(Deserialize)]
struct InfoNova {
    fazenda_id: i32,
    periodo_agricola_id: i32,
    produto_plantado_id: i32,
    sistema_manejo_id: i32,
    talhao: String,
    area_he: bigdecimal::BigDecimal,
    data_plantio: Option<chrono::NaiveDate>,
    data_colheita: Option<chrono::NaiveDate>,
}

#[derive(Deserialize)]
struct InfoAtualizar {
    id: i32,
    fazenda_id: i32,
    periodo_agricola_id: i32,
    produto_plantado_id: i32,
    sistema_manejo_id: i32,
    talhao: String,
    area_he: bigdecimal::BigDecimal,
    data_plantio: Option<chrono::NaiveDate>,
    data_colheita: Option<chrono::NaiveDate>,
}

#[derive(Deserialize)]
struct FiltroPaginacao {
    talhao: Option<String>,
    data_plantio: Option<chrono::NaiveDate>,
    data_colheita: Option<chrono::NaiveDate>,
    peso_colhido: Option<bigdecimal::BigDecimal>,
}

#[derive(Deserialize)]
struct InfoNovoUsoProduto {
    safra_id: i32,
    pratica_agricola_id: i32,
    estoque_id: i32,
    produto_id: i32,
    descricao: Option<String>,
    quantidade: bigdecimal::BigDecimal,
    data: chrono::NaiveDate,
}

#[derive(Deserialize)]
struct InfoAtualizarUsoProduto {
    id: i32,
    safra_id: i32,
    pratica_agricola_id: i32,
    estoque_id: i32,
    produto_id: i32,
    descricao: Option<String>,
    quantidade: bigdecimal::BigDecimal,
    data: chrono::NaiveDate,
}

#[derive(Deserialize)]
struct InfoListarUsoProduto {
    safra_id: i32,
    pratica_agricola_id: i32,
}

#[derive(Deserialize)]
struct InfoAtualizarPesoColhido {
    safra_id: i32,
    data_colheita: chrono::NaiveDate,
    peso_colhido: bigdecimal::BigDecimal,
}

// ResType: Safra
#[post("/safra")]
async fn criar(
    session: Session,
    info: web::Json<InfoNova>,
    state: Data<AppState>,
) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(SafraCriar {
            fazenda_id: info.fazenda_id,
            periodo_agricola_id: info.periodo_agricola_id,
            entidade_id: session.get::<i32>("entidade_id").unwrap().unwrap(),
            produto_plantado_id: info.produto_plantado_id,
            sistema_manejo_id: info.sistema_manejo_id,
            talhao: info.talhao.clone(),
            area_he: info.area_he.clone(),
            data_plantio: info.data_plantio,
            data_colheita: info.data_colheita,
        })
        .await
    {
        Ok(Ok(safra)) => HttpResponse::Ok().json(safra),
        Ok(Err(error)) => HttpResponse::BadRequest().json(format!("{}", error)),
        Err(_) => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: Safra
#[put("/safra")]
async fn atualizar(
    session: Session,
    info: web::Json<InfoAtualizar>,
    state: Data<AppState>,
) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(SafraAtualizar {
            id: info.id,
            fazenda_id: info.fazenda_id,
            periodo_agricola_id: info.periodo_agricola_id,
            entidade_id: session.get::<i32>("entidade_id").unwrap().unwrap(),
            produto_plantado_id: info.produto_plantado_id,
            sistema_manejo_id: info.sistema_manejo_id,
            talhao: info.talhao.clone(),
            area_he: info.area_he.clone(),
            data_plantio: info.data_plantio,
            data_colheita: info.data_colheita,
        })
        .await
    {
        Ok(Ok(safra)) => HttpResponse::Ok().json(safra),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: SafraFE
#[get("/safra/{id}")]
async fn pegar(id: web::Path<i32>, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db.send(SafraPegar { id: *id }).await {
        Ok(Ok(safra)) => HttpResponse::Ok().json(safra),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: PaginateData<Vec<Safra>>
#[get("/safras")]
async fn paginate(
    pagination: actix_web_pagination::Pagination,
    filtros: web::Query<FiltroPaginacao>,
    session: Session,
    state: Data<AppState>,
) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(SafrasPaginacao {
            entidade_id: session.get::<i32>("entidade_id").unwrap().unwrap(),
            filtros: SafrasPaginacaoFiltros {
                talhao: filtros.talhao.clone(),
                data_plantio: filtros.data_plantio,
                data_colheita: filtros.data_colheita,
                peso_colhido: filtros.peso_colhido.clone(),
            },
            pagination,
        })
        .await
    {
        Ok(Ok(safras)) => HttpResponse::Ok().json(safras),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: SafraUsoProduto
#[post("/safra/uso-produto")]
async fn registrar_uso_produto(
    info: web::Json<InfoNovoUsoProduto>,
    state: Data<AppState>,
) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(SafraUsoProdutoCriar {
            safra_id: info.safra_id,
            pratica_agricola_id: info.pratica_agricola_id,
            estoque_id: info.estoque_id,
            produto_id: info.produto_id,
            descricao: info.descricao.clone(),
            quantidade: info.quantidade.clone(),
            data: info.data,
        })
        .await
    {
        Ok(Ok(safra_uso_produto)) => HttpResponse::Ok().json(safra_uso_produto),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: SafraUsoProdutoFE
#[get("/safra/uso-produto/{uso_produto_id}")]
async fn pegar_uso_produto(
    uso_produto_id: web::Path<i32>,
    state: Data<AppState>,
) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(SafraUsoProdutoPegar {
            id: *uso_produto_id,
        })
        .await
    {
        Ok(Ok(safra_uso_produto)) => HttpResponse::Ok().json(safra_uso_produto),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: SafraUsoProduto
#[put("/safra/uso-produto")]
async fn atualizar_uso_produto(
    info: web::Json<InfoAtualizarUsoProduto>,
    state: Data<AppState>,
) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(SafraUsoProdutoAtualizar {
            id: info.id,
            safra_id: info.safra_id,
            pratica_agricola_id: info.pratica_agricola_id,
            estoque_id: info.estoque_id,
            produto_id: info.produto_id,
            descricao: info.descricao.clone(),
            quantidade: info.quantidade.clone(),
            data: info.data,
        })
        .await
    {
        Ok(Ok(safra_uso_produto)) => HttpResponse::Ok().json(safra_uso_produto),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: SafraUsoProduto
#[delete("/safra/uso-produto/{uso_produto_id}")]
async fn deletar_uso_produto(
    uso_produto_id: web::Path<i32>,
    state: Data<AppState>,
) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(SafraUsoProdutoDeletar {
            id: *uso_produto_id,
        })
        .await
    {
        Ok(Ok(safra_uso_produto)) => HttpResponse::Ok().json(safra_uso_produto),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: Vec<SafraUsoProdutoContagemPorPraticaAgricola>
#[get("/safra/{safra_id}/periodo-agricolas/contagem-usos-produtos")]
async fn listar_contagem_uso_produto_por_periodo_agricola(
    safra_id: web::Path<i32>,
    state: Data<AppState>,
) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(SafraUsoProdutoContagemPorPeriodoAgricola {
            safra_id: *safra_id,
        })
        .await
    {
        Ok(Ok(usos)) => HttpResponse::Ok().json(usos),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: Vec<TipoFE>
#[get("/safra/periodo-agricolas")]
async fn listar_periodo_agricolas(state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(TipoListar {
            tipo: "PERIODO_AGRICOLA".to_string(),
        })
        .await
    {
        Ok(Ok(tipos)) => HttpResponse::Ok().json(tipos),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: Vec<TipoFE>
#[get("/safra/sistemas-manejo")]
async fn listar_sistemas_manejo(state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(TipoListar {
            tipo: "SISTEMA_MANEJO".to_string(),
        })
        .await
    {
        Ok(Ok(tipos)) => HttpResponse::Ok().json(tipos),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: Vec<SafraUsoProduto>
#[get("/safra/{safra_id}/uso-produto/{pratica_agricola_id}")]
async fn listar_produtos_usados_atravez_da_pratica_agricola(
    info: web::Path<InfoListarUsoProduto>,
    state: Data<AppState>,
) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(SafraUsoProdutoListar {
            safra_id: info.safra_id,
            pratica_agricola_id: info.pratica_agricola_id,
        })
        .await
    {
        Ok(Ok(safra_uso_produtos)) => HttpResponse::Ok().json(safra_uso_produtos),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: SafraUsoProduto
#[post("/safra/resultado")]
async fn registrar_resultado(
    info: web::Json<InfoAtualizarPesoColhido>,
    state: Data<AppState>,
) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(SafraAtualizarPesoColhido {
            safra_id: info.safra_id,
            data_colheita: info.data_colheita.clone(),
            peso_colhido: info.peso_colhido.clone(),
        })
        .await
    {
        Ok(Ok(safra_resultado)) => HttpResponse::Ok().json(safra_resultado),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}
