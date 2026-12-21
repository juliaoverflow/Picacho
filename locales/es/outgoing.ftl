outgoing-wrote = El { $date }, { $name } escribió:

outgoing-forwarded-message = ---------- Mensaje reenviado ----------

outgoing-forward-header =
    De: { $name } <{ $address }>
    Fecha: { $date }
    Asunto: { $subject }
    Para: { $to }

outgoing-forward-cc = Cc: { $cc }

outgoing-rule-attached = Se adjunta el mensaje original.

outgoing-invitation = Invitación: { $event }

outgoing-cancelled = Cancelado: { $event }

outgoing-was-cancelled = Se canceló { $event }.

outgoing-invites-you = { $name } te invita a { $event }.

outgoing-the-event-as-it-is-now = El evento tal como está ahora.

outgoing-proposes = { $name } propone otra hora para { $event }:

outgoing-read = Leído: { $subject }

outgoing-your-message-was-displayed = Tu mensaje «{ $subject }» se ha mostrado.

outgoing-your-message-to-was-displayed-on = Tu mensaje para { $address } se mostró el { $date }.

outgoing-receipt-subject = Asunto: { $subject }

outgoing-this-only-says-the-message-was = Esto solo indica que el mensaje se mostró; no garantiza que se haya leído o entendido.

outgoing-cloud-shared-as-links = Archivos compartidos como enlaces:

outgoing-redirect-attached = Se adjunta el mensaje redirigido.

outgoing-available-times = Estos horarios me vienen bien ({ $zone }):

outgoing-task-answer = { $status ->
        [accepted] { $who } ha aceptado la tarea { $task }.
        [declined] { $who } ha rechazado la tarea { $task }.
        [tentative] { $who } podría encargarse de la tarea { $task }.
        [failed] { $who } no pudo hacer la tarea { $task }.
       *[other] { $who } ha respondido sobre la tarea { $task }.
    }

outgoing-task-untitled = Tarea sin título

outgoing-free-busy-subject = Horas libres y ocupadas de { $who }

outgoing-free-busy-answer = Cuándo está ocupado/a { $who }, según lo pedido.

outgoing-poll-votes = Votos: { $poll }

outgoing-voted-in-poll = { $name } votó en la encuesta { $poll }.

outgoing-poll-decided = La encuesta { $poll } está decidida: { $when }.
