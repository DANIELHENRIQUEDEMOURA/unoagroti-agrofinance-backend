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
    -- FORMA_PAGAMENTO | PRODUTO_TIPO | PRODUTO_FONTE_VALOR | OPERACAO_FORMA_GERAR_NUMERACAO | UNIDADE_MEDIDA
    tipo varchar(50) not null,
    nome varchar(50) not null,
    descricao text,
    chave varchar(30),
    deletado_as timestamp without time zone
);
create unique index uk_tipos_tipo_chave on tipos (tipo, chave) where chave is not null;

insert into tipos (tipo, nome, descricao, chave) values
('FORMA_PAGAMENTO', 'Dinheiro', null, 'DINHEIRO'),
('PRODUTO_TIPO', 'Adubo', null, null),
('PRODUTO_TIPO', 'Semente', null, 'SEMENTE'),
('PERIODO_AGRICOLA', 'Plantio de Primavera', null, null),
('PERIODO_AGRICOLA', 'Plantio de Verão', null, null),
('PERIODO_AGRICOLA', 'Plantio de Outono/Inverno', null, null),
('SISTEMA_MANEJO', 'Monocultura', null, null),
('SISTEMA_MANEJO', 'Rotação de Culturas', null, null),
('SISTEMA_MANEJO', 'Plantio Direto', null, null),
('SISTEMA_MANEJO', 'Plantio em Faixas (Strip Cropping)', null, null),
('SISTEMA_MANEJO', 'Agricultura de Conservação', null, null),
('SISTEMA_MANEJO', 'Manejo Integrado de Pragas (MIP)', null, null),
('SISTEMA_MANEJO', 'Agrofloresta', null, null),
('SISTEMA_MANEJO', 'Pastoreio Rotativo', null, null),
('SISTEMA_MANEJO', 'Agricultura Orgânica', null, null),
('SISTEMA_MANEJO', 'Agricultura de Precisão', null, null),
('PRATICAS_AGRICOLAS', 'Dessecação (Herbicida Pré Emergente)', 'Água hidrata', null),
('PRATICAS_AGRICOLAS', 'TS', 'Água hidrata', null),
('PRATICAS_AGRICOLAS', 'Adubação de Base', 'Água hidrata', null),
('PRATICAS_AGRICOLAS', 'Adubação de Cobertura', 'Água hidrata', null),
('PRATICAS_AGRICOLAS', 'Dessecação (Herbicida Pós Emergente)', 'Água hidrata', null),
('PRATICAS_AGRICOLAS', 'Inseticida', 'Água hidrata', null),
('PRATICAS_AGRICOLAS', 'Fungicida', 'Água hidrata', null),
('OPERACAO_FORMA_GERAR_NUMERACAO', 'Informado pelo usuário', null, 'USUARIO'),
('OPERACAO_FORMA_GERAR_NUMERACAO', 'Sequencial', null, 'SEQUENCIAL'),
('OPERACAO_FORMA_GERAR_NUMERACAO', 'Sequencial (por ano)', null, 'SEQUENCIAL_POR_ANO'),
('UNIDADE_MEDIDA', 'Comprimento (M, KM)', null, 'COMPRIMENTO'),
('UNIDADE_MEDIDA', 'Capacidade (L)', null, 'CAPACIDADE'),
('UNIDADE_MEDIDA', 'Massa (G, KG)', null, 'MASSA');

create table pessoas (
    id serial not null primary key,
    nome varchar(100) not null,
    data_nascimento date,
    criado_as timestamp without time zone not null
);
create trigger set_criado_as before insert on pessoas for each row execute procedure trigger_set_criado_as();

insert into pessoas (nome) values
('Lucas Tafarel');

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
(1, 'lucas@tafarel.com.br', '$2b$12$KyKaNFWx4L7UAW95bqZPCuwSpaBxslgsfJMDjylQtJq0SaoDBRPb2', now());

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

create table operacoes (
    id serial not null primary key,
    operacao_origem_id integer references operacoes(id),
    entidade_id integer not null references entidades(id),
    forma_gerar_numeracao_id integer not null references tipos(id),
    nome varchar(100) not null,
    integrar_financeiro boolean default true not null,
    invisivel boolean default false not null,
    gerar_historico boolean default true not null,
    criado_as timestamp without time zone not null,
    modificado_as timestamp without time zone not null,
    deletado_as timestamp without time zone
);
create trigger set_criado_as before insert on operacoes for each row execute procedure trigger_set_criado_as();
create trigger set_modificado_as before update on operacoes for each row execute procedure trigger_set_modificado_as();

create table operacao_variacoes(
    entidade_id integer not null references entidades(id),
    operacao_passiva_id integer not null references operacoes(id),
    operacao_ativa_id integer not null references operacoes(id),
    primary key (
        entidade_id,
        operacao_passiva_id,
        operacao_ativa_id
    )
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

create table caixas (
    id serial not null primary key,
    conta_id integer not null references contas(id),
    entidade_id integer not null references entidades(id),
    nome varchar(70) not null,
    data date not null,
    criado_as timestamp without time zone not null,
    unique(conta_id, entidade_id, data)
);
create trigger set_criado_as before insert on caixas for each row execute procedure trigger_set_criado_as();

create table duplicatas (
    id serial not null primary key,
    centro_custo_id integer not null references centro_custos(id),
    entidade_id integer not null references entidades(id),
    conta_id integer not null references contas(id),
    moeda_id integer not null references moedas(id),
    operacao_id integer not null references operacoes(id),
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
    data_ultimo_pagamento date,
    criado_as timestamp without time zone not null
);
create trigger set_criado_as before insert on duplicatas for each row execute procedure trigger_set_criado_as();

create table duplicata_detalhes (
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
create trigger set_criado_as before insert on duplicata_detalhes for each row execute procedure trigger_set_criado_as();

create table duplicata_detalhe_hists (
    id serial not null primary key,
    duplicata_detalhe_id integer not null references duplicata_detalhes(id),
    caixa_id integer not null references caixas(id),
    usuario_id integer not null references usuarios(id),
    valor_pago numeric(10, 2) not null,
    valor_multa numeric(5, 2) not null,
    valor_juros numeric(5, 2) not null,
    valor_desconto numeric(8, 2) not null,
    sinal smallint not null,
    detalhes text,
    data_movimento date not null,
    criado_as timestamp without time zone not null
);
create trigger set_criado_as before insert on duplicata_detalhe_hists for each row execute procedure trigger_set_criado_as();

create table lancamento_financeiros (
    id serial not null primary key,
    entidade_id integer not null references entidades(id),
    forma_pagamento_id integer not null references tipos(id),
    conta_id integer not null references contas(id),
    historico_id integer not null references historicos(id),
    centro_custo_id integer not null references centro_custos(id),
    duplicata_detalhe_id integer not null references duplicata_detalhes(id),
    valor numeric(10, 2) not null,
    sinal smallint not null,
    criado_as timestamp without time zone not null
);
create trigger set_criado_as before insert on lancamento_financeiros for each row execute procedure trigger_set_criado_as();

-- Controle de Produtos / Estoque
create table produtos (
    id serial not null primary key,
    tipo_id integer not null references tipos(id),
    unidade_medida_id integer not null references tipos(id),
    nome varchar(100) not null,
    descricao varchar
);

create table estoques (
    id serial not null primary key,
    entidade_id integer not null references entidades(id),
    nome varchar(100) not null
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
    fonte_valor_id integer not null references tipos(id),
    cliente_id integer references clientes(id),
    fornecedor_id integer references fornecedores(id),
    valor numeric(10, 2) not null,
    data date not null
);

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
    d_operacao_id integer not null references operacoes(id),
    p_conta_credito_id integer references contas(id),
    p_conta_debido_id integer references contas(id),
    p_historico_id integer references historicos(id),
    p_operacao_id integer references operacoes(id),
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