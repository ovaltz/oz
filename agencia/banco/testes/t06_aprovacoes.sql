-- Aprovação em etapas: ordem respeitada, registro com autor, data, versão e IP, e nada muda depois.
begin;
select teste.semear();

do $$
declare
  t1 text; t2a text; t2b text;
  r record;
  v jsonb;
begin
  perform teste.como('atendimento_a');
  for r in select * from criar_rodada_aprovacao(teste.job('a1'), 'orcamento', 'v1',
    '[{"nome": "Gerente", "ordem": 1}, {"nome": "Diretora", "ordem": 2}, {"nome": "Jurídico", "ordem": 2}]',
    teste.orc('a1')) loop
    case r.aprovador_nome when 'Gerente' then t1 := r.token; when 'Diretora' then t2a := r.token; else t2b := r.token; end case;
  end loop;
  execute 'reset role';
  perform teste.ok(not exists (select 1 from aprovacao_etapas where token_hash = convert_to(t1, 'UTF8')),
    'banco guarda só o hash do link, nunca o link');
  perform teste.erro($q$update aprovacao_etapas set token_hash = hash_token('meu-link')$q$,
    'não mudam', 'link de um aprovador não pode ser trocado');

  perform teste.anonimo();
  perform set_config('request.headers',
    '{"cf-connecting-ip": "200.10.20.30", "x-forwarded-for": "1.1.1.1", "user-agent": "Navegador Teste"}', true);

  perform teste.erro(format('select decidir_aprovacao(%L, %L, %L)', t2a, 'aprovada', 'Diretora'),
    'etapa anterior', 'etapa 2 não aprova antes da etapa 1');
  perform teste.erro(format('select decidir_aprovacao(%L, %L, %L)', 'token-falso', 'aprovada', 'Hacker'),
    'inválido', 'link inventado não funciona');
  perform teste.erro(format('select decidir_aprovacao(%L, %L, %L)', t1, 'aprovada', ''),
    'seu nome', 'aprovação exige o nome de quem aprova');

  v := decidir_aprovacao(t1, 'aprovada', 'Gerente Silva');
  perform teste.ok(v ->> 'rodada' = 'aberta', 'etapa 1 aprovada; rodada continua aberta');
  perform teste.erro(format('select decidir_aprovacao(%L, %L, %L, %L)', t1, 'recusada', 'Gerente Silva', 'mudei de ideia'),
    'já respondeu', 'quem já decidiu não muda a decisão');
  perform teste.erro(format('select decidir_aprovacao(%L, %L, %L)', t2b, 'recusada', 'Jurídico'),
    'precisa mudar', 'recusa exige dizer o que mudar');

  v := decidir_aprovacao(t2a, 'aprovada', 'Diretora Souza');
  perform teste.ok(v ->> 'rodada' = 'aberta', 'etapa 2 em paralelo: falta o Jurídico');
  v := decidir_aprovacao(t2b, 'aprovada', 'Dr. Jurídico');
  perform teste.ok(v ->> 'rodada' = 'aprovada', 'todas as etapas aprovadas: rodada aprovada');

  execute 'reset role';
  perform teste.ok((select status from orcamentos where id = teste.orc('a1')) = 'aprovado'
                   and (select aprovado_em from orcamentos where id = teste.orc('a1')) is not null,
    'orçamento ficou aprovado, com data');
  perform teste.ok((select decidido_ip = '200.10.20.30'::inet and decidido_nome = 'Gerente Silva'
                           and decidido_user_agent = 'Navegador Teste' and decidido_em is not null
                    from aprovacao_etapas where aprovador_nome = 'Gerente'),
    'registro guarda nome, data, IP (do Cloudflare, não o forjável) e navegador');
  perform teste.ok((select versao_ref from aprovacao_rodadas where orcamento_id = teste.orc('a1')) = 'v1',
    'registro guarda a versão aprovada');
  perform teste.erro($q$update aprovacao_etapas set decidido_nome = 'Outro'$q$,
    'não pode ser alterad', 'nem o administrador altera aprovação registrada');
  perform teste.erro($q$delete from aprovacao_etapas$q$, 'não pode ser apagado', 'nem o administrador apaga aprovação');

  perform teste.como('dono_a');
  perform teste.erro($q$update aprovacao_etapas set status = 'recusada'$q$, 'permission denied', 'Dono não altera aprovação');
  perform teste.erro($q$select token_hash from aprovacao_etapas$q$, 'permission denied', 'equipe não lê o hash dos links');
  perform teste.erro($q$update orcamento_itens set valor_unitario = 1 where orcamento_id = teste.orc('a1')$q$,
    'não pode ser editado', 'orçamento aprovado não muda');
end $$;

-- Prévia: Criação pede aprovação do próprio job; não pede em job alheio.
select teste.como('criacao_a');
select teste.ok((select count(*) from criar_rodada_aprovacao(teste.job('a1'), 'previa', 'KV v3', '[{"nome": "Cliente"}]')) = 1,
  'Criação pede aprovação de prévia do próprio job');
select teste.erro($$select * from criar_rodada_aprovacao(teste.job('a2'), 'previa', 'x', '[{"nome": "Cliente"}]')$$,
  'Sem permissão', 'Criação não pede aprovação em job alheio');
select teste.erro($$select * from criar_rodada_aprovacao(teste.job('a1'), 'orcamento', 'v1', '[{"nome": "Cliente"}]', teste.orc('a1'))$$,
  'Sem permissão', 'Criação não envia orçamento');
rollback;

-- Recusa: orçamento fica recusado.
begin;
select teste.semear();
do $$
declare t text;
begin
  perform teste.como('atendimento_a');
  select token into t from criar_rodada_aprovacao(teste.job('a1'), 'orcamento', 'v1', '[{"nome": "Cliente"}]', teste.orc('a1'));
  perform teste.anonimo();
  perform decidir_aprovacao(t, 'recusada', 'Cliente', 'Valor acima do previsto');
  execute 'reset role';
  perform teste.ok((select status from orcamentos where id = teste.orc('a1')) = 'recusado', 'recusa deixa o orçamento recusado');
  perform teste.ok((select comentario from aprovacao_etapas limit 1) = 'Valor acima do previsto', 'motivo da recusa fica registrado');
end $$;
rollback;
