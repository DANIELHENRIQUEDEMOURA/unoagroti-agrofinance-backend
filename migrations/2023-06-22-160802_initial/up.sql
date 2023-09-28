create or replace function trigger_set_criado_as()
returns trigger as $$
begin
  new.criado_as = now();
  return new;
end;
$$ language plpgsql;

create or replace function trigger_set_modificado_as()
returns trigger as $$
begin
  new.modificado_as = now();
  return new;
end;
$$ language plpgsql;


create table estados (
    id serial not null primary key,
    nome varchar(50) not null,
    sigla varchar(2) not null unique,
    codigo_ibge integer not null unique
);

create table municipios (
    id serial not null primary key,
    estado_id integer not null references estados(id),
    nome varchar(50) not null,
    codigo_ibge integer not null unique
);

create table tipos (
    id serial not null primary key,
    tipo varchar(50) not null,
    nome varchar(50) not null,
    descricao text,
    caminho_arquivo varchar(100),
    chave varchar(30),
    ordem integer,
    deletado_as timestamp without time zone
);
create unique index uk_tipos_tipo_chave on tipos (tipo, chave) where chave is not null;

insert into tipos (tipo, nome, descricao, chave, ordem) values
('FORMA_PAGAMENTO', 'Dinheiro', null, 'DINHEIRO', null),
('PRODUTO_TIPO', 'Adubo', null, null, null),
('PRODUTO_TIPO', 'Inseticida', null, null, null),
('PRODUTO_TIPO', 'Semente', null, 'SEMENTE', null),
('PERIODO_AGRICOLA', 'Plantio de Primavera', null, null, null),
('PERIODO_AGRICOLA', 'Plantio de Verão', null, null, null),
('PERIODO_AGRICOLA', 'Plantio de Outono/Inverno', null, null, null),
('SISTEMA_MANEJO', 'Convencional', null, null, null),
('SISTEMA_MANEJO', 'Biológico', null, null, null),
('SISTEMA_MANEJO', 'Bio agrícola', null, null, null),
('PRATICAS_AGRICOLAS', 'Dessecação (Herbicida Pré Emergente)', 'Água hidrata', null, 1),
('PRATICAS_AGRICOLAS', 'TS', 'Água hidrata', null, 2),
('PRATICAS_AGRICOLAS', 'Adubação de Base', 'Água hidrata', null, 3),
('PRATICAS_AGRICOLAS', 'Adubação de Cobertura', 'Água hidrata', null, 4),
('PRATICAS_AGRICOLAS', 'Dessecação (Herbicida Pós Emergente)', 'Água hidrata', null, 5),
('PRATICAS_AGRICOLAS', 'Inseticida', 'Água hidrata', null, 6),
('PRATICAS_AGRICOLAS', 'Fungicida', 'Água hidrata', null, 7),
('OPERACAO_FORMA_GERAR_NUMERACAO', 'Informado pelo usuário', null, 'USUARIO', null),
('OPERACAO_FORMA_GERAR_NUMERACAO', 'Sequencial', null, 'SEQUENCIAL', null),
('OPERACAO_FORMA_GERAR_NUMERACAO', 'Sequencial (por ano)', null, 'SEQUENCIAL_POR_ANO', null),
('UNIDADE_MEDIDA', 'Comprimento (M, KM)', null, 'COMPRIMENTO', null),
('UNIDADE_MEDIDA', 'Capacidade (L)', null, 'CAPACIDADE', null),
('UNIDADE_MEDIDA', 'Massa (G, KG)', null, 'MASSA', null);

create table pessoas (
    id serial not null primary key,
    nome varchar(100) not null,
    data_nascimento date,
    criado_as timestamp without time zone not null
);
create trigger set_criado_as before insert on pessoas for each row execute procedure trigger_set_criado_as();

insert into pessoas (nome) values
('Lucas Tafarel'),
('Gabriel Santin');

create table pessoa_fisicas (
    id serial not null primary key,
    pessoa_id integer not null references pessoas(id),
    sobrenome varchar(100) not null,
    cpf varchar(11) not null unique
);

create table pessoa_juridicas (
    id serial not null primary key,
    pessoa_id integer not null references pessoas(id),
    razao_social varchar(100) not null,
    cnpj varchar(14) not null unique
);

create table telefones (
    id serial not null primary key,
    pessoa_id integer not null references pessoas(id),
    numero_com_ddd varchar(11) not null,
    eh_principal boolean default false not null,
    modificado_as timestamp without time zone not null,
    unique (pessoa_id, numero_com_ddd)
);
create trigger set_modificado_as before update on telefones for each row execute procedure trigger_set_modificado_as();

create table emails (
    id serial not null primary key,
    pessoa_id integer not null references pessoas(id),
    email varchar not null,
    eh_principal boolean default false not null,
    unique (pessoa_id, email)
);

create table entidades (
    id serial not null primary key,
    pessoa_id integer not null references pessoas(id)
);
insert into entidades (pessoa_id) values (1);

create table usuarios (
    id serial not null primary key,
    pessoa_id integer not null references pessoas(id),
    login varchar(60) not null unique,
    senha varchar(128) not null,
    ultimo_acesso timestamp without time zone,
    ultima_mundaca_senha timestamp without time zone not null,
    criado_as timestamp without time zone not null,
    deletado_as timestamp without time zone
);
create trigger set_criado_as before insert on usuarios for each row execute procedure trigger_set_criado_as();

insert into usuarios (pessoa_id, login, senha, ultima_mundaca_senha) values
(1, 'lucas@tafarel.com.br', '$2b$12$KyKaNFWx4L7UAW95bqZPCuwSpaBxslgsfJMDjylQtJq0SaoDBRPb2', now()),
(2, 'gabriel@santin.com.br', '$2b$12$KyKaNFWx4L7UAW95bqZPCuwSpaBxslgsfJMDjylQtJq0SaoDBRPb2', now());

create table usuario_configuracoes (
    usuario_id integer not null references usuarios(id),
    chave varchar(30) not null,
    valor varchar(50) not null,
    primary key (usuario_id, chave)
);

create table usuario_entidades (
    usuario_id integer not null references usuarios(id),
    entidade_id integer not null references entidades(id),
    primary key (usuario_id, entidade_id)
);

-- Financeiro
create table moedas (
    id serial not null primary key,
    nome varchar(20) not null,
    nome_plural varchar(20) not null,
    sigla varchar(5) not null
);
insert into moedas (nome, nome_plural, sigla) values ('Real', 'Reais', 'R$');

create table centro_custos (
    id serial not null primary key,
    entidade_id integer not null references entidades(id),
    centro_custo_id integer references centro_custos(id),
    nome varchar(50) not null,
    descricao varchar(255)
);

create table historicos (
    id serial not null primary key,
    entidade_id integer not null,
    nome varchar(150) not null,
    nome_sucinto varchar(50) not null,
    bancario boolean default false not null,
    deletado_as timestamp without time zone
);

create table contas (
    id serial not null primary key,
    entidade_id integer not null references entidades(id),
    nome varchar(50) not null,
    deletado_as timestamp without time zone
);

create table bancos (
    id serial not null primary key,
    codigo integer not null unique,
    nome varchar(50) not null
);
insert into bancos (codigo, nome) values
(001, 'Banco do Brasil'),
(104, 'Caixa Econômica Federal'),
(237, 'Banco Bradesco'),
(341, 'Itaú Unibanco'),
(033, 'Banco Santander'),
(422, 'Banco Safra'),
(077, 'Banco Inter'),
(197, 'Banco Stone');

create table agencias (
    id serial not null primary key,
    banco_id integer not null references bancos(id),
    codigo integer not null,
    digito integer not null,
    unique(banco_id, codigo)
);

create table conta_bancarias (
    id serial not null primary key,
    entidade_id integer not null references entidades(id),
    conta_id integer not null references contas(id),
    agencia_id integer not null references agencias(id),
    numero integer not null,
    digito integer not null,
    deletado_as timestamp without time zone
);

create table duplicatas (
    id serial not null primary key,
    centro_custo_id integer not null references centro_custos(id),
    entidade_id integer not null references entidades(id),
    conta_id integer not null references contas(id),
    moeda_id integer not null references moedas(id),
    pessoa_id integer not null references pessoas(id),
    usuario_id integer not null references usuarios(id),
    numero_parcelas smallint not null,
    numero_parcelas_abertas smallint not null,
    valor_cobrado numeric(10, 2) not null,
    valor_pago numeric(10, 2) not null,
    valor_multa numeric(5, 2) not null,
    valor_juros numeric(5, 2) not null,
    valor_desconto numeric(8, 2) not null,
    valor_aberto numeric(10, 2) not null,
    status char(1) not null check (status in ('A', 'F', 'E')),
    sinal smallint not null,
    data_lancamento date not null,
    data_ultimo_pagamento date,
    criado_as timestamp without time zone not null
);
create trigger set_criado_as before insert on duplicatas for each row execute procedure trigger_set_criado_as();

create table duplicata_parcelas (
    id serial not null primary key,
    duplicata_id integer not null references duplicatas(id),
    data_vencimento date not null,
    numero_parcela smallint not null,
    valor_cobrado numeric(10, 2) not null,
    valor_pago numeric(10, 2) not null,
    valor_multa numeric(5, 2) not null,
    valor_juros numeric(5, 2) not null,
    valor_desconto numeric(8, 2) not null,
    valor_aberto numeric(10, 2) not null,
    status char(1) not null,
    criado_as timestamp without time zone not null
);
create trigger set_criado_as before insert on duplicata_parcelas for each row execute procedure trigger_set_criado_as();

create table duplicata_parcela_hists (
    id serial not null primary key,
    duplicata_parcela_id integer not null references duplicata_parcelas(id),
    usuario_id integer not null references usuarios(id),
    valor_cobrado numeric(10, 2) not null,
    valor_pago numeric(10, 2) not null,
    valor_multa numeric(5, 2) not null,
    valor_juros numeric(5, 2) not null,
    valor_desconto numeric(8, 2) not null,
    status char(1) not null,
    tipo_lancamento char(1) not null,
    sinal smallint not null,
    detalhes text,
    data_movimento date not null,
    criado_as timestamp without time zone not null
);
create trigger set_criado_as before insert on duplicata_parcela_hists for each row execute procedure trigger_set_criado_as();

-- Controle de Produtos / Estoque
create table produtos (
    id serial not null primary key,
    tipo_id integer not null references tipos(id),
    unidade_medida_id integer not null references tipos(id),
    nome varchar(100) not null,
    descricao varchar
);
insert into produtos (tipo_id, unidade_medida_id, nome) values
-- Adubo
(2, 23, 'Nitrato de amônio'),
(2, 23, 'Sulfato de amônio'),
(2, 23, 'Superfosfato simples'),
(2, 23, 'Superfosfato triplo'),
(2, 23, 'Ureia'),
(2, 23, 'Cloreto de potássio'),
(2, 23, 'Sulfato de potássio'),
(2, 23, 'Sulfato de magnésio'),
(2, 23, 'Fosfato diamônico'),
(2, 23, 'Calcário agrícola'),
(2, 23, 'Nitrogênio líquido'),
(2, 23, 'Fertilizante orgânico'),
(2, 23, 'Farinha de ossos'),
(2, 23, 'Torta de mamona'),
(2, 23, 'Estrume de gado'),
(2, 23, 'Composto orgânico'),
(2, 23, 'Vermicomposto'),
(2, 23, 'Fosfato natural'),
(2, 23, 'Sulfato de zinco'),
(2, 23, 'Sulfato de ferro'),
(2, 23, 'Sulfato de cobre'),
(2, 23, 'Sulfato de manganês'),
(2, 23, 'Ácido bórico'),
(2, 23, 'Ácido muriático'),
-- Inseticida
(3, 23, 'Deltametrina'),
(3, 23, 'Imidacloprido'),
(3, 23, 'Clorpirifós'),
(3, 23, 'Malatião'),
(3, 23, 'Cipermetrina'),
(3, 23, 'Fipronil'),
(3, 23, 'Permetrina'),
(3, 23, 'Bifentrina'),
(3, 23, 'Piriproxifeno'),
(3, 23, 'Acefato'),
(3, 23, 'Diclorvós'),
(3, 23, 'Propoxur'),
(3, 23, 'Acetamiprid'),
(3, 23, 'Etofenprox'),
(3, 23, 'Lambda-cialotrina'),
(3, 23, 'Abamectina'),
(3, 23, 'Piretrina'),
(3, 23, 'Metomil'),
(3, 23, 'Tiametoxam'),
(3, 23, 'Spinosad'),
(3, 23, 'Nitenpyram'),
(3, 23, 'Fenoxycarb'),
(3, 23, 'Pirazol'),
(3, 23, 'Neonicotinoides'),
(3, 23, 'Organofosforados'),
(3, 23, 'Piretróides'),
(3, 23, 'Carbamatos'),
-- Sementes
(4, 23, 'Milho'),
(4, 23, 'Trigo'),
(4, 23, 'Arroz'),
(4, 23, 'Soja'),
(4, 23, 'Algodão'),
(4, 23, 'Cana-de-açúcar'),
(4, 23, 'Feijão'),
(4, 23, 'Café'),
(4, 23, 'Sorgo'),
(4, 23, 'Aveia'),
(4, 23, 'Batata'),
(4, 23, 'Cevada'),
(4, 23, 'Girassol'),
(4, 23, 'Tomate'),
(4, 23, 'Maçã'),
(4, 23, 'Banana'),
(4, 23, 'Uva'),
(4, 23, 'Canola'),
(4, 23, 'Amendoim'),
(4, 23, 'Alface'),
(4, 23, 'Beterraba'),
(4, 23, 'Cenoura'),
(4, 23, 'Cebola'),
(4, 23, 'Melancia'),
(4, 23, 'Abóbora'),
(4, 23, 'Pimentão'),
(4, 23, 'Pepino'),
(4, 23, 'Melão'),
(4, 23, 'Espinafre'),
(4, 23, 'Pêssego'),
(4, 23, 'Pera'),
(4, 23, 'Morango'),
(4, 23, 'Abacaxi'),
(4, 23, 'Mamão'),
(4, 23, 'Aipo'),
(4, 23, 'Repolho'),
(4, 23, 'Brócolis'),
(4, 23, 'Couve-flor'),
(4, 23, 'Abóbora'),
(4, 23, 'Açaí'),
(4, 23, 'Kiwi'),
(4, 23, 'Manga'),
(4, 23, 'Laranja'),
(4, 23, 'Limão'),
(4, 23, 'Tangerina'),
(4, 23, 'Milho-doce'),
(4, 23, 'Feijão-verde'),
(4, 23, 'Ervilha'),
(4, 23, 'Feijão-de-lima'),
(4, 23, 'Feijão-mungo');

create table estoques (
    id serial not null primary key,
    entidade_id integer not null references entidades(id),
    nome varchar(100) not null
);

create table duplicata_detalhes (
    id serial not null primary key,
    duplicata_id integer not null references duplicatas(id),
    produto_id integer not null references produtos(id)
);

create table estoque_produtos (
    id serial not null primary key,
    duplicata_detalhe_id integer references duplicata_detalhes(id),
    estoque_id integer not null references estoques(id),
    produto_id integer not null references produtos(id),
    quantidade integer not null,
    data date not null,
    sinal smallint not null,
    criado_as timestamp without time zone not null
);
create trigger set_criado_as before insert on estoque_produtos for each row execute procedure trigger_set_criado_as();
comment on column estoque_produtos.quantidade is 'A quantidade é sempre nada na menor unidade de medida utilizada para mensurar o produto, (Ex: se a produto unidade de medida do produto é por massa, então a quantidade é em Gramas)';

-- Clientes e Fornecedores
create table clientes (
    id serial not null primary key,
    pessoa_id integer not null references pessoas(id),
    inscricao_estadual varchar(20),
    inscricao_municipal varchar(20)
);

create table fornecedores (
    id serial not null primary key,
    pessoa_id integer not null references pessoas(id),
    inscricao_estadual varchar(20),
    inscricao_municipal varchar(20)
);

create table fazendas (
    id serial not null primary key,
    responsavel_id integer not null references pessoas(id),
    nome varchar(100) not null
);

create table safras (
    id serial not null primary key,
    entidade_id integer not null references entidades(id),
    periodo_agricola_id integer not null references tipos(id),
    sistema_manejo_id integer not null references tipos(id),
    fazenda_id integer not null references fazendas(id),
    centro_custo_id integer not null references centro_custos(id),
    produto_plantado_id integer not null references produtos(id),
    talhao varchar(50) not null,
    area_ha numeric(8, 2) not null,
    data_plantio date,
    data_colheita date,
    peso_colhido integer
);

-- O uso é sempre dado por Hectar
create table safra_uso_produtos (
    id serial not null primary key,
    safra_id integer not null references safras(id),
    pratica_agricola_id integer not null references tipos(id),
    lancamento_baixa_estoque_id integer not null references estoque_produtos(id),
    descricao text
);

create table produto_valores (
    id serial not null primary key,
    usuario_id integer not null references usuarios(id),
    produto_id integer not null references produtos(id),
    cliente_id integer references clientes(id),
    fornecedor_id integer references fornecedores(id),
    valor numeric(10, 2) not null,
    data date not null
);
comment on column produto_valores.valor is 'O valor é sempre dado por KG';

-- Depreciacao
create table patrimonio_grupos (
    id serial not null primary key,
    entidade_id integer not null references entidades(id),
    nome varchar(100) not null
);

create table patrimonio_subgrupos (
    id serial not null primary key,
    patrimonio_grupo_id integer not null references patrimonio_grupos(id),
    d_conta_credito_id integer not null references contas(id),
    d_conta_debido_id integer not null references contas(id),
    d_historico_id integer not null references historicos(id),
    p_conta_credito_id integer references contas(id),
    p_conta_debido_id integer references contas(id),
    p_historico_id integer references historicos(id),
    nome varchar(100) not null,
    deletado_as timestamp without time zone
);

create table depreciacao_patrimonios (
    id serial not null primary key,
    patrimonio_subgrupo_id integer not null references patrimonio_subgrupos(id),
    data_inicio date not null,
    data_fim date,
    percentual integer not null
);

create table depreciacao_patrimonio_hists (
    id serial not null primary key,
    entidade_id integer not null references entidades(id),
    depreciacao_patrimonio_id integer not null references depreciacao_patrimonios(id),
    ano integer not null,
    mes integer not null,
    percentual integer not null,
    valor_depreciado numeric(8, 2) not null,
    data_movimento date,
    criado_as timestamp without time zone not null
);
create trigger set_criado_as before insert on depreciacao_patrimonio_hists for each row execute procedure trigger_set_criado_as();

create table patrimonio_itens (
    id serial not null primary key,
    entidade_id integer not null references entidades(id),
    patrimonio_subgrupo_id integer not null references patrimonio_subgrupos(id),
    nome varchar(150) not null,
    valor_atual numeric(10, 2) not null,
    data_fim date,
    deprecia boolean default false not null
);

create table depreciacao_itens (
    id serial not null primary key,
    depreciacao_patrimonio_hist_id integer not null references depreciacao_patrimonio_hists(id),
    patrimonio_item_id integer not null references patrimonio_itens(id),
    valor_anterior numeric(10, 2) not null,
    valor_novo numeric(10, 2) not null
);