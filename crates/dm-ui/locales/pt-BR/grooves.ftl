# A lista de grooves e a importação de grooves. Os ids começam com "grooves-".
# Um groove é um trecho curto de bateria que se repete, vindo de um arquivo MIDI. Um pacote é
# um zip com muitos desses arquivos, ou um arquivo só.

## Os itens do menu ☰ e a janela da lista de grooves.

grooves-add-from-file = Adicionar grooves de um arquivo
grooves-title = Grooves
grooves-intro = Toque em Tocar para ouvir um groove. Adicionar coloca o groove no projeto como um padrão novo.
grooves-pack = { $name } ({ $count })
grooves-bars = { $count ->
    [0] { $count } compassos
    [one] 1 compasso
   *[other] { $count } compassos
}
grooves-play = Tocar
grooves-stop = Parar
grooves-add = Adicionar
grooves-add-tip = Adicionar como um padrão novo
grooves-delete = Apagar
grooves-keep = Cancelar
grooves-delete-pack-question = Apagar todos os grooves de { $name }?
grooves-delete-groove-question = Apagar o groove { $name }?
grooves-delete-failed = Não foi apagado: { $reason }
grooves-file-kind = Arquivos MIDI, zips e estilos de teclado

## A janela Adicionar grooves de um link.

grooves-add-from-link = Adicionar grooves de um link
grooves-link-hint = Cole um link para um arquivo de groove (.mid) ou um pacote (.zip).
grooves-link-add = Adicionar
grooves-link-downloading-kb = Baixando... { $kb } KB
grooves-link-downloading-mb = Baixando... { $mb } MB
grooves-link-not-a-link = Isto não é um link.
grooves-link-failed = O download falhou. Confira o link e a conexão.
grooves-link-status = O servidor respondeu com um erro ({ $code }).
grooves-link-too-large = O arquivo é grande demais.
grooves-link-web-page = Isto é uma página da web, não um arquivo de groove. Copie o link do próprio download, muitas vezes tocando e segurando o botão de download.
grooves-link-share-refused = Só links para arquivos de grooves podem ser compartilhados com o TickTapDrum.

## O que uma importação fez.

grooves-added = { $count ->
    [0] { $count } grooves adicionados de { $name }.
    [one] 1 groove adicionado de { $name }.
   *[other] { $count } grooves adicionados de { $name }.
}
grooves-left-out = { $refused ->
    [0] { $refused } arquivos ficaram de fora: { $reasons }.
    [one] 1 arquivo ficou de fora: { $reasons }.
   *[other] { $refused } arquivos ficaram de fora: { $reasons }.
}
grooves-only-general-midi = Só a versão General MIDI foi usada.
grooves-not-added = { $name } não foi adicionado: { $reason }.
grooves-none-added = Nada foi adicionado de { $name }. { $refused } arquivos ficaram de fora: { $reasons }.
grooves-none-found = Nada foi adicionado de { $name }: não há grooves nele.
grooves-reason-count = { $reason } ({ $count })
grooves-read-failed = Não deu para ler { $name }: { $reason }
grooves-not-saved = Os grooves não foram guardados: { $reason }

## Por que um arquivo não é um groove que o app aceita, em palavras simples.

grooves-refusal-not-midi = não é um arquivo MIDI
grooves-refusal-no-notes = não tem notas
grooves-refusal-several-channels = é uma música inteira, não um groove
grooves-refusal-not-four-four = não está em 4/4
grooves-refusal-tempo-changes = o andamento muda
grooves-refusal-too-long = tem mais de 16 compassos
grooves-refusal-off-grid = tocado livre, fora da grade
grooves-refusal-other-drum-program = feito para outro programa de bateria (tente a versão General MIDI do pacote)

## Por que um arquivo não pôde ser importado.

grooves-error-not-grooves = { $name } não é um arquivo MIDI nem um zip.
grooves-error-too-large = { $name } é grande demais.
grooves-error-broken-zip = { $name } é um zip danificado.
grooves-error-no-midi-files = { $name } não tem arquivos MIDI.

## O que adicionar um groove ao projeto fez.

grooves-added-pattern = { $bars ->
    [0] Padrão { $pattern } criado: { $name }, { $bars } compassos.
    [one] Padrão { $pattern } criado: { $name }, 1 compasso.
   *[other] Padrão { $pattern } criado: { $name }, { $bars } compassos.
}
grooves-repeats = O arquivo repete { $bars ->
    [0] os mesmos { $bars } compassos
    [one] o mesmo compasso
   *[other] os mesmos { $bars } compassos
} nos seus { $given } compassos, então o padrão fica só com { $bars ->
    [0] eles
    [one] ele
   *[other] eles
}.
grooves-bars-left-out = { $count } compassos depois dos 16 primeiros ficaram de fora.
grooves-rows-added = { $count ->
    [0] { $count } linhas foram adicionadas para peças novas.
    [one] 1 linha foi adicionada para uma peça nova.
   *[other] { $count } linhas foram adicionadas para peças novas.
}
grooves-drums-left-out = { $count } peças ficaram de fora: o projeto não tem espaço para mais linhas.
grooves-no-room = Não há espaço para outro padrão: um projeto comporta 26.
grooves-add-failed = O groove não foi adicionado.
grooves-sources = Grooves grátis
grooves-sources-hint = Estas páginas abrem no navegador. Copie lá um link de download e cole acima.
grooves-source-magenta-page = Groove MIDI Dataset (Google Magenta)
grooves-source-groove-monkee = Groove Monkee: loops MIDI grátis
grooves-source-beat-farm = Groove Monkee: Beat Farm
grooves-magenta-title = Grooves de bateristas de verdade
grooves-magenta-intro = Batidas e viradas tocadas por bateristas numa bateria eletrônica, por estilo. Toque em Tocar para ouvir uma; Carregar começa uma batida nova com ela, como um estilo pronto.
grooves-magenta-credits = Do Groove MIDI Dataset, do Google Magenta (Gillick, Roberts, Engel, Eck e Bamman, 2019), sob a licença CC BY 4.0. Escolhidos e alterados para o TickTapDrum: gravações inteiras de até 16 compassos, com as notas colocadas na grade de 16 passos.
grooves-magenta-page = O Groove MIDI Dataset
grooves-magenta-license = A licença CC BY 4.0
grooves-magenta-load-tip = Começar uma batida nova com este groove

# Depois de adicionar um groove de um estilo de teclado. $kit é o kit do teclado, como RockDrumKit.
grooves-kit-notice = O teclado toca isto com { $kit }.
# Um botão abaixo de grooves-kit-notice. $kit é o kit mais parecido do app, como Power Kit.
grooves-use-kit = Usar { $kit }
