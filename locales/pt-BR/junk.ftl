# Picacho in Brazilian Portuguese: a community translation of locales/en/junk.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

junk-section = Lixo eletrônico

junk-filter-on-this-computer = Filtrar spam neste computador

junk-filter-on-this-computer-caption = Aprende com os e-mails que você move para dentro e para fora de Spam e move para Spam os novos e-mails que tem certeza de que são spam. Ele aprende mesmo desativado.

junk-sensitivity = Sensibilidade

junk-sensitivity-caption = Quão certo ele precisa estar antes de considerar um e-mail como spam.

junk-sensitivity-cautious = Cauteloso

junk-sensitivity-balanced = Equilibrado

junk-sensitivity-aggressive = Agressivo

junk-spare-known = Nunca tratar como spam e-mails de pessoas que você conhece

junk-spare-known-caption = Pessoas da sua lista de contatos e pessoas para quem você já escreveu.

junk-mark-read = Marcar spam como lido

junk-reading-what-it-learned = Lendo o que ele aprendeu…

junk-taught = Até agora ensinado com { $spam } spam e { $ham } e-mails bons.

junk-needs-more = Ele começa a julgar quando tiver mais { $spam } spam e mais { $ham } e-mails bons para aprender.

junk-learning = Aprendendo com os e-mails daqui…

junk-checking = Procurando spam nas suas caixas de entrada…

junk-forgetting = Esquecendo o que aprendeu…

junk-learn-from-mail-here = Aprender com os e-mails daqui

junk-check-inboxes-now = Verificar caixas de entrada agora

junk-forget-what-it-learned = Esquecer o que aprendeu…

junk-forget-for-good = Esquecer de vez

junk-keep-it = Manter

junk-learn-caption = Aprender com os e-mails daqui considera o Spam de cada conta como spam e os e-mails lidos da caixa de entrada como bons. O que ele aprende fica neste computador, guardado como impressões digitais embaralhadas, e não como palavras.

junk-trained = { $total ->
    [0] Nada novo para aprender: já se aprendeu com os e-mails daqui.
   *[other] Aprendeu com { $spam } mensagens de spam e { $ham } mensagens boas.
}

junk-couldnt-learn = O filtro de spam não conseguiu aprender: { $e }

junk-swept = { $count ->
    [0] Nenhum spam encontrado nas suas caixas de entrada.
    [one] 1 mensagem movida para Spam.
   *[other] { $shown } mensagens movidas para Spam.
}

junk-couldnt-check = Não foi possível mover o spam para todos os lugares: { $e }

junk-forgotten = O filtro de spam esqueceu tudo o que aprendeu.

junk-couldnt-forget = O filtro de spam não conseguiu esquecer: { $e }

junk-accounts = Contas que o filtro de spam avalia

junk-server-headers = Cabeçalhos de spam dos servidores

junk-server-headers-caption = Servidores de e-mail que executam um filtro de spam (SpamAssassin, Rspamd, Microsoft 365) escrevem o veredito em cada mensagem. Acredite nele apenas para servidores que você sabe que executam um: qualquer pessoa pode escrever esses cabeçalhos. Um servidor dizendo que um e-mail não é spam nunca o mantém fora de Spam.

junk-trust-server = Mover para Spam os e-mails que o filtro de spam do servidor considera spam

junk-score = Spam a partir da pontuação

junk-score-caption = Seu próprio limite para as pontuações do SpamAssassin, do Rspamd e de outros. O nível de confiança de spam da Microsoft segue o próprio.

junk-score-servers-own = Veredito do servidor

junk-score-at-least = { $score } ou mais

junk-engine-spamassassin = SpamAssassin

junk-engine-rspamd = Rspamd

junk-engine-microsoft = Microsoft 365 e Exchange

junk-engine-other = Outros sinalizadores de spam

junk-server-says-spam = O { $engine } no servidor marcou esta mensagem como spam.

junk-server-says-spam-score = O { $engine } no servidor marcou esta mensagem como spam (pontuação { $score }).
