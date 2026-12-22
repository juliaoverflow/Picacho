# Picacho בעברית: תרגום של locales/en/outgoing.ftl

outgoing-wrote = ב-{ $date }, { $name } כתב/ה:

outgoing-forwarded-message = ---------- הודעה שהועברה ----------

outgoing-forward-header =
    מאת: { $name } <{ $address }>
    תאריך: { $date }
    נושא: { $subject }
    אל: { $to }

outgoing-forward-cc = עותק: { $cc }

outgoing-rule-attached = ההודעה המקורית מצורפת.

outgoing-invitation = הזמנה: { $event }

outgoing-cancelled = בוטל: { $event }

outgoing-was-cancelled = { $event } בוטל.

outgoing-invites-you = { $name } מזמין/ה אתכם אל { $event }.

outgoing-the-event-as-it-is-now = האירוע כפי שהוא עכשיו.

outgoing-proposes = { $name } מציע/ה זמן אחר עבור { $event }:

outgoing-read = נקרא: { $subject }

outgoing-your-message-was-displayed = ההודעה שלכם “{ $subject }” הוצגה.

outgoing-your-message-to-was-displayed-on = ההודעה שלכם אל { $address } הוצגה ב-{ $date }.

outgoing-receipt-subject = נושא: { $subject }

outgoing-this-only-says-the-message-was = זה רק מעיד שההודעה הוצגה; אין בכך ערובה שהיא נקראה או הובנה.
outgoing-cloud-shared-as-links = קבצים ששותפו כקישורים:

outgoing-redirect-attached = ההודעה שהופנתה מצורפת.

outgoing-available-times = אלה זמנים שמתאימים לי ({ $zone }):

outgoing-task-answer = { $status ->
        [accepted] { $who } אישר/ה את המשימה { $task }.
        [declined] { $who } דחה/תה את המשימה { $task }.
        [tentative] { $who } אולי ייקח/תיקח את המשימה { $task }.
        [failed] { $who } לא הצליח/ה לבצע את המשימה { $task }.
       *[other] { $who } השיב/ה בנוגע למשימה { $task }.
    }

outgoing-task-untitled = משימה ללא כותרת

outgoing-free-busy-subject = זמני פנוי ועסוק של { $who }

outgoing-free-busy-answer = מתי { $who } עסוק/ה, כפי שהתבקש.

outgoing-poll-votes = הצבעות: { $poll }

outgoing-voted-in-poll = { $name } הצביע/ה בסקר { $poll }.

outgoing-poll-decided = הסקר { $poll } הוכרע: { $when }.
