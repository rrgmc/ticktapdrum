# O pop-up de padrões. Os ids começam com "patterns-".

patterns-delete-question = Apagar o padrão { $name }? Os passos dele também se perdem.
patterns-delete = Apagar
patterns-keep = Cancelar
patterns-new = Novo
patterns-copy = Copiar
patterns-rename = Renomear
patterns-rename-question = Escolha uma nova letra para o padrão { $name }. Se outro padrão tiver essa letra, os dois trocam de letra.

## O que adicionar uma tablatura colada fez, no menu, e por que uma tablatura não entrou, na janela
## Colar uma tablatura de bateria.

patterns-tab-added = Padrão { $pattern } criado a partir da tablatura: { $bars } compassos.
patterns-tab-bars-left-out = { $count } compassos depois dos 16 primeiros ficaram de fora.
patterns-tab-odd-bars-left-out = { $count ->
    [0] { $count } compassos que não cabiam ficaram
    [one] 1 compasso que não cabia ficou
   *[other] { $count } compassos que não cabiam ficaram
} de fora.
patterns-tab-labels-left-out = Linhas sem uma peça conhecida ficaram de fora: { $labels }.
patterns-tab-drums-left-out = { $count } peças ficaram de fora: o projeto não tem espaço para mais linhas.
patterns-tab-no-tab = Nenhuma tablatura de bateria encontrada. Cada linha precisa do nome de uma peça e depois de toques e pausas, como x---o---.
patterns-tab-odd-bars = Alguns compassos têm { $widths } caracteres. Só dá para ler compassos de 4, 8, 16 ou 32 caracteres; tercinas não. Para adicionar os outros compassos, marque “{ menu-paste-tab-skip-odd-bars }”.
patterns-tab-unknown-drums = Nomes de peças desconhecidos: { $labels }.
patterns-tab-misaligned = As linhas da tablatura não se alinham: algumas têm mais compassos que outras.
patterns-tab-no-room = Não há espaço para outro padrão: um projeto comporta 26.
