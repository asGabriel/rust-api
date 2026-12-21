# Histórico de mudanças — finance_manager

> Registro cronológico de decisões de regra de negócio, com data e motivo.
> Não é recarregado automaticamente com o `SKILL.md` — só ler quando for
> preciso entender o motivo/contexto histórico de uma regra específica.

- 2026-09-08 — criado o skill `gb-finance-business-rules` e o agent
  `gb-finance-domain-guardian`, espelhando o par já existente do
  matchmaking. O skill nasce com todas as seções "a definir": a
  implementação atual de `finance_manager` deixou de atender às
  necessidades do dono, então as regras serão redefinidas do zero por
  entrevista, e não documentadas a partir do código existente.
- 2026-09-08 — **Dívida: removido `discount_amount`** do modelo (não há
  mais desconto); invariante vira `remaining_amount = total_amount -
  paid_amount`, nenhum valor negativo, `paid_amount` nunca passa de
  `total_amount`.
- 2026-09-08 — **Parcelamento remodelado na tabela `debt` via `parent_id`.**
  Sai a tabela `debt_installment`; um plano vira uma dívida-pai +
  N dívidas-filhas (`parent_id`), cada filha uma dívida completa. Só as
  filhas são pagáveis (pai deriva paid/remaining/status da soma das
  filhas); filhas são congeladas na criação (sem edição individual);
  resto do arredondamento na última filha; parcelar só na criação. Motivo:
  reaproveitar toda a máquina de pagamento/status/soft-delete/filtros da
  dívida em vez de manter um agregado paralelo, e eliminar o
  special-casing installment↔payment (`payment_id` na parcela, os dois
  branches de `process_debt_payment`, boa parte do `pubsub.rs`). Removido
  o status `DebtStatus::Installment` — "ser parcelamento" é ter filhas.
  Removido o endpoint `/debt/installment/list` (vira `list_debts` com
  filtro `parent_id`).
- 2026-09-15 — **`DebtCategory`: removido `Personal`, adicionados
  `Subscriptions`, `Obligations` e `Purchases`.** Motivo: `Personal` era
  genérico demais; vira três categorias mais específicas — assinaturas
  recorrentes, impostos/dívidas formais e compras em geral (esta última
  cobre o que antes caía em `Personal`).
- 2026-09-21 — **Filtro `leavesOnly` e `installment_count` copiado nas
  filhas.** Motivo: a tela da competência (mês) precisa listar o que é
  pagável no período; o pai tem `due_date = NULL` e não aparece num filtro
  por data, e mostrar só o pai ficaria estranho. `leavesOnly` devolve
  comuns + parcelas em lista plana; copiar `installment_count` nas filhas
  permite exibir "k/N" sem buscar o pai.
- 2026-09-21 — **`leavesOnly` revertido e trocado por `includeChildren`.**
  `leavesOnly` era direcionado demais à tela da competência. O flag
  `includeChildren` é mais neutro: só remove a restrição de nível-topo,
  devolvendo pais e parcelas numa lista plana. Mantida a cópia de
  `installment_count` nas filhas.
- 2026-09-23 — **Removido instrumento financeiro do escopo.** O módulo
  novo `finance` não tem (nem reserva campo para) instrumento financeiro
  por ora — `Payment` e `Debt` não referenciam conta/instrumento. A seção
  "Instrumento financeiro" sai do skill e das áreas validadas pelo
  guardian; volta só se o conceito for reintroduzido por decisão explícita.
- 2026-09-23 — **Pagamento definido.** Parcial permitido, excedente
  rejeitado (`0 < amount <= remaining`); pai persiste
  paid/remaining/status em sync com as filhas (em vez de derivar na
  leitura, para o filtro por status seguir em SQL); `reconcile` removido;
  `paidAmount` na criação gera `Payment` automático para a soma dos
  pagamentos sempre bater com `paid_amount`; estorno = soft-delete do
  pagamento com reversão da dívida e do pai.
- 2026-09-23 — **Valores monetários limitados a 2 casas decimais.**
  `totalAmount`, `paidAmount` e `amount` do pagamento com mais de 2 casas
  são rejeitados com 400 em vez de arredondados: o Postgres arredonda
  `paid_amount` e `remaining_amount` separadamente (`DECIMAL(10,2)`), o
  que quebrava o invariante por um centavo e deixava a dívida impossível
  de quitar pelo saldo exibido (CHECK `paid <= total` → 500).
- 2026-09-24 — **Edição do pai propaga para as parcelas.** `PATCH` numa
  dívida-pai agora copia `description`, `category`, `expense_type` e
  `list_id` para as filhas não-deletadas na mesma transação (antes só
  `list_id` propagava): renomear/recategorizar um parcelado deixava as
  parcelas — que são o que aparece mês a mês — com os valores antigos.
  `dueDate` numa dívida-pai passa a ser rejeitado com 400 (antes era
  gravado, quebrando `pai.due_date = NULL`). `expense_type` fica
  documentado como rótulo de filtro apenas, até a recorrência voltar.
- 2026-09-27 — **Receita (`Income`) definida no módulo novo.** Só receita
  realizada (sem prevista/"a receber" por ora), com `received_date` (dia
  real; competência derivada dele) em vez do `reference` ambíguo do legado.
  Removido o vínculo obrigatório com instrumento financeiro (o módulo novo
  não tem instrumentos). Adicionada `IncomeCategory` com default `Unknown`
  (padrão do `DebtCategory`), CRUD completo com soft-delete e validação de
  valor (> 0, 2 casas). Motivo: o legado só permitia criar/listar, não
  validava valor e amarrava a receita a uma conta. Sem migração dos dados
  legados. Recorrência de receita fica para a Recorrência compartilhada.
- 2026-09-29 — **Dívida comum: `total_amount` editável via `PATCH`.**
  Resolvido o "a definir" (a hipótese anterior era proibir após
  pagamento). Permitido só em dívida comum, com ou sem pagamento, desde que
  `novo total >= paid_amount`; `remaining_amount`/`status` recalculados
  (pode quitar ou reabrir). Pai e filhas de parcelamento seguem imutáveis
  (invariante da soma; reestruturar = cancelar e recriar). Motivo: o dono
  precisa poder atualizar o valor ao editar uma dívida.
- 2026-11-23 — **Parcelamento: mínimo de parcelas cai de 2 para 1.**
  `installment_count = 1` gera pai + uma filha com o valor cheio. Motivo:
  compras à vista precisam ser registradas como parcelamento (1x). Mantida
  a regra de não aceitar `paidAmount` em parcelamento, inclusive no 1x —
  a filha é paga depois (decisão do dono, evita mexer no `insert_many`).
- 2026-12-21 — **Saldo conferido (`BalanceCheck`) substitui o "Movimento
  do mês".** O dono informa quanto tem somando as contas e o app mostra o
  saldo esperado hoje e o diagnóstico (saídas/receitas sem registro).
  Decisões: número consolidado (sem conta bancária), saldo zera todo mês
  (sobra vira receita residual), saldo vale como fechamento do dia,
  histórico só com inserção (sem upsert, `latest` + `previous`), tolerância
  de R$ 1. Motivo: o movimento do mês não somava o saldo inicial e não
  ajudava a achar lançamentos esquecidos.
