//! Bookings in an email's text, for senders that give no markup: read only
//! in mail about a trip (`about_travel`), line by line.
//!
//! **Flights.** Each flight is anchored by its number (an airline's
//! designator and up to four digits, "UA 123", or any two characters after
//! a "Flight" label) or its route ("SFO → JFK", "San Francisco (SFO) to New
//! York (JFK)", two airports of `places` on one line), a number and a route
//! within a few lines of each other being one flight. The lines from one
//! flight to the next are its own (a date heading just above the next is
//! the next's), and give its departure and arrival ("Depart 8:30 AM",
//! "Arrival: 17:05", else its first two times), boarding, check-in opening
//! ("Check-in opens 24 hours before departure"), gate, terminal and seat. A
//! time without a date takes the flight's (or the one before's) day; an
//! arrival before its departure, or marked "+1", is the next day's.
//!
//! **Trains** are read the same way, anchored by train numbers ("ICE 597",
//! "Train 2153") and stations ("Berlin Hbf → München Hbf", "From: … To:
//! …"), with platforms and coaches.
//!
//! **Hotels.** A stay is a check-in date ("Check-in: Fri, Mar 19") with a
//! check-out date or a number of nights; its name from the subject ("Your
//! stay at …"), a labelled line ("Hotel: …"), or the sender (unless a
//! booking site); its address from an "Address:" line.
//!
//! Bounded: the first `TEXT` characters are read, lines past `MAX_LINE`
//! characters are cut.
use super::places::{self, AMBIGUOUS_AIRLINES, NOT_AIRPORTS};
use super::when::{Moment, Reader, When};
use super::{Kind, Place, Segment, Source};
use chrono::{Duration, NaiveDate, NaiveTime};
use regex::Regex;

/// How much of a message's text is read.
const TEXT: usize = 40_000;
/// How much of one line is read.
const MAX_LINE: usize = 400;
/// Lines read at most.
const MAX_LINES: usize = 2_000;
/// How far apart (in lines) a flight's number and route may be.
const ANCHOR_GAP: usize = 4;
/// Lines after a flight's anchor read for it at most, without another
/// flight after it.
const BODY_LINES: usize = 25;

/// Subjects of mail about a trip, in the languages read.
static TRAVEL_SUBJECT: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
    || {
        Regex::new(
        r"(?ix)
        \bflights?\b | \bitinerar(?:y|ies)\b | \bboarding\s+pass | \be-?tickets?\b
        | \b(?:online\s+|web\s+|mobile\s+)?check[\s-]?in\s+(?:now|opens?|is\s+(?:now\s+)?open|available|for|reminder|confirmation|details)\b
        | \btime\s+to\s+check[\s-]?in\b | \bcheck[\s-]?in\s+(?:and|&)\s+check[\s-]?out\b
        | \bbooking\b | \breservation\b | \bhotel\b
        | \b(?:your|upcoming|the|our|next)\s+(?:trip|stay|journey|travel\s+plans?)\b
        | \btrip\s+(?:to|details|confirmation|itinerary|id|summary|reminder|update)\b
        | \bstay\s+(?:at|in|with)\b
        | \btravel\s+(?:itinerary|confirmation|documents?|details|reservation)\b
        | \bdeparture\s+(?:time|gate|reminder|details|information|update|change)\b
        | \btrain\s+(?:tickets?|journey|booking|reservation|confirmation|to)\b
        | \brail\s+(?:tickets?|pass|journey|booking)\b
        | \bgate\s+change | \bschedule\s+change
        | \bflug\b | \bbuchung | \breise\b | \breiseplan | \bzug\b | \bfahrkarte | \bbahn\b
        | \bvuelo | \breserva\b | \bviaje\b | \bitinerario | \bbillete
        | \bvol\b | \bréservation | \bvoyage | \bséjour | \bbillet\b
        | \bvolo\b | \bprenotazione | \bviaggio | \bbiglietto
        | \bvoo\b | \bviagem | \bpassagem | \bbilhete
        | \bvlucht | \bboeking | \breis\b
        | フライト | 航班 | 予約 | 预订 | 預訂 | ホテル | 酒店 | 列車 | 新幹線
        ",
    )
    .expect("pattern")
    },
    crate::manage::memory::REGEX_IDLE,
);

/// Subjects of mail that is no booking, though it reads like one: replies,
/// offers, surveys, newsletters, account mail.
static NOT_TRAVEL: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
    || {
        Regex::new(
        r"(?ix)
        ^\s*(?:re|aw|sv|vs)\s*(?:\[\d+\])?\s*:
        | \bdeals?\b | \bsale\b | \b\d+\s?%\s*off\b | \bfare\s+alert | \bprice\s+(?:drop|alert|watch)
        | \bsave\s+up\s+to | \bnewsletter | \bsurvey | \bhow\s+was\s+your | \brate\s+your
        | \breview\s+your\s+(?:stay|trip|flight|ride) | \btell\s+us\s+about
        | \bearn\s+(?:\d[\d,]*\s+)?(?:bonus\s+)?(?:miles|points) | \bspecial\s+offers? | \bdon'?t\s+miss
        | \bbook\s+(?:now|today|your\s+next) | \bwhere\s+to\s+next | \binspiration | \bwish\s*list
        | \bgift\s+card | \bstatement\b | \bpassword | \bverify\s+your | \bsign[\s-]?in\b | \bnew\s+device
        ",
    )
    .expect("pattern")
    },
    crate::manage::memory::REGEX_IDLE,
);

/// Subjects saying a booking was cancelled.
static CANCELLED: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
    || {
        Regex::new(
        r"(?i)\bcancel(?:l?ed|lation)\b|\bstorniert|\bstornierung|\bcancelad[oa]\b|\bcancelación|\bannul(?:é|ée|ation)\b|\bcancellat[oa]\b|\bcancellazione|\bcancelamento|\bgeannuleerd|\bannulering|取消|キャンセル",
    )
    .expect("pattern")
    },
    crate::manage::memory::REGEX_IDLE,
);
/// What a subject says of cancelling that isn't a cancellation.
static NOT_CANCELLED: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
    || {
        Regex::new(r"(?i)\bfree\s+cancel|\bcancel(?:lation)?\s+polic|\bcancel\s+(?:or|and)\s+change|\bhow\s+to\s+cancel")
        .expect("pattern")
    },
    crate::manage::memory::REGEX_IDLE,
);

/// Words in a message that it is about a flight.
static FLIGHT_WORDS: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
    || {
        Regex::new(
        r"(?i)\bflights?\b|\bboarding\s+pass|\bairlines?\b|\bairways\b|\bairport\b|\bflug\w*|\babflug\b|\bvuelo|\baeropuerto|\bvol\b|\baéroport|\bvolo\b|\baeroporto|\bvoo\b|\bvlucht|\bluchthaven|\bpnr\b|\brecord\s+locator|\bbordkarte|\btarjeta\s+de\s+embarque|\bcarte\s+d.embarquement|\bcarta\s+d.imbarco|\bcartão\s+de\s+embarque|\binstapkaart|航班|搭乗|フライト|空港|机场",
    )
    .expect("pattern")
    },
    crate::manage::memory::REGEX_IDLE,
);
/// Words in a message that it is about a train.
static TRAIN_WORDS: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
    || {
        Regex::new(
        r"(?i)\btrains?\b|\brail(?:way)?\b|\bbahn\b|\bzug\b|\btren\b|\btreno\b|\btrein\b|\bsncf\b|\btgv\b|\beurostar|\bamtrak|\btrenitalia|\brenfe|\btrainline|\bplatform\b|\bgleis\b|\bvoie\b|\bbinario\b|\bstation\b|\bbahnhof|\bhbf\b|\bgare\b|\bestación|列車|新幹線|火车",
    )
    .expect("pattern")
    },
    crate::manage::memory::REGEX_IDLE,
);
/// Words in a message that it is about a hotel stay.
static HOTEL_WORDS: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
    || {
        Regex::new(
        r"(?i)\bhotels?\b|\bstay\b|\blodging|\baccommodation|\bresort\b|\binn\b|\bsuites?\b|\bhostel|\bmotel|\bairbnb|\bbooking\.com|\bunterkunft|\balojamiento|\bhébergement|\bhôtel|\balbergo|\bhospedagem|\bnights?\b|\bnächte|\bnoches|\bnuits|\bnotti|\bnoites|\bnachten|ホテル|酒店",
    )
    .expect("pattern")
    },
    crate::manage::memory::REGEX_IDLE,
);

/// A confirmation code after its label: "Confirmation code: ABC123",
/// "Booking reference ABC123", "Record locator: ABC123", "PNR ABC123",
/// "Buchungsnummer: 12345678", "Código de reserva: ABC123".
static CONFIRMATION: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
    || {
        Regex::new(
        r"(?x)
        (?i:\b(?:
            confirmation | booking | reservation | record\s+locator | pnr | trip | itinerary | reference
            | buchungs | reservierungs | código\s+de | localizador | référence | numéro\s+de | codice\s+(?:di\s+)?
            | code\s+de | número\s+de | boekings | reserverings | bestätigungs
        )
        (?:\s*(?:code|number|no\.?|nr\.?|num\.?|\#|id|ref(?:erence|erenz)?\.?|nummer|reserva|réservation|dossier
            |prenotazione|confirmación|confirmação|confirmation|locator|nr)\b\.?)*)
        \s*(?i:is)?\s*[:\#]?\s*(?i:is)?\s*
        (?P<code>[A-Z0-9][A-Z0-9-]{4,19})\b
        ",
    )
    .expect("pattern")
    },
    crate::manage::memory::REGEX_IDLE,
);

/// All-letter words of six letters a label may stand before that are no
/// confirmation code.
#[rustfmt::skip]
const NOT_CODES: &[&str] = &[
    "STATUS", "NUMBER", "PLEASE", "CHANGE", "DETAIL", "ONLINE", "CANCEL", "MANAGE", "REVIEW",
    "TRAVEL", "FLIGHT", "HOTELS", "TICKET", "AIRWAY", "RETURN", "ARRIVE", "DEPART", "BEFORE",
    "NUMMER", "CODIGO", "NUMERO", "REMARK", "NOTICE", "POLICY", "ACCESS", "UPDATE", "SELECT",
    "DATES", "GUESTS", "SUMMARY", "RECEIPT",
];

/// A flight number: an airline's designator, then up to four digits.
static FLIGHT_NO: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
    || Regex::new(r"\b([A-Z][A-Z0-9]|[0-9][A-Z])\s?(\d{1,4})\b").expect("pattern"),
    crate::manage::memory::REGEX_IDLE,
);
/// A flight's label just before a number: "Flight", "Flight no.", "Flug".
static FLIGHT_LABEL: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
    || {
        Regex::new(
        r"(?i)(?:flight|flug|vuelo|vol|volo|voo|vlucht|lot|рейс|航班|便)\s*(?:no\.?|number|nr\.?|n[º°]|\#)?\s*:?\s*$",
    )
    .expect("pattern")
    },
    crate::manage::memory::REGEX_IDLE,
);
/// What after a number makes it a time or an amount, not a flight.
static NOT_AFTER_NUMBER: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
    || {
        Regex::new(
            r"(?i)^(?:[:.h]\d|\s?[ap]\.?m\b|\s?(?:%|kg|lbs?|km|mi|min|hrs?|nights?)\b|,\d{3})",
        )
        .expect("pattern")
    },
    crate::manage::memory::REGEX_IDLE,
);
/// A time just before a designator ("10:30 AM 15"): not a flight.
static TIME_BEFORE: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
    || Regex::new(r"\d[:.]?\d*\s*$").expect("pattern"),
    crate::manage::memory::REGEX_IDLE,
);

/// "San Francisco (SFO) → New York (JFK)", "(SFO) to (JFK)".
static NAMED_ROUTE: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
    || {
        Regex::new(
        r"(?P<a>[^()\n]{0,60}?)\(\s*(?P<ac>[A-Z]{3})\s*\)\s*(?:→|->|⇒|➔|➝|⟶|✈|–|—|-|>|›|»|\bto\b|\bnach\b|\bà\b|\ba\b|\bpara\b|\bnaar\b|\baté\b|\s)\s*(?P<b>[^()\n]{0,60}?)\(\s*(?P<bc>[A-Z]{3})\s*\)",
    )
    .expect("pattern")
    },
    crate::manage::memory::REGEX_IDLE,
);
/// "SFO → JFK", "SFO - JFK", "SFO to JFK".
static CODE_ROUTE: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
    || {
        Regex::new(
            r"\b([A-Z]{3})\s*(?:→|->|⇒|➔|➝|⟶|✈|–|—|-|>|›|»|/|\bto\b|\bnach\b|\bà\b)\s*([A-Z]{3})\b",
        )
        .expect("pattern")
    },
    crate::manage::memory::REGEX_IDLE,
);
/// A code in parentheses: "(SFO)".
static PAREN_CODE: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
    || Regex::new(r"\(\s*([A-Z]{3})\s*\)").expect("pattern"),
    crate::manage::memory::REGEX_IDLE,
);
/// Three capitals standing alone.
static BARE_CODE: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
    || Regex::new(r"\b([A-Z]{3})\b").expect("pattern"),
    crate::manage::memory::REGEX_IDLE,
);

/// A train number: an operator's or a service's name and its digits.
static TRAIN_NO: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
    || {
        Regex::new(
        r"\b(ICE|IC|EC|ECE|TGV|INOUI|OUIGO|TER|RE|RB|IRE|EN|NJ|RJX?|AVE|ALVIA|AVLO|IR|FR|FA|FB|Eurostar|Thalys|Frecciarossa|Frecciargento|Frecciabianca|Italo|Amtrak|Acela|Railjet|Nightjet|Shinkansen|KTX)\s?(\d{1,5})\b",
    )
    .expect("pattern")
    },
    crate::manage::memory::REGEX_IDLE,
);
/// A train's number after its label: "Train 2153", "Zug Nr. 597".
static TRAIN_LABEL_NO: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
    || {
        Regex::new(r"(?i)\b(?:train|zug|tren|treno|trein|поезд)\s*(?:no\.?|number|nr\.?|n[º°]|\#)?\s*:?\s*(\d{2,5})\b")
        .expect("pattern")
    },
    crate::manage::memory::REGEX_IDLE,
);
/// Arrows between two places' names.
const ARROWS: &[&str] = &["→", "->", "⇒", "➔", "➝", "⟶", "›", "»"];

/// Labels of a departure's time.
static DEPART: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
    || {
        Regex::new(
        r"(?i)\b(?:depart(?:s|ure|ing)?|leaves?|take[\s-]?off|abflug|abfahrt|salida|sale|départ|partenza|partida|vertrek|vertrekt|отправление|вылет)\b|出発|出发",
    )
    .expect("pattern")
    },
    crate::manage::memory::REGEX_IDLE,
);
/// Labels of an arrival's time.
static ARRIVE: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
    || {
        Regex::new(
        r"(?i)\b(?:arriv(?:e|es|al|ing)|lands?|landing|ankunft|llegada|llega|arrivée|arrivo|chegada|aankomst|прибытие)\b|到着|到达",
    )
    .expect("pattern")
    },
    crate::manage::memory::REGEX_IDLE,
);
/// Labels of boarding's time.
static BOARDING: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
    || {
        Regex::new(
        r"(?i)\b(?:boarding(?:\s+(?:time|starts?|begins?))?|boards?(?:\s+at)?|einstieg|embarque|embarquement|imbarco|instappen)\b|搭乗開始|登机时间",
    )
    .expect("pattern")
    },
    crate::manage::memory::REGEX_IDLE,
);
/// When online check-in opens.
static CHECK_IN_OPENS: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
    || {
        Regex::new(
        r"(?i)\b(?:online\s+|web\s+)?check[\s-]?in\s+(?:opens|starts|begins|is\s+(?:now\s+)?(?:open|available)|available|öffnet|abre|ouvre|apre|opent)\b",
    )
    .expect("pattern")
    },
    crate::manage::memory::REGEX_IDLE,
);
/// "24 hours before".
static HOURS_BEFORE: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
    || {
        Regex::new(
        r"(?i)\b(\d{1,3})\s*(?:hours?|hrs?|h|stunden|horas|heures|ore|uur)\s+(?:before|prior|ahead|vor|antes|avant|prima|voor)\b",
    )
    .expect("pattern")
    },
    crate::manage::memory::REGEX_IDLE,
);
/// A gate after its label.
static GATE: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
    || {
        Regex::new(
        r"(?i:\b(?:gate|flugsteig|puerta(?:\s+de\s+embarque)?|porte|portão|uscita)\b|ゲート|登机口)\s*(?i:no\.?|number|nr\.?)?\s*[:\#]?\s*([A-Z]?\d{1,3}[A-Z]?|[A-Z]{1,2}\d{0,3})\b",
    )
    .expect("pattern")
    },
    crate::manage::memory::REGEX_IDLE,
);
/// A terminal after its label.
static TERMINAL: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
    || Regex::new(r"(?i:\bterminal\b)\s*[:\#]?\s*([A-Z0-9]{1,3})\b").expect("pattern"),
    crate::manage::memory::REGEX_IDLE,
);
/// A plane's seat after its label: "Seat 14C".
static SEAT: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
    || {
        Regex::new(
        r"(?i:\b(?:seats?|sitzplatz|platz|asiento|siège|place|posto|assento|stoel)\b(?:\s+(?:no\.?|number|nr\.?))?)\s*[:\#]?\s*(\d{1,3}[A-K])\b",
    )
    .expect("pattern")
    },
    crate::manage::memory::REGEX_IDLE,
);
/// A train's seat: "Seat 45", "Platz 45".
static TRAIN_SEAT: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
    || {
        Regex::new(
        r"(?i:\b(?:seats?|sitzplatz|platz|asiento|siège|place|posto|assento|zitplaats)\b(?:\s+(?:no\.?|number|nr\.?))?)\s*[:\#]?\s*(\d{1,3}[A-F]?)\b",
    )
    .expect("pattern")
    },
    crate::manage::memory::REGEX_IDLE,
);
/// A train's coach: "Coach 12", "Wagen 12".
static COACH: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
    || {
        Regex::new(
        r"(?i:\b(?:coach|carriage|wagen|wagon|coche|voiture|carrozza|carruagem|rijtuig)\b)\s*[:\#]?\s*(\d{1,3}|[A-Z])\b",
    )
    .expect("pattern")
    },
    crate::manage::memory::REGEX_IDLE,
);
/// A train's platform: "Platform 7", "Gleis 7a", "Voie B".
static PLATFORM: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
    || {
        Regex::new(
        r"(?i:\b(?:platform|track|gleis|voie|binario|andén|vía|plataforma|spoor|linha)\b)\s*[:\#]?\s*(\d{1,2}[a-z]?|[A-Z])\b",
    )
    .expect("pattern")
    },
    crate::manage::memory::REGEX_IDLE,
);
/// A place's label at the start of a line: where from.
static FROM_LABEL: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
    || {
        Regex::new(
        r"(?i)^\s*(?:from|departure\s+(?:station|airport|city)|depart(?:s|ure|ing)?(?:\s+from)?|origin|von|abfahrtsbahnhof|startbahnhof|de|desde|origen|estación\s+de\s+salida|gare\s+de\s+départ|départ|da|partenza|stazione\s+di\s+partenza|van|vertrek|origem|saída)\s*[:\-]\s*",
    )
    .expect("pattern")
    },
    crate::manage::memory::REGEX_IDLE,
);
/// A place's label at the start of a line: where to.
static TO_LABEL: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
    || {
        Regex::new(
        r"(?i)^\s*(?:to|arrival\s+(?:station|airport|city)|arriv(?:e|es|al|ing)(?:\s+at)?|destination|nach|zielbahnhof|ziel|a|hacia|destino|estación\s+de\s+llegada|gare\s+d.arrivée|arrivée|arrivo|stazione\s+di\s+arrivo|naar|aankomst|chegada|para)\s*[:\-]\s*",
    )
    .expect("pattern")
    },
    crate::manage::memory::REGEX_IDLE,
);
/// An arrival marked as the next day's.
static NEXT_DAY: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
    || {
        Regex::new(r"(?i)\(?\+\s?1\s*(?:day)?\)?|\bnext\s+day\b|\bfolgetag\b|\bdía\s+siguiente\b|\blendemain\b|\bgiorno\s+dopo\b")
        .expect("pattern")
    },
    crate::manage::memory::REGEX_IDLE,
);

/// A hotel's check-in label.
static HOTEL_IN: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
    || {
        Regex::new(
        r"(?i)\b(?:check[\s-]?in(?:\s+date)?|arrival\s+date|anreise(?:datum)?|fecha\s+de\s+entrada|entrada|date\s+d.arrivée|arrivée|data\s+di\s+arrivo|inchecken|aankomstdatum|data\s+de\s+chegada|chegada)\b",
    )
    .expect("pattern")
    },
    crate::manage::memory::REGEX_IDLE,
);
/// A hotel's check-out label.
static HOTEL_OUT: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
    || {
        Regex::new(
        r"(?i)\b(?:check[\s-]?out(?:\s+date)?|departure\s+date|abreise(?:datum)?|fecha\s+de\s+salida|salida|date\s+de\s+départ|data\s+di\s+partenza|uitchecken|vertrekdatum|data\s+de\s+saída|saída)\b",
    )
    .expect("pattern")
    },
    crate::manage::memory::REGEX_IDLE,
);
/// A hotel's check-in time: "Check-in time: from 3:00 PM".
static HOTEL_IN_TIME: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
    || {
        Regex::new(r"(?i)\bcheck[\s-]?in\s+(?:time|from|after|starts|begins|ab|desde|à\s+partir\s+de|dalle|vanaf)\b")
        .expect("pattern")
    },
    crate::manage::memory::REGEX_IDLE,
);
/// A hotel's check-out time: "Check-out by 11:00 AM".
static HOTEL_OUT_TIME: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
    || {
        Regex::new(
            r"(?i)\bcheck[\s-]?out\s+(?:time|by|before|until|bis|antes|avant|entro|vóór|voor)\b",
        )
        .expect("pattern")
    },
    crate::manage::memory::REGEX_IDLE,
);
/// "2 nights".
static NIGHTS: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
    || {
        Regex::new(r"(?i)\b(\d{1,2})\s*(?:nights?|nächte|nacht|noches|noche|nuits?|notti|notte|noites?|nachten)\b|(\d{1,2})泊")
        .expect("pattern")
    },
    crate::manage::memory::REGEX_IDLE,
);
/// A hotel's name in the subject: "Your stay at The Grand Hotel".
static HOTEL_SUBJECT: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
    || {
        Regex::new(
        r"(?i)\b(?:stay|reservation|booking|room|visit|confirmed|booked|reserved)\s+(?:at|in|@|bei|im|en|à|presso|no|na|em)\s+(?P<name>[^|!?(\[\]]{3,60}?)(?:\s*[|!?(\[]|\s+[-–—]\s|\s+(?:is|has|on|for|from|starting|confirmed)\b|[.,]?\s*$)",
    )
    .expect("pattern")
    },
    crate::manage::memory::REGEX_IDLE,
);
/// A hotel's name after its label.
static HOTEL_LABEL: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
    || {
        Regex::new(
        r"(?i)^\s*(?:hotel|property|accommodation|lodging|unterkunft|alojamiento|hébergement|établissement|struttura|alloggio|hospedagem|accommodatie)(?:\s+name)?\s*:\s*(.{3,80})$",
    )
    .expect("pattern")
    },
    crate::manage::memory::REGEX_IDLE,
);
/// A line naming a hotel by what it is.
static HOTEL_NAME_WORDS: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
    || {
        Regex::new(
            r"\b(?:Hotel|Hôtel|Inn|Resort|Suites|Lodge|Hostel|Motel|Ryokan|Albergo|Pousada)\b",
        )
        .expect("pattern")
    },
    crate::manage::memory::REGEX_IDLE,
);
/// An address after its label.
static ADDRESS: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
    || {
        Regex::new(
        r"(?i)^\s*(?:address|adresse|dirección|direccion|indirizzo|endereço|adres|anschrift|住所|地址)\s*:?\s*(.*)$",
    )
    .expect("pattern")
    },
    crate::manage::memory::REGEX_IDLE,
);

/// Booking sites, whose name in a sender is no hotel's.
const BOOKING_SITES: &[&str] = &[
    "booking.com",
    "expedia",
    "hotels.com",
    "airbnb",
    "agoda",
    "trivago",
    "kayak",
    "priceline",
    "trip.com",
    "vrbo",
    "orbitz",
    "travelocity",
    "hopper",
    "tripit",
    "google",
];

/// Travel companies' domains, besides the inbox categories' (`categories`).
#[rustfmt::skip]
const MORE_TRAVEL_DOMAINS: &[&str] = &[
    "tripit.com", "trip.com", "priceline.com", "hopper.com", "orbitz.com", "travelocity.com", "kiwi.com",
    "omio.com", "eurostar.com", "sbb.ch", "oebb.at", "viarail.ca", "alaskaair.com", "spirit.com",
    "flyfrontier.com", "virginatlantic.com", "aerlingus.com", "swiss.com", "austrian.com", "flytap.com",
    "finnair.com", "flysas.com", "norwegian.com", "icelandair.com", "lot.com", "aegeanair.com",
    "etihad.com", "singaporeair.com", "cathaypacific.com", "qantas.com", "airnewzealand.com", "jal.co.jp",
    "ana.co.jp", "koreanair.com", "westjet.com", "aeromexico.com", "latam.com", "avianca.com",
    "copaair.com", "bestwestern.com", "choicehotels.com", "wyndhamhotels.com", "radissonhotels.com",
    "fourseasons.com", "enterprise.com", "nationalcar.com", "budget.com", "alamo.com", "greyhound.com",
    "megabus.com", "italotreno.it", "thalys.com", "lner.co.uk", "nationalrail.co.uk",
];

/// Words that begin a sender's address when it books trips.
const TRAVEL_LOCALS: &[&str] = &[
    "reservations",
    "reservation",
    "booking",
    "bookings",
    "itinerary",
    "itineraries",
    "travel",
    "trips",
    "trip",
    "flights",
    "flight",
    "checkin",
    "boarding",
    "eticket",
    "etickets",
];

/// Whether a subject says the message is no booking.
pub(super) fn rejected(subject: &str) -> bool {
    NOT_TRAVEL.get().is_match(subject)
}

/// Whether a subject reads like a trip's.
pub(super) fn travel_subject(subject: &str) -> bool {
    TRAVEL_SUBJECT.get().is_match(subject)
}

/// Whether a message is about a trip by its subject or its sender.
pub(super) fn about_travel(subject: &str, from: &str) -> bool {
    travel_subject(subject) || travel_sender(from)
}

/// Whether a subject says a booking was cancelled.
pub(super) fn cancelled(subject: &str) -> bool {
    CANCELLED.get().is_match(subject) && !NOT_CANCELLED.get().is_match(subject)
}

/// A sender's address, lowercase, from "Name <address>" or the address.
fn address_of(from: &str) -> String {
    match (from.rfind('<'), from.rfind('>')) {
        (Some(a), Some(b)) if a < b => &from[a + 1..b],
        _ => from,
    }
    .trim()
    .to_lowercase()
}

/// Whether a sender books trips: an airline's, railway's, hotel's or booking
/// site's domain, or an address such as `reservations@`.
fn travel_sender(from: &str) -> bool {
    let address = address_of(from);
    let Some((local, domain)) = address.rsplit_once('@') else {
        return false;
    };
    if crate::manage::categories::in_domains(domain, crate::manage::categories::TRAVEL_DOMAINS)
        || crate::manage::categories::in_domains(domain, MORE_TRAVEL_DOMAINS)
    {
        return true;
    }
    let word = local.split(['.', '-', '_', '+']).next().unwrap_or(local);
    if TRAVEL_LOCALS.contains(&word) {
        return true;
    }
    domain.split(['.', '-']).any(|label| {
        ["airlines", "airways", "hotels", "railway", "railways"]
            .iter()
            .any(|w| label.ends_with(w))
            || (label.len() > 4 && label.ends_with("air"))
    })
}

/// The sender's name ("Name <address>"), when it gives one.
fn sender_name(from: &str) -> Option<String> {
    let name = from.split('<').next()?.trim().trim_matches('"').trim();
    (!name.is_empty() && !name.contains('@')).then(|| name.to_owned())
}

/// The confirmation code a message's subject or text gives.
pub(super) fn confirmation(subject: &str, text: &str) -> Option<String> {
    let head: String = text.chars().take(TEXT).collect();
    [subject, head.as_str()].into_iter().find_map(|s| {
        CONFIRMATION
            .get()
            .captures_iter(s)
            .filter_map(|c| {
                c.name("code")
                    .map(|m| m.as_str().trim_end_matches('-').to_owned())
            })
            .find(|code| code_like(code))
    })
}

/// Whether a word after a confirmation's label is a code: it has a digit,
/// or is six capitals and not a word.
fn code_like(code: &str) -> bool {
    let digits = code.bytes().filter(u8::is_ascii_digit).count();
    let letters = code.bytes().filter(u8::is_ascii_uppercase).count();
    if !(5..=20).contains(&code.len()) {
        return false;
    }
    if digits == 0 {
        return letters == 6 && !NOT_CODES.contains(&code);
    }
    // A year or a time isn't a code; a long run of digits (a hotel's) is.
    !(code.len() == 4 && digits == 4)
}

/// A line's text, cut to `MAX_LINE` characters.
fn cut(line: &str) -> &str {
    match line.char_indices().nth(MAX_LINE) {
        Some((i, _)) => &line[..i],
        None => line,
    }
}

/// The bookings a message's text tells of.
pub(super) fn from_text(subject: &str, text: &str, from: &str, sent: i64) -> Vec<Segment> {
    let head: String = text.chars().take(TEXT).collect();
    let lines: Vec<&str> = head
        .lines()
        .map(|l| cut(l.trim()))
        .filter(|l| !l.is_empty())
        .take(MAX_LINES)
        .collect();
    let reader = Reader::new(sent, &head);
    let top: String = head.chars().take(6000).collect();
    // By the subject, the text's top, or the sender ("The Linden Inn",
    // "British Airways").
    let about = |re: &Regex| re.is_match(subject) || re.is_match(&top) || re.is_match(from);
    let mut out = Vec::new();
    let flights = if about(&FLIGHT_WORDS.get()) {
        flights(&lines, &reader)
    } else {
        Vec::new()
    };
    let flown: Vec<String> = flights
        .iter()
        .filter_map(|s| s.number.as_deref().map(super::normal_number))
        .collect();
    out.extend(flights);
    if about(&TRAIN_WORDS.get()) {
        out.extend(trains(&lines, &reader).into_iter().filter(|s| {
            s.number
                .as_deref()
                .is_none_or(|n| !flown.contains(&super::normal_number(n)))
        }));
    }
    if about(&HOTEL_WORDS.get())
        && let Some(stay) = hotel(subject, &lines, &reader, from)
    {
        out.push(stay);
    }
    if let Some(code) = confirmation(subject, &head) {
        for s in out.iter_mut().filter(|s| s.confirmation.is_none()) {
            s.confirmation = Some(code.clone());
        }
    }
    out
}

/// The value after `label` on line `i` (or, the label alone on its line,
/// the next line), and the label's line.
fn labelled<'a>(lines: &[&'a str], i: usize, label: &Regex) -> Option<&'a str> {
    let line = lines[i];
    let m = label.find(line)?;
    let rest = line[m.end()..].trim_start_matches(|c: char| {
        c.is_whitespace() || matches!(c, ':' | '-' | '–' | '|' | '·')
    });
    if rest.trim().is_empty() {
        lines.get(i + 1).copied()
    } else {
        Some(rest)
    }
}

/// A moment as a day and time: a time alone takes `day`.
fn resolve(m: Option<Moment>, day: Option<NaiveDate>) -> Option<When> {
    match m? {
        Moment::At(w) => Some(w),
        Moment::Time(t) => day.map(|d| When::at(d, t)),
    }
}

/// Whether a line is a date heading over the flight below it: a date, and
/// little else (no label of a time).
fn heading_date(line: &str, r: &Reader) -> bool {
    let dates = r.dates(line);
    if dates.is_empty()
        || DEPART.get().is_match(line)
        || ARRIVE.get().is_match(line)
        || BOARDING.get().is_match(line)
        || CHECK_IN_OPENS.get().is_match(line)
    {
        return false;
    }
    let mut rest = line.to_owned();
    for (_, range) in dates.iter().rev() {
        rest.replace_range(range.clone(), " ");
    }
    rest.split_whitespace()
        .filter(|w| w.chars().any(char::is_alphanumeric))
        .count()
        <= 3
}

/// A flight number on a line: its airline's designator and its digits, as
/// "UA 123", and the airline's name where known.
fn flight_number(line: &str) -> Option<(String, Option<&'static str>)> {
    for c in FLIGHT_NO.get().captures_iter(line) {
        let whole = c.get(0)?;
        let code = &c[1];
        if !code.bytes().any(|b| b.is_ascii_uppercase()) {
            continue;
        }
        let before = &line[..whole.start()];
        let after = &line[whole.end()..];
        if NOT_AFTER_NUMBER.get().is_match(after) {
            continue;
        }
        let labelled = FLIGHT_LABEL.get().is_match(before);
        let airline = places::airline(code);
        let known = airline.is_some() && !AMBIGUOUS_AIRLINES.contains(&code);
        if !(labelled || known) || (!labelled && TIME_BEFORE.get().is_match(before)) {
            continue;
        }
        let digits = c[2].trim_start_matches('0');
        if digits.is_empty() {
            continue;
        }
        return Some((format!("{code} {digits}"), airline));
    }
    None
}

/// A place's name as written before or after a code: without labels and
/// the words around it.
fn place_name(raw: &str) -> Option<String> {
    let raw = raw
        .rsplit([':', '|', '·', '\t'])
        .next()
        .unwrap_or(raw)
        .trim();
    let raw = FROM_LABEL.get().replace(raw, "");
    let raw = raw
        .trim_start_matches(|c: char| !c.is_alphabetic())
        .trim_end_matches(|c: char| c.is_whitespace() || matches!(c, ',' | '-' | '–' | '—' | '→'));
    // Not a sentence, nor a time.
    let words = raw.split_whitespace().count();
    (raw.chars().any(char::is_alphabetic) && (1..=6).contains(&words) && raw.chars().count() <= 60)
        .then(|| raw.to_owned())
}

/// A three-capital word that may be an airport outside parentheses.
fn airport_like(code: &str, strict: bool) -> bool {
    !NOT_AIRPORTS.contains(&code) && (!strict || places::airport_city(code).is_some())
}

/// The airports a line says a flight goes between.
fn route(line: &str, numbered: bool) -> Option<(Place, Place)> {
    if let Some(c) = NAMED_ROUTE.get().captures(line) {
        let (a, b) = (&c["ac"], &c["bc"]);
        if a != b {
            return Some((
                Place {
                    code: Some(a.to_owned()),
                    name: place_name(&c["a"]),
                },
                Place {
                    code: Some(b.to_owned()),
                    name: place_name(&c["b"]),
                },
            ));
        }
    }
    for c in CODE_ROUTE.get().captures_iter(line) {
        let (a, b) = (&c[1], &c[2]);
        if a == b {
            continue;
        }
        let known = |x: &str| places::airport_city(x).is_some() && !NOT_AIRPORTS.contains(&x);
        let fine = (known(a) && known(b))
            || (known(a) && airport_like(b, false))
            || (known(b) && airport_like(a, false))
            || (numbered && airport_like(a, false) && airport_like(b, false));
        if fine {
            return Some((Place::airport(a), Place::airport(b)));
        }
    }
    // Two known airports on one line with a time or flight number: a row of
    // a table ("SFO 08:30 JFK 17:05").
    let codes: Vec<&str> = BARE_CODE
        .get()
        .captures_iter(line)
        .filter_map(|c| c.get(1).map(|m| m.as_str()))
        .filter(|c| airport_like(c, true))
        .collect();
    if let [a, b] = codes[..]
        && a != b
        && (numbered || line.contains(':'))
    {
        return Some((Place::airport(a), Place::airport(b)));
    }
    None
}

/// An airport in parentheses on a line labelled where from or to.
fn labelled_airport(line: &str, label: &Regex) -> Option<Place> {
    let m = label.find(line)?;
    let rest = &line[m.end()..];
    let c = PAREN_CODE.get().captures(rest)?;
    let code = c.get(1)?;
    Some(Place {
        code: Some(code.as_str().to_owned()),
        name: place_name(&rest[..c.get(0)?.start()]),
    })
}

/// A run of lines anchored by a booking's number and route.
struct Group {
    first: usize,
    last: usize,
    number: Option<String>,
    provider: Option<String>,
    route: Option<(Place, Place)>,
}

impl Group {
    fn at(i: usize) -> Self {
        Self {
            first: i,
            last: i,
            number: None,
            provider: None,
            route: None,
        }
    }
}

/// Lines grouped by anchors: `anchor` gives a line's number (with its
/// provider) and route; a number and a route a few lines apart are one.
fn groups(
    lines: &[&str],
    anchor: impl Fn(&str) -> (Option<(String, Option<String>)>, Option<(Place, Place)>),
) -> Vec<Group> {
    let mut out: Vec<Group> = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let (number, route) = anchor(line);
        if let Some((n, provider)) = number {
            let normal = super::normal_number(&n);
            match out.last_mut() {
                Some(g)
                    if (g.number.is_none() && i - g.last <= ANCHOR_GAP)
                        || (g.number.as_deref().map(super::normal_number).as_deref()
                            == Some(normal.as_str())
                            && i - g.last <= 2 * ANCHOR_GAP) =>
                {
                    g.number.get_or_insert(n);
                    if g.provider.is_none() {
                        g.provider = provider;
                    }
                    g.last = i;
                }
                _ => {
                    let mut g = Group::at(i);
                    g.number = Some(n);
                    g.provider = provider;
                    out.push(g);
                }
            }
        }
        if let Some(r) = route {
            match out.last_mut() {
                Some(g) if g.route.is_none() && i - g.last <= ANCHOR_GAP => {
                    g.route = Some(r);
                    g.last = i;
                }
                Some(g)
                    if g.route
                        .as_ref()
                        .is_some_and(|(a, b)| a.same(&r.0) && b.same(&r.1))
                        && i - g.last <= 2 * ANCHOR_GAP =>
                {
                    g.last = i;
                }
                _ => {
                    let mut g = Group::at(i);
                    g.route = Some(r);
                    out.push(g);
                }
            }
        }
    }
    out
}

/// Each group's lines: from its first anchor (or a date heading just above
/// it) to the line before the next group's.
fn bodies(groups: &[Group], lines: &[&str], r: &Reader) -> Vec<(usize, usize)> {
    let mut starts: Vec<usize> = Vec::with_capacity(groups.len());
    for (k, g) in groups.iter().enumerate() {
        let floor = if k == 0 { 0 } else { groups[k - 1].last + 1 };
        let mut start = g.first;
        while start > floor && g.first - start < 2 && heading_date(lines[start - 1], r) {
            start -= 1;
        }
        starts.push(start);
    }
    groups
        .iter()
        .enumerate()
        .map(|(k, g)| {
            let end = match starts.get(k + 1) {
                Some(&next) => next.saturating_sub(1).max(g.last),
                None => (g.last + BODY_LINES).min(lines.len() - 1),
            };
            (starts[k], end)
        })
        .collect()
}

/// What a booking's lines say of its times: departure, arrival, boarding
/// and check-in, read as labelled or (departure and arrival) in order.
struct Times {
    start: Option<When>,
    end: Option<When>,
    boarding: Option<When>,
    check_in: Option<When>,
}

/// The time of day a moment gives, if any.
fn time_of(m: &Moment) -> Option<NaiveTime> {
    match m {
        Moment::At(w) => w.time(),
        Moment::Time(t) => Some(*t),
    }
}

/// Of the moments labelled one way, the one meant: the first with a time,
/// on the day the first with a date gives (a "Departure date" line and a
/// "Departs 08:30" line are one departure).
fn pick(list: &[Moment]) -> Option<Moment> {
    let timed = list.iter().find(|m| time_of(m).is_some());
    let dated = list.iter().find_map(|m| match m {
        Moment::At(w) => Some(w.day()),
        Moment::Time(_) => None,
    });
    match (timed, dated) {
        (Some(Moment::Time(t)), Some(d)) => Some(Moment::At(When::at(d, *t))),
        (Some(m), _) => Some(*m),
        (None, _) => list.first().copied(),
    }
}

/// The times lines `from..=to` give, a time alone taking the day the lines
/// give (or else `day_before`).
fn times(
    lines: &[&str],
    from: usize,
    to: usize,
    r: &Reader,
    day_before: Option<NaiveDate>,
) -> Times {
    let mut departs: Vec<Moment> = Vec::new();
    let mut arrives: Vec<(Moment, usize)> = Vec::new();
    let mut boarding: Option<Moment> = None;
    let mut check_in: Option<Moment> = None;
    let mut hours_before: Option<i64> = None;
    let mut sequence: Vec<(Moment, usize)> = Vec::new();
    let mut day: Option<NaiveDate> = None;
    for i in from..=to {
        let line = lines[i];
        if CHECK_IN_OPENS.get().is_match(line) {
            if check_in.is_none() {
                check_in = labelled(lines, i, &CHECK_IN_OPENS.get()).and_then(|v| r.first(v));
            }
            if let Some(c) = HOURS_BEFORE.get().captures(line) {
                hours_before = c[1].parse().ok().filter(|h: &i64| (1..=72).contains(h));
            }
            continue;
        }
        if BOARDING.get().is_match(line) && !DEPART.get().is_match(line) {
            if boarding.is_none() {
                boarding = labelled(lines, i, &BOARDING.get()).and_then(|v| r.first(v));
            }
            continue;
        }
        if let Some(m) = labelled(lines, i, &DEPART.get()).and_then(|v| r.first(v)) {
            departs.push(m);
        }
        if let Some(m) = labelled(lines, i, &ARRIVE.get()).and_then(|v| r.first(v)) {
            arrives.push((m, i));
        }
        for (m, _) in r.moments(line) {
            if day.is_none()
                && let Moment::At(w) = m
            {
                day = Some(w.day());
            }
            sequence.push((m, i));
        }
    }
    let day = day.or(day_before);
    let timed: Vec<&(Moment, usize)> = sequence
        .iter()
        .filter(|(m, _)| time_of(m).is_some())
        .collect();
    // Labelled, or else the first time is the departure.
    let mut depart = pick(&departs);
    if depart.as_ref().and_then(time_of).is_none()
        && let Some((m, _)) = timed.first()
    {
        depart = Some(match (depart, m) {
            (Some(Moment::At(w)), Moment::Time(t)) => Moment::At(When::at(w.day(), *t)),
            (_, m) => *m,
        });
    }
    // Labelled, or else the next time after the departure's.
    let labelled_arrival: Vec<Moment> = arrives.iter().map(|(m, _)| *m).collect();
    let mut arrive = pick(&labelled_arrival).map(|m| (m, arrives[0].1));
    if arrive.as_ref().and_then(|(m, _)| time_of(m)).is_none() {
        let left = depart.as_ref().and_then(time_of);
        let after = timed
            .iter()
            .position(|(m, _)| left.is_some() && time_of(m) == left)
            .map_or(0, |p| p + 1);
        arrive = timed
            .iter()
            .skip(after)
            .find(|(m, _)| time_of(m) != left)
            .map(|(m, i)| (*m, *i))
            .or(arrive);
    }
    let start = resolve(depart, day).or_else(|| day.map(When::day_only));
    let start_day = start.map(|w| w.day()).or(day);
    let end = arrive.and_then(|(m, line)| {
        let mut w = resolve(Some(m), start_day)?;
        if matches!(m, Moment::Time(_))
            && let Some(s) = start
            && (w.local < s.local || NEXT_DAY.get().is_match(lines[line]))
        {
            w.local += Duration::days(1);
        }
        Some(w)
    });
    let boarding = resolve(boarding, start_day).map(|mut b| {
        // Boarding at 23:30 for a 00:15 departure was the evening before.
        if let Some(s) = start
            && !s.date_only
            && b.local > s.local
        {
            b.local -= Duration::days(1);
        }
        b
    });
    let check_in = resolve(check_in, day).or_else(|| {
        let s = start.filter(|s| !s.date_only)?;
        Some(When {
            local: s.local - Duration::hours(hours_before?),
            date_only: false,
            offset: s.offset,
        })
    });
    Times {
        start,
        end,
        boarding,
        check_in,
    }
}

/// The first value of `re` (its first group) in lines `from..=to`.
fn value(lines: &[&str], from: usize, to: usize, re: &Regex) -> Option<String> {
    lines[from..=to]
        .iter()
        .find_map(|l| re.captures(l).map(|c| c[1].to_owned()))
}

/// The flights a message's lines tell of.
fn flights(lines: &[&str], r: &Reader) -> Vec<Segment> {
    let groups = groups(lines, |line| {
        let number = flight_number(line);
        let route = route(line, number.is_some());
        (
            number.map(|(n, airline)| (n, airline.map(str::to_owned))),
            route,
        )
    });
    let mut out = Vec::new();
    let mut day_before: Option<NaiveDate> = None;
    for (g, (from, to)) in groups.iter().zip(bodies(&groups, lines, r)) {
        let mut s = Segment::new(Kind::Flight, Source::Text);
        s.number = g.number.clone();
        s.provider = g.provider.clone();
        match &g.route {
            Some((a, b)) => {
                s.from = Some(a.clone());
                s.to = Some(b.clone());
            }
            None => {
                s.from = lines[from..=to]
                    .iter()
                    .find_map(|l| labelled_airport(l, &FROM_LABEL.get()));
                s.to = lines[from..=to]
                    .iter()
                    .find_map(|l| labelled_airport(l, &TO_LABEL.get()));
            }
        }
        let t = times(lines, from, to, r, day_before);
        s.start = t.start;
        s.end = t.end;
        s.boarding = t.boarding;
        s.check_in = t.check_in;
        s.gate = value(lines, from, to, &GATE.get());
        s.terminal = value(lines, from, to, &TERMINAL.get());
        s.seat = value(lines, from, to, &SEAT.get());
        if let Some(start) = s.start {
            day_before = Some(start.day());
            out.push(s);
        }
    }
    out
}

/// A train number on a line ("ICE 597", or "Train 2153" as "2153").
fn train_number(line: &str) -> Option<String> {
    if let Some(c) = TRAIN_NO.get().captures(line) {
        let after = &line[c.get(0)?.end()..];
        if !NOT_AFTER_NUMBER.get().is_match(after) {
            return Some(format!("{} {}", &c[1], &c[2]));
        }
    }
    TRAIN_LABEL_NO.get().captures(line).map(|c| c[1].to_owned())
}

/// A station's name as a line writes it, without times and dates.
fn station(raw: &str, r: &Reader) -> Option<Place> {
    let mut text = raw.to_owned();
    for (_, range) in r.moments(raw).iter().rev() {
        text.replace_range(range.clone(), " ");
    }
    let text = FROM_LABEL.get().replace(&text, "").into_owned();
    let text = TO_LABEL.get().replace(&text, "").into_owned();
    let name = text.trim_matches(|c: char| {
        c.is_whitespace() || matches!(c, ',' | '-' | '–' | '—' | '|' | ':' | '·')
    });
    let words = name.split_whitespace().count();
    (name.chars().any(char::is_alphabetic)
        && (1..=7).contains(&words)
        && name.chars().count() <= 60)
        .then(|| Place::named(name))
        .flatten()
}

/// The stations a line says a train goes between: "Berlin Hbf → München
/// Hbf" (with times beside them, or not).
fn stations(line: &str, r: &Reader) -> Option<(Place, Place)> {
    let arrow = ARROWS.iter().find(|a| line.matches(*a).count() == 1)?;
    let (a, b) = line.split_once(arrow)?;
    let a = station(a, r)?;
    let b = station(b, r)?;
    (!a.same(&b)).then_some((a, b))
}

/// The train rides a message's lines tell of.
fn trains(lines: &[&str], r: &Reader) -> Vec<Segment> {
    let groups = groups(lines, |line| {
        (train_number(line).map(|n| (n, None)), stations(line, r))
    });
    let mut out = Vec::new();
    let mut day_before: Option<NaiveDate> = None;
    for (g, (from, to)) in groups.iter().zip(bodies(&groups, lines, r)) {
        let mut s = Segment::new(Kind::Train, Source::Text);
        s.number = g.number.clone();
        match &g.route {
            Some((a, b)) => {
                s.from = Some(a.clone());
                s.to = Some(b.clone());
            }
            None => {
                let labelled_station = |label: &Regex| {
                    (from..=to).find_map(|i| {
                        label.find(lines[i])?;
                        labelled(lines, i, label).and_then(|v| station(v, r))
                    })
                };
                s.from = labelled_station(&FROM_LABEL.get());
                s.to = labelled_station(&TO_LABEL.get());
            }
        }
        let t = times(lines, from, to, r, day_before);
        s.start = t.start;
        s.end = t.end;
        s.platform = value(lines, from, to, &PLATFORM.get());
        let coach = value(lines, from, to, &COACH.get());
        let seat = value(lines, from, to, &TRAIN_SEAT.get());
        s.seat = match (coach, seat) {
            (Some(coach), Some(seat)) => Some(t!("trips-coach-seat", coach = coach, seat = seat)),
            (None, seat) => seat,
            (Some(coach), None) => Some(t!("trips-coach", coach = coach)),
        };
        if let Some(start) = s.start {
            day_before = Some(start.day());
            out.push(s);
        }
    }
    out
}

/// The hotel stay a message's lines tell of: a check-in date, with a
/// check-out date or a number of nights.
fn hotel(subject: &str, lines: &[&str], r: &Reader, from: &str) -> Option<Segment> {
    let day_of = |label: &Regex, skip: Option<&Regex>| {
        (0..lines.len()).find_map(|i| {
            let line = lines[i];
            if skip.is_some_and(|s| s.is_match(line)) || !label.is_match(line) {
                return None;
            }
            let value = labelled(lines, i, label)?;
            match r.first(value)? {
                Moment::At(w) => Some((w, i)),
                Moment::Time(_) => None,
            }
        })
    };
    let (mut check_in, in_line) = day_of(&HOTEL_IN.get(), Some(&CHECK_IN_OPENS.get()))?;
    let mut check_out = day_of(&HOTEL_OUT.get(), None).map(|(w, _)| w);
    if check_out.is_none() {
        let nights = lines.iter().find_map(|l| {
            let c = NIGHTS.get().captures(l)?;
            c.get(1).or_else(|| c.get(2))?.as_str().parse::<i64>().ok()
        });
        check_out = nights
            .filter(|n| (1..=60).contains(n))
            .map(|n| When::day_only(check_in.day() + Duration::days(n)));
    }
    let check_out = check_out?;
    if check_out.day() <= check_in.day() {
        return None;
    }
    // Times given apart from the dates: "Check-in time: from 3:00 PM".
    let labelled_time = |label: &Regex| -> Option<NaiveTime> {
        (0..lines.len()).find_map(|i| {
            label.find(lines[i])?;
            match r.first(labelled(lines, i, label)?)? {
                Moment::Time(t) => Some(t),
                Moment::At(w) => w.time(),
            }
        })
    };
    if check_in.date_only
        && let Some(t) = labelled_time(&HOTEL_IN_TIME.get())
    {
        check_in = When::at(check_in.day(), t);
    }
    let check_out = match (check_out.date_only, labelled_time(&HOTEL_OUT_TIME.get())) {
        (true, Some(t)) => When::at(check_out.day(), t),
        _ => check_out,
    };
    let mut s = Segment::new(Kind::Hotel, Source::Text);
    s.start = Some(check_in);
    s.end = Some(check_out);
    s.name = HOTEL_SUBJECT
        .get()
        .captures(subject)
        .and_then(|c| super::clean(&c["name"]))
        .or_else(|| {
            lines.iter().find_map(|l| {
                HOTEL_LABEL
                    .get()
                    .captures(l)
                    .and_then(|c| super::clean(&c[1]))
            })
        })
        .or_else(|| {
            // A short line near the top naming a hotel by what it is.
            lines[..in_line.min(20)]
                .iter()
                .find(|l| {
                    HOTEL_NAME_WORDS.get().is_match(l)
                        && l.chars().count() <= 60
                        && l.split_whitespace().count() <= 7
                        && !l.contains(['.', '!', '?', ':'])
                })
                .and_then(|l| super::clean(l))
        });
    let address = address_of(from);
    let site = BOOKING_SITES.iter().any(|b| address.contains(b));
    let sender = sender_name(from).filter(|_| !site);
    if s.name.is_none() {
        s.name = sender.clone();
    } else {
        s.provider = sender;
    }
    s.address = (0..lines.len()).find_map(|i| {
        let c = ADDRESS.get().captures(lines[i])?;
        let value = c[1].trim();
        let value = if value.is_empty() {
            lines.get(i + 1)?.trim()
        } else {
            value
        };
        (value.chars().count() >= 5 && value.chars().any(char::is_alphabetic))
            .then(|| value.to_owned())
    });
    Some(s)
}
