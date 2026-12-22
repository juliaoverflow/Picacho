# Picacho in Brazilian Portuguese: a community translation of locales/en/outgoing.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

outgoing-wrote = Em { $date }, { $name } escreveu:

outgoing-forwarded-message = ---------- Mensagem encaminhada ----------

outgoing-forward-header =
    De: { $name } <{ $address }>
    Data: { $date }
    Assunto: { $subject }
    Para: { $to }

outgoing-forward-cc = Cc: { $cc }

outgoing-rule-attached = A mensagem original está anexada.

outgoing-invitation = Convite: { $event }

outgoing-cancelled = Cancelado: { $event }

outgoing-was-cancelled = { $event } foi cancelado.

outgoing-invites-you = { $name } convida você para { $event }.

outgoing-the-event-as-it-is-now = O evento como está agora.

outgoing-proposes = { $name } propõe outro horário para { $event }:

outgoing-read = Lida: { $subject }

outgoing-your-message-was-displayed = Sua mensagem “{ $subject }” foi exibida.

outgoing-your-message-to-was-displayed-on = Sua mensagem para { $address } foi exibida em { $date }.

outgoing-receipt-subject = Assunto: { $subject }

outgoing-this-only-says-the-message-was = Isto só informa que a mensagem foi exibida; não garante que ela foi lida ou compreendida.

outgoing-cloud-shared-as-links = Arquivos compartilhados como links:

outgoing-redirect-attached = A mensagem redirecionada está anexada.

outgoing-available-times = Estes horários funcionam para mim ({ $zone }):

outgoing-task-answer = { $status ->
        [accepted] { $who } aceitou a tarefa { $task }.
        [declined] { $who } recusou a tarefa { $task }.
        [tentative] { $who } talvez assuma a tarefa { $task }.
        [failed] { $who } não conseguiu fazer a tarefa { $task }.
       *[other] { $who } respondeu sobre a tarefa { $task }.
    }

outgoing-task-untitled = Tarefa sem título

outgoing-free-busy-subject = Horários livres e ocupados de { $who }

outgoing-free-busy-answer = Quando { $who } está ocupado(a), como solicitado.

outgoing-poll-votes = Votos: { $poll }

outgoing-voted-in-poll = { $name } votou na enquete { $poll }.

outgoing-poll-decided = A enquete { $poll } foi decidida: { $when }.
