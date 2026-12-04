# Picacho in Brazilian Portuguese: a community translation of locales/en/forwarding.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

forwarding-description = Descrição

forwarding-display-name = Nome de exibição

forwarding-the-name-recipients-see-like-jane = O nome que os destinatários veem, como Maria Silva

forwarding-unknown-contact = Contato desconhecido

forwarding-last-written = Último e-mail escrito { $date }

forwarding-received = Recebidos

forwarding-sent = Enviados

forwarding-d-total = { $what } { $recent } ({ $contact_recent_days }d) · { $total }{ $partial ->
        [yes] +
       *[no] {""}
    } no total

forwarding-cancel = Cancelar

forwarding-forwarding = Encaminhamento

forwarding-add-service = Adicionar serviço

forwarding-add-a-service = Adicionar um serviço

forwarding-api-key = Chave de API

forwarding-proton-account = Conta Proton

forwarding-proton-pass-extra-password = Senha extra do Proton Pass

forwarding-proton-password = Senha do Proton

forwarding-sign-in-to-proton-pass-to-manage = O Proton encerrou a sessão do Proton Pass. Entre no Proton Pass novamente para gerenciar estes aliases.

forwarding-proton-ended-the-pass-session-sign-in = O Proton guarda estes aliases no Proton Pass, que faz login por conta própria. Entre com a senha do Proton da conta.

forwarding-sign-in = Entrar…

forwarding-sign-in-to-proton-pass-again = Entrar no Proton Pass…

forwarding-signed-in-to-proton-pass = Conectado ao Proton Pass

forwarding-proton-pass-signs-in-on-its-own = O Proton Pass, onde o Proton guarda estes aliases, faz login por conta própria: o Proton não dá acesso a ele ao login do e-mail. Somente a sessão do Pass é guardada, no chaveiro do sistema; a senha não é.

forwarding-only-if-you-protect-proton-pass = Somente se você protege o Proton Pass com uma senha extra. Ela é guardada no chaveiro do sistema, como as chaves de API.

forwarding-no-proton-account = Nenhuma conta Proton aqui está conectada diretamente, ou os aliases de cada uma já estão listados. Primeiro adicione uma conta Proton (não pelo Proton Mail Bridge).

forwarding-open = Abrir

forwarding-server = Servidor

forwarding-only-for-a-self-hosted-server = Somente para um servidor auto-hospedado. Em branco usa { $default_server }.

forwarding-connecting = Conectando…
forwarding-loading-proton-addresses = Carregando seus endereços e aliases do Proton…

forwarding-connect = Conectar

forwarding-alias = { $count ->
        [one] { $count } alias
       *[other] { $count } aliases
    }

forwarding-to = para { $email }

forwarding-to-any-mailbox = para qualquer caixa de correio

forwarding-more = Mais

forwarding-remove-its-aliases-keep-working-picacho = Remover { $label }? Os aliases dele continuam funcionando; o Picacho deixa de gerenciá-los.

forwarding-remove = Remover

forwarding-a-removed-mailbox = uma caixa de correio removida

forwarding-any-mailbox = Qualquer caixa de correio

forwarding-where-the-aliases-mail-arrives-any = Onde chegam os e-mails dos aliases. Qualquer caixa de correio procura em todas as contas.

forwarding-send-as-an-alias-by-choosing = Envie como um alias escolhendo-o em De. A mensagem sai de { $mailbox }, que deve ser uma caixa de correio verificada em { $label }.

forwarding-only-relays-replies-to-mail-it = { $label } só retransmite respostas a e-mails que ele encaminhou; novas mensagens não podem ser enviadas como um alias.

forwarding-forwards-to = Encaminha para

forwarding-new-alias = Novo alias

forwarding-no-mailbox-here-receives-its-aliases = Nenhuma caixa de correio aqui recebe os aliases dele ainda; escolha uma em Encaminha para.

forwarding-cant-write-as-new-mail-and = { $aliases } não pode escrever como { $count ->
        [one] ele mesmo
       *[other] eles mesmos
    }: novos e-mails e respostas saem como um alias, e o alias usado é mostrado onde o endereço dele estava, nos e-mails recebidos e enviados.

forwarding-send-only-as-aliases = Enviar somente como aliases

forwarding-no-aliases-yet = Nenhum alias ainda.

forwarding-no-alias-matches = Nenhum alias corresponde.

forwarding-of-aliases = { $count ->
        [one] { $first }–{ $end } de { $count } alias
       *[other] { $first }–{ $end } de { $count } aliases
    }

forwarding-first = « Primeira

forwarding-previous = ‹ Anterior

forwarding-page-of = Página { $page } de { $pages } · { $label }

forwarding-next = Próxima ›

forwarding-last = Última »

forwarding-a-prefix = um prefixo de { $to_lowercase }

forwarding-a-random-prefix = um prefixo aleatório

forwarding-creates = Cria { $prefix }{ $suffix }

forwarding-creates-with = Cria { $random } com { $suffix }

forwarding-creates-with-this-domain-only-takes = Cria { $random } com { $suffix }. Este domínio só aceita aliases aleatórios.

forwarding-loading-domains = Carregando domínios…

forwarding-default-domain = Domínio padrão

forwarding-wont-make-more-aliases-on-this = { $label } não criará mais aliases neste plano.

forwarding-couldnt-list-domains-new-aliases-use = Não foi possível listar os domínios: { $e }. Novos aliases usam o domínio padrão.

forwarding-try-again = Tentar novamente

forwarding-new-alias-2 = Novo alias

forwarding-forwards-to-2 = Encaminha para { $email }

forwarding-random-prefix = Prefixo aleatório

forwarding-creating = Criando…

forwarding-create = Criar

forwarding-forward-mail-sent-to-this-alias = Encaminhar e-mails enviados a este alias

forwarding-off = Desativado

forwarding-own-account = Conta própria

forwarding-save = Salvar

forwarding-delete-mail-sent-to-it-will = Excluir { $email }? Os e-mails enviados a ele serão recusados.

forwarding-delete = Excluir

forwarding-reverse-aliases = Aliases reversos

forwarding-refresh = Atualizar

forwarding-writing-to-one-of-these-from = Escrever para um destes a partir da sua caixa de correio envia como o alias. Eles ficam parcialmente ocultos aqui; copie um para usá-lo.

forwarding-loading = Carregando…

forwarding-adding = Adicionando…

forwarding-add = Adicionar

forwarding-delete-the-contact-its-reverse-alias = Excluir o contato { $title }? O alias reverso dele deixa de funcionar.

forwarding-none-yet-simplelogin-makes-one-for = Nenhum ainda. { $label } cria um para cada pessoa que escreve para este alias, ou para quem você escreve a partir dele; adicione um acima para escrever para alguém novo.

forwarding-no-contact-matches = Nenhum contato corresponde.

forwarding-of-contacts = { $total_shown ->
        [one] { $first }–{ $end } de { $total_shown } contato
       *[other] { $first }–{ $end } de { $total_shown } contatos
    }

forwarding-blocked = Bloqueado

forwarding-copy-reverse-alias = Copiar alias reverso

forwarding-copy-reverse-alias-2 = Copiar alias reverso

forwarding-unblock-contact = Desbloquear contato

forwarding-block-contact = Bloquear contato

forwarding-delete-contact = Excluir contato…

forwarding-contact-deleted = Contato excluído

forwarding-enter-the-address-you-want-to = Informe o endereço para o qual você quer escrever.

forwarding-reverse-alias-for-ready-copied = Alias reverso de { $contact } pronto · copiado

forwarding-default-recipient = Destinatário padrão

forwarding-an-alias-needs-at-least-one = Um alias precisa de pelo menos uma caixa de correio.

forwarding-refresh-aliases = Atualizar aliases

forwarding-remove-service = Remover serviço…

forwarding-copy-address = Copiar endereço

forwarding-add-description = Adicionar descrição…

forwarding-edit-description = Editar descrição…

forwarding-set-display-name = Definir nome de exibição…

forwarding-edit-display-name = Editar nome de exibição…

forwarding-unpin = Desafixar

forwarding-pin = Fixar

forwarding-encrypt-with-pgp = Criptografar com PGP

forwarding-hide-reverse-aliases = Ocultar aliases reversos

forwarding-show-reverse-aliases = Mostrar aliases reversos

forwarding-show-in-its-mailbox = Mostrar na caixa de correio dele

forwarding-show-as-its-own-account = Mostrar como conta própria

forwarding-delete-alias = Excluir alias…

forwarding-delete-address = Excluir endereço…

forwarding-the-mailbox-you-write-from = a caixa de correio de onde você escreve
