-- Problema 6: o cliente sem conta só vê, pelo link, o job daquele link, e nada interno.
begin;
select teste.semear();

do $$
declare
  ta text; tb text; tap text;
  v jsonb;
  l uuid;
begin
  perform teste.como('atendimento_a');
  perform alterar_data_job(teste.job('a1'), 'entrega_prevista', '2026-12-01', 'Atraso interno da equipe', 'agencia', 'ajustes');
  ta := criar_link_job(teste.job('a1'));
  perform teste.erro(format('select criar_link_job(%L)', teste.job('b1')), 'Sem permissão', 'não cria link de job de outra agência');
  select token into tap from criar_rodada_aprovacao(teste.job('a1'), 'orcamento', 'v1', '[{"nome": "Cliente"}]', teste.orc('a1'));

  perform teste.como('dono_b');
  tb := criar_link_job(teste.job('b1'));

  perform teste.como('criacao_a');
  perform teste.erro(format('select criar_link_job(%L)', teste.job('a1')), 'Sem permissão', 'Criação não cria link para o cliente');

  perform teste.anonimo();
  perform teste.erro('select * from jobs', 'permission denied', 'visitante não lê a tabela de jobs');
  perform teste.erro('select * from orcamentos', 'permission denied', 'visitante não lê orçamentos');
  perform teste.erro('select * from aprovacao_etapas', 'permission denied', 'visitante não lê aprovações');
  perform teste.erro('select * from job_historico', 'permission denied', 'visitante não lê o histórico');
  perform teste.erro(format('select criar_link_job(%L)', teste.job('a1')), 'permission denied', 'visitante não cria links');

  v := ver_job_publico(ta);
  perform teste.ok(v -> 'job' ->> 'codigo' = '0001-0001' and v -> 'agencia' ->> 'nome' = 'Agência A',
    'link mostra o job certo, com a marca da agência');
  perform teste.ok(v::text not like '%Campanha B1%' and v::text not like '%Campanha A2%',
    'link do job A1 não mostra nenhum outro job');
  perform teste.ok(v::text not like '%Atraso interno%'
                   and v::text not like '%culpa%' and v::text not like '%motivo%',
    'cliente não vê motivo nem culpa das mudanças de data');
  perform teste.ok(v -> 'linha_do_tempo' @> '[{"campo": "entrega_prevista", "valor": "2026-12-01", "etiqueta": "ajustes"}]',
    'cliente vê que a entrega mudou, com a etiqueta (ajustes)');
  perform teste.ok((ver_job_publico(tb) -> 'job' ->> 'campanha') = 'Campanha B1', 'cada link abre só o seu job');

  v := ver_aprovacao(tap);
  perform teste.ok((v -> 'orcamento' ->> 'total')::numeric = 2000, 'página de aprovação mostra o orçamento');
  perform teste.ok(v::text not like '%600%' and v::text not like '%custo%', 'página de aprovação não mostra custo nem margem');
  perform teste.erro(format('select ver_job_publico(%L)', tap), 'inválido', 'token de aprovação não abre o acompanhamento');
  perform teste.erro(format('select ver_aprovacao(%L)', ta), 'inválido', 'token de acompanhamento não abre a aprovação');

  execute 'reset role';
  select id into l from links_job where job_id = teste.job('a1');
  perform teste.como('atendimento_a');
  perform revogar_link_job(l);
  perform teste.anonimo();
  perform teste.erro(format('select ver_job_publico(%L)', ta), 'inválido', 'link revogado para de funcionar');

  execute 'reset role';
  update links_job set expira_em = now() - interval '1 minute' where job_id = teste.job('b1');
  perform teste.anonimo();
  perform teste.erro(format('select ver_job_publico(%L)', tb), 'inválido', 'link vencido para de funcionar');
end $$;
rollback;
