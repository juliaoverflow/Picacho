# Picacho по-русски (перевод locales/en; там же комментарии к каждому
# сообщению).

outgoing-wrote = { $date }, { $name } пишет:

outgoing-forwarded-message = ---------- Пересланное сообщение ----------

outgoing-forward-header =
    От: { $name } <{ $address }>
    Дата: { $date }
    Тема: { $subject }
    Кому: { $to }

outgoing-forward-cc = Копия: { $cc }

outgoing-rule-attached = Исходное сообщение прикреплено.

outgoing-invitation = Приглашение: { $event }

outgoing-cancelled = Отменено: { $event }

outgoing-was-cancelled = Событие «{ $event }» отменено.

outgoing-invites-you = { $name } приглашает вас: { $event }.

outgoing-the-event-as-it-is-now = Событие в его нынешнем виде.

outgoing-proposes = { $name } предлагает другое время для «{ $event }»:

outgoing-read = Прочитано: { $subject }

outgoing-your-message-was-displayed = Ваше сообщение «{ $subject }» было показано.

outgoing-your-message-to-was-displayed-on = Ваше сообщение для { $address } было показано { $date }.

outgoing-receipt-subject = Тема: { $subject }

outgoing-this-only-says-the-message-was = Это означает лишь то, что сообщение было показано; это не гарантирует, что оно было прочитано или понято.

outgoing-cloud-shared-as-links = Файлы, переданные ссылками:

outgoing-redirect-attached = Перенаправленное сообщение прикреплено.

outgoing-available-times = Мне подходит это время ({ $zone }):

outgoing-task-answer = { $status ->
        [accepted] { $who } принимает задачу «{ $task }».
        [declined] { $who } отклоняет задачу «{ $task }».
        [tentative] { $who } возможно возьмёт задачу «{ $task }».
        [failed] { $who } не смог(ла) выполнить задачу «{ $task }».
       *[other] { $who } ответил(а) по задаче «{ $task }».
    }

outgoing-task-untitled = Задача без названия

outgoing-free-busy-subject = Свободное и занятое время { $who }

outgoing-free-busy-answer = Когда { $who } занят(а), как вы просили.

outgoing-poll-votes = Голоса: { $poll }

outgoing-voted-in-poll = { $name } проголосовал(а) в опросе «{ $poll }».

outgoing-poll-decided = По опросу { $poll } принято решение: { $when }.
